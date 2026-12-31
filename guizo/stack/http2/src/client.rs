// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0
//
// Written by the Guizo project, in a library that it took from Open Rattle
// (https://github.com/openrattleorg/rattle) at commit bb6e3cf11ffa11708186ffb9928490b528d508d2. No text of
// that project is in this file.

//! The side of a client: one connection over a stream that reads and writes, with one request at a time.
//!
//! [`Client::new`] sends the preface and reads the settings of the server. [`Client::send`] sends a request
//! and waits for its whole answer. A connection serves many requests, one after the other.
//!
//! It opens no socket and has no clock: give it a `TcpStream` with timeouts for reading and writing, or a
//! stream of TLS that agreed on `h2`. What a server may make it hold is bounded: the header fields of an
//! answer by [`MAX_HEADERS`], its body by [`Client::set_max_body`]. It does not push, does not send
//! `CONNECT`, and does not give a body as it comes. Tested, not proved.

use std::io::{Read, Write};

use crate::frame::{self, setting, ErrorCode, Frame};
use crate::hpack::{Decoder, Encoder, Header, DEFAULT_TABLE_SIZE};

/// The bytes that the header fields of one answer may take, as they come and decoded.
pub const MAX_HEADERS: usize = 65_536;
/// The longest body of an answer, when [`Client::set_max_body`] was not called.
pub const MAX_BODY: usize = 16 * 1024 * 1024;
/// The frames that may come about one answer and carry nothing of it: pings, settings and such.
const MAX_IDLE: u32 = 1000;
const WINDOW: i64 = 65_535;
const LARGEST_STREAM: u32 = 0x7fff_ffff;

/// Why a request had no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// Reading or writing the stream failed, or it ended.
    Io(std::io::ErrorKind),
    /// The server broke the protocol. The connection is over.
    Protocol(&'static str),
    /// The server reset the stream of the request. The connection goes on.
    Reset(ErrorCode),
    /// The server closed the connection without taking the request.
    GoneAway(ErrorCode),
    /// A header of the request that HTTP/2 does not allow. Nothing was sent.
    Header,
    /// The answer is longer than the limit.
    TooLong,
    /// The connection is over, after an error before.
    Over,
}

/// The answer to a request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Response {
    pub status: u16,
    /// The fields, in the order sent, without `:status`. Their names are in lower case.
    pub headers: Vec<Header>,
    pub body: Vec<u8>,
}

impl Response {
    /// The first field of this name, which is given in lower case.
    pub fn header(&self, name: &str) -> Option<&[u8]> {
        let mut index = 0;
        while index < self.headers.len() {
            if self.headers[index].name.as_slice() == name.as_bytes() {
                return Some(self.headers[index].value.as_slice());
            }
            index += 1;
        }
        None
    }
}

// What is known of the answer that is being read, and of what may still be sent.
struct Exchange {
    stream: u32,
    window: i64,
    status: u16,
    headers: Vec<Header>,
    body: Vec<u8>,
    // A header block that has not ended, and whether its stream ends with it.
    block: Option<(u32, bool, Vec<u8>)>,
    ended: bool,
    idle: u32,
}

/// A connection to a server.
pub struct Client<S: Read + Write> {
    stream: S,
    encoder: Encoder,
    decoder: Decoder,
    // Bytes that were read and are not yet a whole frame.
    input: Vec<u8>,
    // The length of the payload of the last frame, with its padding.
    length: usize,
    next: u32,
    max_frame: usize,
    initial_window: i64,
    window: i64,
    max_body: usize,
    over: bool,
}

impl<S: Read + Write> Client<S> {
    /// Sends the preface over `stream` and waits for the settings of the server.
    pub fn new(stream: S) -> Result<Client<S>, Error> {
        let mut client = Client {
            stream,
            encoder: Encoder::new(true),
            decoder: Decoder::new(DEFAULT_TABLE_SIZE, MAX_HEADERS),
            input: Vec::new(),
            length: 0,
            next: 1,
            max_frame: frame::DEFAULT_MAX_FRAME_SIZE as usize,
            initial_window: WINDOW,
            window: WINDOW,
            max_body: MAX_BODY,
            over: false,
        };
        let mut out = frame::PREFACE.to_vec();
        frame::encode(&Frame::Settings { ack: false, params: vec![(setting::ENABLE_PUSH, 0)] }, &mut out);
        client.write(&out)?;
        match client.frame()? {
            Frame::Settings { ack: false, params } => client.settings(&params, None)?,
            _ => return Err(Error::Protocol("the server did not start with its settings")),
        }
        Ok(client)
    }

    pub fn set_max_body(&mut self, bytes: usize) {
        self.max_body = bytes;
    }

    /// Sends `method path` for the host `authority`, with `headers` and `body`, and reads the answer.
    /// `scheme` is `http` or `https`.
    pub fn send(
        &mut self,
        method: &str,
        scheme: &str,
        authority: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: &[u8],
    ) -> Result<Response, Error> {
        if self.over {
            return Err(Error::Over);
        }
        if self.next > LARGEST_STREAM {
            return Err(Error::Over);
        }
        let mut fields = vec![
            field(":method", method)?,
            field(":scheme", scheme)?,
            field(":authority", authority)?,
            field(":path", path)?,
        ];
        let mut index = 0;
        while index < headers.len() {
            let (name, value) = headers[index];
            if !allowed(name) {
                return Err(Error::Header);
            }
            fields.push(field(name, value)?);
            index += 1;
        }
        let stream = self.next;
        self.next += 2;
        let result = self.exchange(stream, &fields, body, method == "HEAD");
        match &result {
            Ok(_) | Err(Error::Reset(_)) => {}
            Err(_) => self.over = true,
        }
        result
    }

    fn exchange(&mut self, stream: u32, fields: &[Header], body: &[u8], head: bool) -> Result<Response, Error> {
        let mut block = Vec::new();
        self.encoder.encode(fields, &mut block);
        let mut out = Vec::new();
        let mut at = 0;
        let mut first = true;
        while first || at < block.len() {
            let end = if block.len() - at > self.max_frame { at + self.max_frame } else { block.len() };
            let piece = block[at..end].to_vec();
            let end_headers = end == block.len();
            if first {
                let end_stream = body.is_empty();
                frame::encode(&Frame::Headers { stream, end_stream, end_headers, priority: None, block: piece }, &mut out);
            } else {
                frame::encode(&Frame::Continuation { stream, end_headers, block: piece }, &mut out);
            }
            first = false;
            at = end;
        }
        self.write(&out)?;
        let mut answer = Exchange {
            stream,
            window: self.initial_window,
            status: 0,
            headers: Vec::new(),
            body: Vec::new(),
            block: None,
            ended: false,
            idle: 0,
        };
        let mut sent = 0;
        while !answer.ended {
            // As much of the body as the two windows allow.
            let mut out = Vec::new();
            while sent < body.len() && self.window > 0 && answer.window > 0 {
                let mut count = body.len() - sent;
                if count > self.max_frame {
                    count = self.max_frame;
                }
                if count as i64 > self.window {
                    count = self.window as usize;
                }
                if count as i64 > answer.window {
                    count = answer.window as usize;
                }
                let data = body[sent..sent + count].to_vec();
                sent += count;
                self.window -= count as i64;
                answer.window -= count as i64;
                frame::encode(&Frame::Data { stream, end_stream: sent == body.len(), data }, &mut out);
            }
            if !out.is_empty() {
                self.write(&out)?;
            }
            let next = self.frame()?;
            self.take(next, &mut answer)?;
        }
        // The server answered before it read the whole body: the rest is not sent.
        if sent < body.len() {
            self.put(&Frame::RstStream { stream, code: ErrorCode::CANCEL })?;
        }
        let response = Response { status: answer.status, headers: answer.headers, body: answer.body };
        if !head && response.status != 304 {
            if let Some(length) = response.header("content-length") {
                if length != response.body.len().to_string().as_bytes() {
                    return Err(Error::Protocol("a body of another length than content-length says"));
                }
            }
        }
        Ok(response)
    }

    fn take(&mut self, next: Frame, answer: &mut Exchange) -> Result<(), Error> {
        if answer.block.is_some() && !matches!(next, Frame::Continuation { .. }) {
            return Err(Error::Protocol("a header block was cut by another frame"));
        }
        answer.idle += 1;
        if answer.idle > MAX_IDLE {
            return Err(Error::Protocol("too many frames with nothing of the answer"));
        }
        match next {
            Frame::Headers { stream, end_stream, end_headers, block, .. } => {
                answer.idle = 0;
                self.header_block(stream, end_stream, end_headers, block, answer)?;
            }
            Frame::Continuation { stream, end_headers, block } => match answer.block.take() {
                Some((of, end_stream, mut whole)) => {
                    if of != stream {
                        return Err(Error::Protocol("a CONTINUATION of another stream"));
                    }
                    whole.extend_from_slice(&block);
                    self.header_block(stream, end_stream, end_headers, whole, answer)?;
                }
                None => return Err(Error::Protocol("a CONTINUATION with no header block")),
            },
            Frame::Data { stream, end_stream, data } => {
                let length = data.len();
                if stream == answer.stream {
                    if answer.status == 0 {
                        return Err(Error::Protocol("data before the status"));
                    }
                    if length > self.max_body - answer.body.len() {
                        return Err(Error::TooLong);
                    }
                    answer.body.extend_from_slice(&data);
                    answer.ended = end_stream;
                    if length > 0 {
                        answer.idle = 0;
                    }
                }
                // Give back what the frame took of the two windows, which counts its padding.
                if self.length > 0 {
                    let increment = self.length as u32;
                    self.put(&Frame::WindowUpdate { stream: 0, increment })?;
                    if stream == answer.stream && !end_stream {
                        self.put(&Frame::WindowUpdate { stream, increment })?;
                    }
                }
            }
            Frame::Settings { ack: false, params } => self.settings(&params, Some(answer))?,
            Frame::Ping { ack: false, data } => self.put(&Frame::Ping { ack: true, data })?,
            Frame::WindowUpdate { stream, increment } => {
                if stream == 0 {
                    self.window += increment as i64;
                } else if stream == answer.stream {
                    answer.window += increment as i64;
                }
                if self.window > frame::MAX_WINDOW as i64 || answer.window > frame::MAX_WINDOW as i64 {
                    return Err(Error::Protocol("a window larger than HTTP/2 allows"));
                }
            }
            Frame::RstStream { stream, code } => {
                if stream == answer.stream {
                    return Err(Error::Reset(code));
                }
            }
            Frame::GoAway { last_stream, code, .. } => {
                if last_stream < answer.stream {
                    return Err(Error::GoneAway(code));
                }
            }
            Frame::PushPromise { .. } => return Err(Error::Protocol("a push, which was refused")),
            _ => {}
        }
        Ok(())
    }

    fn header_block(
        &mut self,
        stream: u32,
        end_stream: bool,
        end_headers: bool,
        block: Vec<u8>,
        answer: &mut Exchange,
    ) -> Result<(), Error> {
        if block.len() > MAX_HEADERS {
            return Err(Error::TooLong);
        }
        if !end_headers {
            answer.block = Some((stream, end_stream, block));
            return Ok(());
        }
        // Every block is read, also of a stream that was left: the table of the two sides has to agree.
        let fields = match self.decoder.decode(&block) {
            Ok(fields) => fields,
            Err(_) => return Err(Error::Protocol("a header block that cannot be read")),
        };
        if stream != answer.stream {
            return Ok(());
        }
        if answer.status != 0 {
            // Trailers. They are not kept.
            if !end_stream {
                return Err(Error::Protocol("trailers that do not end the stream"));
            }
            answer.ended = true;
            return Ok(());
        }
        let mut status = 0;
        let mut kept = Vec::new();
        let mut index = 0;
        while index < fields.len() {
            let header = &fields[index];
            if index == 0 && header.name.as_slice() == b":status" {
                status = number(&header.value)?;
            } else if header.name.first() == Some(&b':') {
                return Err(Error::Protocol("a pseudo-header that an answer may not have"));
            } else {
                kept.push(header.clone());
            }
            index += 1;
        }
        if status == 0 {
            return Err(Error::Protocol("an answer with no status"));
        }
        // An interim answer, such as 100: the final one follows.
        if status < 200 {
            if end_stream {
                return Err(Error::Protocol("an interim answer that ends the stream"));
            }
            return Ok(());
        }
        answer.status = status;
        answer.headers = kept;
        answer.ended = end_stream;
        Ok(())
    }

    fn settings(&mut self, params: &[(u16, u32)], answer: Option<&mut Exchange>) -> Result<(), Error> {
        let before = self.initial_window;
        let mut index = 0;
        while index < params.len() {
            let (id, value) = params[index];
            if id == setting::INITIAL_WINDOW_SIZE {
                self.initial_window = value as i64;
            } else if id == setting::MAX_FRAME_SIZE {
                self.max_frame = value as usize;
            } else if id == setting::HEADER_TABLE_SIZE {
                let size = value as usize;
                self.encoder.set_max_table_size(if size < DEFAULT_TABLE_SIZE { size } else { DEFAULT_TABLE_SIZE });
            }
            index += 1;
        }
        if let Some(answer) = answer {
            answer.window += self.initial_window - before;
        }
        self.put(&Frame::Settings { ack: true, params: Vec::new() })
    }

    fn put(&mut self, one: &Frame) -> Result<(), Error> {
        let mut out = Vec::new();
        frame::encode(one, &mut out);
        self.write(&out)
    }

    fn write(&mut self, bytes: &[u8]) -> Result<(), Error> {
        match self.stream.write_all(bytes) {
            Ok(()) => {}
            Err(error) => return Err(Error::Io(error.kind())),
        }
        match self.stream.flush() {
            Ok(()) => Ok(()),
            Err(error) => Err(Error::Io(error.kind())),
        }
    }

    // The next frame of the server.
    fn frame(&mut self) -> Result<Frame, Error> {
        let mut buffer = vec![0u8; 4096];
        loop {
            match frame::decode(&self.input, frame::DEFAULT_MAX_FRAME_SIZE) {
                Ok(Some((found, used))) => {
                    self.input = self.input[used..].to_vec();
                    self.length = used - frame::HEADER_LEN;
                    return Ok(found);
                }
                Ok(None) => {}
                Err(_) => return Err(Error::Protocol("a bad frame")),
            }
            match self.stream.read(&mut buffer) {
                Ok(0) => return Err(Error::Io(std::io::ErrorKind::UnexpectedEof)),
                Ok(count) => self.input.extend_from_slice(&buffer[..count]),
                Err(error) => {
                    if error.kind() != std::io::ErrorKind::Interrupted {
                        return Err(Error::Io(error.kind()));
                    }
                }
            }
        }
    }
}

// A field of a request. A line end or a zero in it would be another field for who reads it.
fn field(name: &str, value: &str) -> Result<Header, Error> {
    let bytes = value.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'\r' || bytes[index] == b'\n' || bytes[index] == 0 {
            return Err(Error::Header);
        }
        index += 1;
    }
    Ok(Header::new(name.as_bytes(), bytes))
}

// Whether a caller may give a field of this name (RFC 9113 section 8.2).
fn allowed(name: &str) -> bool {
    let bytes = name.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte <= b' ' || byte >= 0x7f || byte == b':' || (byte >= b'A' && byte <= b'Z') {
            return false;
        }
        index += 1;
    }
    !bytes.is_empty()
        && name != "connection"
        && name != "keep-alive"
        && name != "proxy-connection"
        && name != "transfer-encoding"
        && name != "upgrade"
        && name != "host"
}

// The status: three digits.
fn number(value: &[u8]) -> Result<u16, Error> {
    let mut status: u16 = 0;
    let mut index = 0;
    if value.len() != 3 {
        return Err(Error::Protocol("a status that is not three digits"));
    }
    while index < 3 {
        if value[index] < b'0' || value[index] > b'9' {
            return Err(Error::Protocol("a status that is not three digits"));
        }
        status = status * 10 + (value[index] - b'0') as u16;
        index += 1;
    }
    if status < 100 {
        return Err(Error::Protocol("a status below 100"));
    }
    Ok(status)
}
