// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Written by the Guizo project, in a library that it took from Open Rattle
// (https://github.com/openrattleorg/rattle) at commit bb6e3cf11ffa11708186ffb9928490b528d508d2. No text of
// that project is in this file.

//! The client of `http2` against this server, over a socket.

use std::io::{Cursor, Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use http::response::Response;
use http::router::Router;
use http2::client::{Client, Error};
use http2::frame::{self, Frame};

use crate::{serve, Call, Handler};

const LONG: Duration = Duration::from_secs(30);

fn router() -> Router<Handler> {
    Router::new()
        .route("GET", "/hi/:name", Box::new(|call: &Call| {
            Response::text(200, &format!("hi {}?{}", call.param("name").unwrap(), call.request.query.as_deref().unwrap_or("")))
        }) as Handler)
        .route("POST", "/echo", Box::new(|call: &Call| {
            let text = format!("{} {}", call.request.header("x-id").unwrap_or("-"), String::from_utf8_lossy(call.body));
            Response::text(201, &text)
        }) as Handler)
        .route("GET", "/big", Box::new(|_: &Call| Response::text(200, &"a".repeat(300_000))) as Handler)
}

fn start() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || serve(listener, router()));
    address
}

fn connect() -> Client<TcpStream> {
    let stream = TcpStream::connect(start()).unwrap();
    stream.set_read_timeout(Some(LONG)).unwrap();
    stream.set_write_timeout(Some(LONG)).unwrap();
    Client::new(stream).unwrap()
}

#[test]
fn requests_of_the_client_are_answered_one_after_the_other_on_one_connection() {
    let mut client = connect();
    let mut number = 0;
    while number < 5 {
        let answer = client.send("GET", "http", "a", "/hi/ann?x=1", &[], b"").unwrap();
        assert_eq!((answer.status, answer.body.as_slice()), (200, &b"hi ann?x=1"[..]));
        assert_eq!(answer.header("content-type"), Some(&b"text/plain; charset=utf-8"[..]));
        number += 1;
    }
    let answer = client.send("POST", "http", "a", "/echo", &[("x-id", "42")], b"some bytes").unwrap();
    assert_eq!((answer.status, answer.body.as_slice()), (201, &b"42 some bytes"[..]));
    assert_eq!(client.send("GET", "http", "a", "/nope", &[], b"").unwrap().status, 404);
    let head = client.send("HEAD", "http", "a", "/hi/ann", &[], b"").unwrap();
    assert_eq!((head.status, head.body.len()), (200, 0));
}

#[test]
fn bodies_longer_than_the_windows_go_both_ways() {
    let mut client = connect();
    let body = vec![b'b'; 200_000];
    let answer = client.send("POST", "http", "a", "/echo", &[], &body).unwrap();
    assert_eq!((answer.status, answer.body.len()), (201, body.len() + 2));
    let big = client.send("GET", "http", "a", "/big", &[], b"").unwrap();
    assert_eq!((big.status, big.body.len()), (200, 300_000));
    assert!(big.body.iter().all(|&byte| byte == b'a'));
}

#[test]
fn a_long_header_goes_in_more_than_one_frame() {
    let mut client = connect();
    let long = "v".repeat(20_000);
    let answer = client.send("GET", "http", "a", "/hi/long", &[("x-long", &long)], b"").unwrap();
    assert_eq!(answer.status, 200);
}

#[test]
fn what_http2_does_not_allow_is_not_sent_and_the_limit_of_a_body_holds() {
    let mut client = connect();
    for (name, value) in [("Upper", "a"), ("connection", "close"), (":path", "/"), ("x", "a\r\nb")] {
        assert_eq!(client.send("GET", "http", "a", "/hi/x", &[(name, value)], b""), Err(Error::Header));
    }
    assert_eq!(client.send("GET", "http", "a", "/hi/x", &[], b"").unwrap().status, 200);
    client.set_max_body(1000);
    assert_eq!(client.send("GET", "http", "a", "/big", &[], b""), Err(Error::TooLong));
    assert_eq!(client.send("GET", "http", "a", "/hi/x", &[], b""), Err(Error::Over));
}

/// A server that is a list of bytes, and keeps what the client writes.
struct Scripted {
    input: Cursor<Vec<u8>>,
    output: Arc<Mutex<Vec<u8>>>,
}

impl Read for Scripted {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        self.input.read(buffer)
    }
}

impl Write for Scripted {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.output.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn the_window_gets_back_the_padding_of_a_frame_too() {
    let mut input = Vec::new();
    frame::encode(&Frame::Settings { ack: false, params: Vec::new() }, &mut input);
    // `:status 200` is one byte of the static table.
    let headers = Frame::Headers { stream: 1, end_stream: false, end_headers: true, priority: None, block: vec![0x88] };
    frame::encode(&headers, &mut input);
    // DATA of 9 bytes on stream 1, padded: the length of the padding, 3 bytes of data, 5 of padding.
    input.extend_from_slice(&[0, 0, 9, 0, 8, 0, 0, 0, 1, 5, b'a', b'b', b'c', 0, 0, 0, 0, 0]);
    frame::encode(&Frame::Data { stream: 1, end_stream: true, data: Vec::new() }, &mut input);
    let output = Arc::new(Mutex::new(Vec::new()));
    let mut client = Client::new(Scripted { input: Cursor::new(input), output: Arc::clone(&output) }).unwrap();
    assert_eq!(client.send("GET", "http", "a", "/", &[], b"").unwrap().body, b"abc");
    let written = output.lock().unwrap().clone();
    for stream in [0, 1] {
        let mut update = Vec::new();
        frame::encode(&Frame::WindowUpdate { stream, increment: 9 }, &mut update);
        assert!(written.windows(update.len()).any(|it| it == update.as_slice()), "stream {}", stream);
    }
}
