<!-- Written by `python3 guizo/tools/run.py refresh` from guizo/registry/features.toml. A change by hand goes there. -->

# What works today

This page has 153 things that you may look for in a language. 117 work, 29 work in part, and 7 are not there yet.

| State | What it takes |
|---|---|
| works | A test in this repository uses it, and that test passed in a public run. |
| partly | A part of it is there. The note says which. |
| not yet | It is not there. The row names an issue, or the page that says so, or nothing when nobody wrote about it. |

A test shows what it tried, and no more. The rarer methods and the corners of a thing may still be missing, and what is not on this page is not promised. [Known limitations](KNOWN_LIMITATIONS.md) has the faults that are open, and [What is guaranteed](GUARANTEES.md) says what is proved and what is only tested.

Most of this is not our work. Of the 117 that work, 82 came with Rattle, which Anthropic wrote, 12 were made here, and 23 came from other projects. **From** says it for each row.

`registry-check` compares this list with the tree on every change. It fails when a file that a row names is gone or no longer has the text that shows the thing, when the test is not among those that passed in the last record, and when something that is said to be missing has come in. The tests ran here:

| Run | What it is |
|---|---|
| [original-tests](https://github.com/cfigueiroa/guizo/actions/runs/52233933716) | Rattle's own tests, with the compiler that the site offers. [Record](../measurements/original-tests-run-52233933716.json) |
| [antt-suite](https://github.com/guizo-lang/guizo/actions/runs/52316906531) | The tests of AnTT, the checker. [Record](../measurements/antt-suite-run-52316906531.json) |
| [antt-arm64](https://github.com/guizo-lang/guizo/actions/runs/52233003638) | AnTT built and tested on Linux on ARM64. [Record](../measurements/antt-arm64-run-52233003638.json) |
| [programs](https://github.com/cfigueiroa/guizo/actions/runs/52268721631) | The programs of `guizo/programs`, proved and compared with others. [Record](../measurements/programs-run-52268721631.json) |
| [toolchain](https://github.com/cfigueiroa/guizo/actions/runs/52268616754) | The compiler, installed and used as its page says. [Record](../measurements/toolchain-run-52268616754.json) |
| [stack](https://github.com/guizo-project/guizo/actions/runs/52967425844) | The libraries of `guizo/stack`, tested and not proved. [Record](../measurements/stack-run-52967425844.json) |
| [async](https://github.com/cfigueiroa/guizo/actions/runs/52208858147) | The runtime of `guizo/stack/runtime`. [Record](../measurements/async-run-52208858147.json) |
| [cargo](https://github.com/cfigueiroa/guizo/actions/runs/51834811494) | The command of `guizo/cargo`. [Record](../measurements/cargo-run-51834811494.json) |

## The language

- **`match` with guards, bindings and slice patterns**: works<br>**Shown by:** [`//tests/language/patterns:patterns_test`](../../rattle/tests/language/patterns/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`let ... else`**: works<br>**Shown by:** [`//tests/arrays/lent:lent_test`](../../rattle/tests/arrays/lent/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Labels, and `break` with a value**: works<br>**Shown by:** [`//tests/language/forms/detours:detours_test`](../../rattle/tests/language/forms/detours/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`?` and a `main` that returns a `Result`**: works<br>**Shown by:** [`//tests/first_programs/bank:bank_test`](../../rattle/tests/first_programs/bank/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **The type `!`**: works<br>**Shown by:** [`//tests/main:never_test`](../../rattle/tests/main/never.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`const fn`, statics and `repr(u8)`**: works<br>**Shown by:** [`//tests/language/constants:constants_test`](../../rattle/tests/language/constants/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`#[derive]` of the usual traits**: works<br>**Shown by:** [`//tests/language/derives/total_order:total_order_test`](../../rattle/tests/language/derives/total_order/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`macro_rules!`**: works<br>**Shown by:** [`//tests/language/macros/rules:rules_test`](../../rattle/tests/language/macros/rules/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`env!`**: works<br>**Shown by:** [`//tests/language/macros/variables:variables_test`](../../rattle/tests/language/macros/variables/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`offset_of!`**: works<br>**Shown by:** [`//tests/language/macros/offsets:offsets_test`](../../rattle/tests/language/macros/offsets/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`#[cfg]`**: works<br>**Shown by:** [`//tests/dialect/conditions:conditions_test`](../../rattle/tests/dialect/conditions/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Raw strings, byte strings and nested comments**: works<br>**Shown by:** [`//tests/language/lexical:lexical_test`](../../rattle/tests/language/lexical/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Raw pointers**: works<br>**Shown by:** [`//tests/dialect/raw_writes:raw_writes_test`](../../rattle/tests/dialect/raw_writes/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **A panic when a sum overflows**: works<br>**Shown by:** [`//tests/dialect/panics:add_test`](../../rattle/tests/dialect/panics/add.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>A panic ends the process. Nothing unwinds, and no destructor runs.
- **Files that end in `.rs`**: works<br>**Shown by:** [`//tests/dialect/edition_2018:edition_2018_test`](../../rattle/tests/dialect/edition_2018/src/main.rs)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>The dialect is close to Rust, and not all of it. Expect to edit what you bring.
- **Procedural macros**: partly<br>**Shown by:** [from-cargo](../../guizo/crates/from-cargo)<br>**From:** Guizo<br>The compiler has none. `from-cargo` runs the macros of a project in a program of their own and gives the compiler what they wrote. The derives of `serde`, `thiserror`, `strum` and `bytemuck` work, and `async-trait`.
- **`union`, `static mut` and `repr(packed)`**: partly<br>**Shown by:** [main.rt](../../rattle/tests/dialect/unions/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>The compiler to download does not have it yet. The one that this tree builds has them, and `unsafe` is asked for to name a `static mut`.
- **`include_bytes!`**: partly<br>**Shown by:** [literals.rt](../../rattle/tests/dialect/scopes/src/literals.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>The compiler to download does not have it yet. The one that this tree builds has it.
- **`asm!`**: not yet<br>**Shown by:** [what says so](../../rattle/docs/REFERENCE.md)<br>There are whole functions in assembly instead, in [C and Rust](#c-and-rust).

## Types and traits

- **Generic types with constants in them**: works<br>**Shown by:** [`//tests/arrays/owned:owned_test`](../../rattle/tests/arrays/owned/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Generic associated types, and `for<'a>` bounds**: works<br>**Shown by:** [`//tests/language/binders:binders_test`](../../rattle/tests/language/binders/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`impl Trait`, taken and returned**: works<br>**Shown by:** [`//tests/dialect/returned:returned_test`](../../rattle/tests/dialect/returned/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Trait objects, and turning one into its supertrait**: works<br>**Shown by:** [`//tests/dialect/upcasts:upcasts_test`](../../rattle/tests/dialect/upcasts/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`Any`, and getting the type back**: works<br>**Shown by:** [`//tests/dialect/downcasts:downcasts_test`](../../rattle/tests/dialect/downcasts/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Closures, boxed and called once**: works<br>**Shown by:** [`//tests/dialect/once:once_test`](../../rattle/tests/dialect/once/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Operators for your own types**: works<br>**Shown by:** [`//tests/language/operators:operators_test`](../../rattle/tests/language/operators/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Destructors, and values that must be used up**: works<br>**Shown by:** [`//tests/programs/linear:linear_test`](../../rattle/tests/programs/linear/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **More than one impl of a trait for a type, each with a name**: works<br>**Shown by:** [`//tests/language/named_impls:named_impls_test`](../../rattle/tests/language/named_impls/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>Rust does not have this.
- **Pinned borrows, `&pin mut`**: works<br>**Shown by:** [`//tests/language/pins/inferred:inferred_test`](../../rattle/tests/language/pins/inferred/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **A check, while it builds, of types that grow without end**: not yet<br>**Shown by:** [what says so](../../rattle/docs/REFERENCE.md)<br>A generic type that is too large, or that contains itself, may build and then stop the program as it runs, even a proved one.

## Async

- **`async fn` and `.await`**: works<br>**Shown by:** [`//tests/language/futures/app:app_test`](../../rattle/tests/language/futures/app/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`async fn` in a trait**: works<br>**Shown by:** [`//tests/language/hidden/stores:stores_test`](../../rattle/tests/language/hidden/stores/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Cancelling a future by dropping it, with a contract**: works<br>**Shown by:** [`//tests/programs/cancel:cancel_test`](../../rattle/tests/programs/cancel/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`Waker`**: works<br>**Shown by:** [`//tests/library/values:waker_test`](../../rattle/tests/library/values/waker.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Futures in boxes, run by a small executor**: works<br>**Shown by:** [`//tests/dialect/executor:executor_test`](../../rattle/tests/dialect/executor/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **A runtime with timers and sockets**: works<br>**Shown by:** [`reconnect`](../../guizo/stack/runtime/examples/reconnect/main.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>One thread. It is tested, and only its queue of tasks is proved. A task that panics ends the whole program.
- **Unix sockets, and waiting on any descriptor**: works<br>**Shown by:** [`runtime::tests::unix::one_thread_serves_two_connections_and_a_clock_at_once`](../../guizo/stack/runtime/src/net/unix.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>Written here, for that runtime. Tested, not proved.
- **Running a program under a limit of time and of output**: works<br>**Shown by:** [`unproved`](../../guizo/stack/runtime/src/process.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>Written here, for that runtime. Linux only, in a build with `--unproved`. The program that passes a limit is killed, and those that it started are not.
- **`async` closures that lend what they hold**: not yet<br>**Shown by:** [what says so](../../rattle/docs/REFERENCE.md)

## Collections, text and numbers

- **`Vec`**: works<br>**Shown by:** [`//tests/library/vec:joined_test`](../../rattle/tests/library/vec/joined.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`HashMap` and its entries**: works<br>**Shown by:** [`//tests/library/collections:tables_test`](../../rattle/tests/library/collections/tables.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`BTreeMap`**: works<br>**Shown by:** [`//tests/library/collections:trees_test`](../../rattle/tests/library/collections/trees.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`HashSet` and `BTreeSet`**: works<br>**Shown by:** [`//tests/library/hints:sets_test`](../../rattle/tests/library/hints/sets.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`VecDeque`**: works<br>**Shown by:** [`//tests/library/queues:wrapped_test`](../../rattle/tests/library/queues/wrapped.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`BinaryHeap`**: works<br>**Shown by:** [`//tests/library/collections:methods_test`](../../rattle/tests/library/collections/methods.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Sorting**: works<br>**Shown by:** [`//tests/library/sorting:sorts_test`](../../rattle/tests/library/sorting/sorts.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Iterators and their adapters**: works<br>**Shown by:** [`//tests/library/iterators:methods_test`](../../rattle/tests/library/iterators/methods.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Strings: searching, splitting, UTF-8**: works<br>**Shown by:** [`//tests/library/text:parts_test`](../../rattle/tests/library/text/parts.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Formatting: `{:?}`, `{:#?}`, widths, precision**: works<br>**Shown by:** [`//tests/library/formatting:printing_test`](../../rattle/tests/library/formatting/printing.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Reading numbers from text**: works<br>**Shown by:** [`//tests/library/parsing:integers_test`](../../rattle/tests/library/parsing/integers.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Integers of up to 128 bits**: works<br>**Shown by:** [`//tests/library/wide:arithmetic_test`](../../rattle/tests/library/wide/arithmetic.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Floating point, with `exp`**: works<br>**Shown by:** [`//tests/library/floats:exp_test`](../../rattle/tests/library/floats/exp.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`Rc` and `RefCell`**: works<br>**Shown by:** [`//tests/library/pointers:rc_test`](../../rattle/tests/library/pointers/rc.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Errors in a box, and getting them back**: works<br>**Shown by:** [`//tests/library/errors:downcasts_test`](../../rattle/tests/library/errors/downcasts.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Vectors of numbers, `std::simd`**: works<br>**Shown by:** [`//tests/library/simd:integers_test`](../../rattle/tests/library/simd/integers.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Pages made from the doc comments of a crate**: works<br>**Shown by:** [`docs::tests::public_items_are_listed_with_their_docs_and_declarations`](../../guizo/stack/docs/src/run.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>A program and a library, as rustdoc is for Rust. It reads the text and compiles nothing. Fields, `pub use` and `/** */` comments are not read. Tested, not proved.
- **Declarations made from a C header**: works<br>**Shown by:** [`bindgen::tests::the_c_compiler_agrees_with_every_layout_and_constant`](../../guizo/stack/bindgen/src/run.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>As bindgen is for Rust. It asks a C compiler for the text of the header and for every size. What it cannot say is left out, with the reason. Tested, not proved.
- **What a terminal shows after a program wrote to it**: works<br>**Shown by:** [`terminal::tests::recorded_screens_show_what_fleetmates_reads_from_them`](../../guizo/stack/terminal/src/lib.rs)<br>**From:** [vt100-rust](https://github.com/doy/vt100-rust)<br>A library to build with, and not part of `std`. It keeps the rows, the cursor and the colours, and does no IO. It does not wrap lines again at a new size. Tested, not proved.
- **Regular expressions that give back their groups**: works<br>**Shown by:** [`regex_lite::tests::groups_are_found_by_their_names`](../../guizo/stack/regex-lite/src/string.rs)<br>**From:** [regex](https://github.com/rust-lang/regex)<br>A library to build with, and not part of `std`. A search takes time in the length of the pattern times that of the text. `(?i)`, `\d` and `\w` are those of ASCII. Tested, not proved.
- **The normal forms of Unicode (NFC, NFD, NFKC, NFKD)**: works<br>**Shown by:** [`normalization::tests::each_character_of_the_file`](../../guizo/stack/normalization/src/lib.rs)<br>**From:** [unicode-normalization](https://github.com/unicode-rs/unicode-normalization)<br>A library to build with, and not part of `std`. It passes the whole test file of the Unicode Consortium. Tested, not proved.
- **Contracts for most of the library**: partly<br>**Shown by:** [contracts.py](../../guizo/tools/guizo_tools/contracts.py)<br>**From:** Guizo<br>All of the library is proved safe, and more than half of its public functions promise more than that: `python3 guizo/tools/run.py contracts` counts them. What some iterators yield, and most of `os` and of the files, have no contract, so a proof of yours may have nothing to lean on there.
- **Allocators of your own**: partly<br>**Shown by:** [`//library/arena/tests/vector:vector_test`](../../rattle/library/arena/tests/vector/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>`Vec` and `Box` take one. The sources give one to `VecDeque` and `BinaryHeap` too, and no recorded run has their tests. `String`, the maps, `Rc` and `Arc` do not.

## Files, time and threads

- **Files and folders**: works<br>**Shown by:** [`//tests/files:files_test`](../../rattle/tests/files/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Links and metadata**: works<br>**Shown by:** [`//tests/library/paths:tree_test`](../../rattle/tests/library/paths/tree.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Buffered reading and writing**: works<br>**Shown by:** [`//tests/library/io:streams_test`](../../rattle/tests/library/io/streams.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Pipes**: works<br>**Shown by:** [`//tests/library/io:pipes_test`](../../rattle/tests/library/io/pipes.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Environment variables**: works<br>**Shown by:** [`//tests/library/process:variables_test`](../../rattle/tests/library/process/variables.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>They can be read, and not set.
- **Exit codes**: works<br>**Shown by:** [`//tests/library/process:exit_test`](../../rattle/tests/library/process/exit.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Clocks and sleeping**: works<br>**Shown by:** [`//tests/library/time:clocks_test`](../../rattle/tests/library/time/clocks.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Signals**: works<br>**Shown by:** [`//library/std/tests/system/signals:signals_test`](../../rattle/library/std/tests/system/signals/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>Seven of them.
- **Threads, also scoped ones**: works<br>**Shown by:** [`//tests/library/threads:handles_test`](../../rattle/tests/library/threads/handles.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`Mutex`, `RwLock`, `Barrier` and `Once`**: works<br>**Shown by:** [`//tests/library/threads:locks_test`](../../rattle/tests/library/threads/locks.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Channels**: works<br>**Shown by:** [`//tests/library/threads/dialect:channels_test`](../../rattle/tests/library/threads/dialect/channels.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Atomics**: works<br>**Shown by:** [`//tests/library/threads:atomics_test`](../../rattle/tests/library/threads/atomics.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Thread locals**: works<br>**Shown by:** [`//tests/library/locals:plain_test`](../../rattle/tests/library/locals/plain.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **How many processors there are**: works<br>**Shown by:** [`//library/std/tests/system/processors:processors_test`](../../rattle/library/std/tests/system/processors/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Starting another program**: partly<br>**Shown by:** [try.sh](../../guizo/toolchain/try.sh)<br>**From:** Guizo<br>`Command` works, and takes a build with `--unproved`: no proof covers a second process. `run_with_limit` starts a program by calling C, and has a verdict. AlxcBTW and Justin Leitgeb wrote `Command`, in the repository of the Rattle Foundation.
- **Hearing when the files of a folder change**: partly<br>**Shown by:** [`watch::tests::a_new_file_is_made_and_written`](../../guizo/stack/watch/src/watcher.rs)<br>**From:** Guizo<br>A library to build with, over `inotify` of Linux. It watches folders one by one, or whole trees with `add_tree`. No recorded run has the tests of trees yet. Tested, not proved.
- **`mmap` and `io_uring`**: not yet<br>**Shown by:** [what says so](../../rattle/docs/REFERENCE.md)<br>The standard library has neither. The library `mmap` of `guizo/stack` maps files and memory through the C library, and no recorded run has its tests yet. There is no library for `io_uring`: it takes `syscall`, which is variadic, and the compiler to download refuses such a declaration.

## Networking

- **IPv4 and IPv6 addresses**: works<br>**Shown by:** [`//tests/library/net:parsing_test`](../../rattle/tests/library/net/parsing.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Messages of DNS**: works<br>**Shown by:** [`//library/std/tests/system/dns:messages_test`](../../rattle/library/std/tests/system/dns/messages.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **TCP**: works<br>**Shown by:** [`runtime::tests::net::many_streams_progress_at_once_on_one_thread`](../../rattle/library/third_party/rust/std/src/net/tcp.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>A test of [the async runtime](../stack/runtime/README.md) uses it, on one machine. No run of ours has asked for the tests of Rattle, which need a network of their own.
- **UDP**: works<br>**Shown by:** [`runtime::tests::udp::datagrams_keep_their_ends_and_name_their_sender`](../../rattle/library/third_party/rust/std/src/net/udp.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>The same as for TCP.
- **HTTP/1.1**: works<br>**Shown by:** [`client::tests::the_client_talks_to_the_stack_server`](../../guizo/stack/http/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>The library `http` opens no socket. `server` and `client` speak it over sockets. Tested, not proved.
- **Serving a folder of files**: works<br>**Shown by:** [`files::tests::files_are_served_over_a_real_socket_with_etag_range_and_conditions`](../../guizo/stack/files/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>With `ETag`, conditional requests and parts of a file. The web server `server` sends the answers. Tested, not proved.
- **Looking up the name of a host**: partly<br>**Shown by:** [README.md](../../rattle/library/std/README.md)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>The DNS loopback workflow builds the resolver fixture with the published Linux toolchain. A passing public run still needs to be recorded.
- **TLS and QUIC**: partly<br>**Shown by:** [lib.rs](../../guizo/stack/tls/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>TLS 1.3 only, and QUIC for a server alone. Experimental, and without a review. Tested, not proved, and with no hosted run yet.
- **HTTP/2**: partly<br>**Shown by:** [`server::tests::h2::http_1_and_http_2_clients_share_a_port`](../../guizo/stack/server/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>`server` speaks it over a socket, and `http2::client` asks over any stream, one request at a time. No recorded run has the tests of that client yet. The library `client` speaks HTTP/1.1 alone. Tested, not proved.
- **WebSocket**: partly<br>**Shown by:** [`ws::tests::handshake::a_client_opening_is_accepted_by_the_server_and_its_answer_by_the_client`](../../guizo/stack/ws/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>Both sides. `client` and `server` speak it over a socket, and a test of `client` does so. No recorded run has that test yet. Tested, not proved.

## C and Rust

- **Calling C**: works<br>**Shown by:** [`//tests/ffi/libc:libc_test`](../../rattle/tests/ffi/libc/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Being called from C**: works<br>**Shown by:** [`//tests/ffi/called:called_test`](../../rattle/tests/ffi/called/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>The caller's program has no verdict.
- **A library for a program in C**: works<br>**Shown by:** [`//tests/ffi/library:c_main_test`](../../rattle/tests/ffi/library/main.c)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`#[repr(transparent)]`**: works<br>**Shown by:** [`//tests/ffi/transparent:transparent_test`](../../rattle/tests/ffi/transparent/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Functions in assembly, proved against a contract**: works<br>**Shown by:** [`//tests/programs/assembly:assembly_test`](../../rattle/tests/programs/assembly/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>The processor has to be of the level x86-64-v3, and AVX2 alone is not enough.
- **A library for a program in Rust**: partly<br>**Shown by:** [main.rs](../../guizo/ci/rust-caller/main.rs)<br>**From:** Guizo<br>A program in Rust is linked with the library through `rattle imports` and `rattle link --image`, and its test calls it. `guizo/stack/record.py` lists that test as `rust_caller::a_program_in_rust_calls_a_library_made_with_guizo`, and no recorded run has it yet. No verdict covers the program.
- **`repr(C)` on an enum, and `extern "system"`**: partly<br>**Shown by:** [main.rt](../../rattle/tests/ffi/tagged_enums/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>An enum without fields, and `system`, came in with v0.1.0-alpha.7, by zimkk. The compiler that this tree builds also takes an enum with fields, as a tag and then a union, which came from Open Rattle. The test that gives one to C has not run in public yet.
- **`#[link]` and statics in `extern` blocks**: partly<br>**Shown by:** [test_libc_image.py](../../guizo/cargo/tests/test_libc_image.py)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>The compiler to download does not have them yet. The one that this tree builds has the statics of `extern "C"` blocks. It takes `#[link(name = "z")]` on such a block, and `cargo-guizo` then gives the linker `-lz`. A `kind` other than "dylib", and a build with Bazel, are left out.
- **A proof of the machine code of a program that calls C**: not yet<br>**Shown by:** [what says so](../../rattle/docs/REFERENCE.md)<br>What the C promises is taken as an axiom, and the verdict names it.

## Proofs

- **A contract on a function, with a proof that the compiler writes**: works<br>**Shown by:** [`//tests/language/proved:proved_test`](../../rattle/tests/language/proved/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>The compiler cannot write every proof. You write the others in AnTT.
- **A contract on what a program reads and writes**: works<br>**Shown by:** [`//tests/programs/cat:cat_test`](../../rattle/tests/programs/cat/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **A contract on copying a file**: works<br>**Shown by:** [`//tests/programs/cp:cp_test`](../../rattle/tests/programs/cp/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **A promise that a program never panics**: works<br>**Shown by:** [`//tests/programs/cp:cp_test`](../../rattle/tests/programs/cp/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>It may still stop when memory runs out.
- **A promise that every function ends**: works<br>**Shown by:** [`//tests/programs/cancel:cancel_test`](../../rattle/tests/programs/cancel/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **A pattern matcher, proved and compared with `grep -E`**: works<br>**Shown by:** [`same-lines`](../../guizo/programs/print_matching_lines/src/main.rt)<br>**From:** Guizo
- **A generated proof for all safe code**: not yet<br>**Shown by:** [what says so](../../rattle/docs/REFERENCE.md)<br>The compiler names what it could not prove.
- **Proofs about time**: not yet<br>**Shown by:** [what says so](../../guizo/toolchain/README.md)<br>A proof says nothing of how long a program takes, nor of what its time gives away.

## The command `guizo`

- **`guizo run`, for a file or a folder**: works<br>**Shown by:** [`run`](../../guizo/toolchain/try.sh)<br>**From:** Guizo<br>Without `--proved` it checks no proof, and says so.
- **`guizo prove`: a program only if its proof holds**: works<br>**Shown by:** [`prove`](../../guizo/toolchain/try.sh)<br>**From:** Guizo
- **A refusal that names the broken promise**: works<br>**Shown by:** [`mistake`](../../guizo/toolchain/try.sh)<br>**From:** Guizo
- **`guizo check`, and `--only` for one function**: works<br>**Shown by:** [`check-only`](../../guizo/toolchain/try.sh)<br>**From:** Guizo
- **`guizo new`**: works<br>**Shown by:** [`page-write`](../../guizo/toolchain/try.sh)<br>**From:** Guizo
- **A refusal of an axiom that nobody allowed**: works<br>**Shown by:** [`own-axiom`](../../guizo/toolchain/try.sh)<br>**From:** Guizo
- **`guizo test`**: works<br>**Shown by:** [`test`](../../guizo/cargo/cargo-guizo)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>A test proves nothing.
- **Packages, and the commands of Cargo**: partly<br>**Shown by:** [`run-with-package`](../../guizo/cargo/cargo-guizo)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>Packages come from a folder, an archive or a git repository, and there is a lock file. The command is `cargo-guizo`.
- **Crates from crates.io**: partly<br>**Shown by:** [compare.py](../../guizo/crates/tests/compare.py)<br>**From:** Guizo<br>`from-cargo` builds a project of Cargo with its dependencies, and has a patch for each crate that needs one: `serde`, `serde_json`, `thiserror`, `anyhow`, `regex`, `indexmap`, `flate2`, `libc`, `hashbrown`, `sha2`, `tokio`, `clap`, `rayon`, `chrono` and some more. Most crates do not build yet.
- **Libraries that `rustc` builds**: partly<br>**Shown by:** [Rattle.json](../../guizo/examples/window/Rattle.json)<br>**From:** Guizo<br>A crate names a folder of Cargo, and calls it by an `extern "Rust"` block, or `from-cargo` writes the calls. SQLite, `ring`, and [a window](../examples/window/README.md) with `winit` and `wgpu` work so. Numbers, text and slices cross, and a `Vec` doesn't. Linux alone, and nothing is proved.

## Tools

- **Errors that show the line and what was expected**: works<br>**Shown by:** [`//tests/errors:bodies_test`](../../rattle/tests/errors/bodies.stderr)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Building again only what changed**: works<br>**Shown by:** [`//tests/unproved:incremental_test`](../../rattle/tests/unproved/incremental.sh)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Optimised builds, at O3**: works<br>**Shown by:** [`//tests/arrays/lent:lent.o3_test`](../../rattle/tests/arrays/lent/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **`#[test]` and `#[should_panic]`**: works<br>**Shown by:** [`//tests/runner/headers:headers_test`](../../rattle/tests/runner/headers/src/lib.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **A formatter**: works<br>**Shown by:** [`//tools/format/tests:format_tests_test`](../../rattle/tools/format/tests/src/lib.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>It is not in the archive that you install.
- **An interpreter that looks for undefined behaviour**: works<br>**Shown by:** [`//compiler/interpreter/tests:interpreter_tests_test`](../../rattle/compiler/interpreter/tests/src/lib.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>It is not in the archive that you install.
- **A language server for proofs**: works<br>**Shown by:** [`what_the_front_end_caught_is_a_diagnostic`](../../antt/crates/antt-lsp/src/tests.rs)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>For AnTT, and not for the programs. It is not in the archive that you install.
- **Formatting proofs in the editor as `antt fmt` does**: works<br>**Shown by:** [`the_editor_formats_as_antt_fmt_does_and_says_why_it_does_not`](../../antt/crates/antt/tests/cli_fmt_operators.rs)<br>**From:** [Rattle](https://github.com/anthropics/rattle)
- **Names in a debugger or a profile**: partly<br>**Shown by:** [REFERENCE.md](../../rattle/docs/REFERENCE.md)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>Functions have names, and an inlined function shows as its caller. The compiler that this tree builds also gives the line where each function begins, with `-g`, and with `--baseline` that of each call of a function by its name. Other statements have no line, and nor does the inside of a function in a faster build.
- **A language server for programs**: partly<br>**Shown by:** [lib.rs](../../guizo/stack/lsp/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>Errors come from `guizo check`. Definitions, references, completion and renaming go by names, and not by types. It is not in the archive that you install: you build it. Tested, not proved.

## Libraries for programs

- **JSON, read and written**: works<br>**Shown by:** [`message-tests`](../../guizo/programs/coilson/src/lib.rt)<br>**From:** [coilson](https://github.com/iluebbe/coilson)
- **Regular expressions**: works<br>**Shown by:** [`pattern-tests`](../../guizo/programs/coilregex/src/regex.rt)<br>**From:** [coilregex](https://github.com/iluebbe/coilregex)
- **Version numbers, read, written and compared**: works<br>**Shown by:** [`version-tests`](../../guizo/programs/versions/src/lib.rt)<br>**From:** [rattlelang](https://github.com/rattlelang/rattle)
- **The wire format of Protocol Buffers**: works<br>**Shown by:** [`message-tests`](../../guizo/programs/coilproto/src/fixed.rt)<br>**From:** [coilproto](https://github.com/iluebbe/coilproto)<br>There is no compiler for `.proto` files.
- **SHA-256**: works<br>**Shown by:** [`vectors`](../../guizo/programs/sha256/src/lib.rt)<br>**From:** [rattle-sha256](https://github.com/martinshane/rattle-sha256)<br>EXPERIMENTAL, and not for secrets.
- **The binary format of the crate `postcard`**: works<br>**Shown by:** [`same-messages`](../../guizo/programs/postcard/src/lib.rt)<br>**From:** Guizo<br>The parts that our messages need.
- **Facts about the machine, in JSON**: works<br>**Shown by:** [`same-facts`](../../guizo/programs/report_host/src/main.rt)<br>**From:** Guizo
- **A command with a time limit**: works<br>**Shown by:** [`same-limits`](../../guizo/programs/run_with_limit/src/main.rt)<br>**From:** Guizo<br>It calls C, and its verdict names the three functions that it takes on trust.
- **CSV, read and written**: works<br>**Shown by:** [`csv::tests::a_record_written_is_read_back_as_the_same_fields`](../../guizo/stack/csv/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>Tested, not proved.
- **TOML, read**: works<br>**Shown by:** [`toml::tests::the_specification_example_reads`](../../guizo/stack/toml/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>Tested, not proved.
- **Dates, durations and time zones**: works<br>**Shown by:** [`datetime::tests::a_zone_file_and_its_rule_give_the_offset_at_each_instant`](../../guizo/stack/datetime/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>Tested, not proved.
- **gzip, zlib and DEFLATE, both ways**: works<br>**Shown by:** [`compress::tests::every_input_comes_back_from_inflate`](../../guizo/stack/compress/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>Tested, not proved.
- **Pictures in PNG, read, written and made smaller**: works<br>**Shown by:** [`image::png::tests::every_colour_type_depth_and_interlacing_reads_as_other_decoders_read_it`](../../guizo/stack/image/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>JPEG is not read. Tested, not proved.
- **JSON Pointer and JSON Patch**: works<br>**Shown by:** [`json::patch::tests::a1_adding_an_object_member`](../../guizo/stack/json/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>Tested, not proved.
- **A small SQL database in one file**: works<br>**Shown by:** [`db::stress_tests::index_is_rebuilt_after_commit_and_reopen`](../../guizo/stack/db/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>Tested, not proved.
- **Encryption**: partly<br>**Shown by:** [lib.rs](../../guizo/stack/crypto/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>Experimental, and without a review: not for a secret that matters. Tested, not proved, and with no hosted run yet.
- **A web server**: partly<br>**Shown by:** [`server::tests::h2::a_get_gets_its_response_over_http2`](../../guizo/stack/server/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>HTTP/1.1 and HTTP/2, and `https` puts it behind an experimental TLS. A function that panics ends its process: with the library `restart` a new one takes its place, and the connections of the old one are lost. No recorded run has its test yet. Tested, not proved.
- **An HTTP client**: partly<br>**Shown by:** [`client::tests::the_client_talks_to_the_stack_server`](../../guizo/stack/client/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>HTTP/1.1 only, over TLS 1.3 or plain. The TLS is experimental, and without a review. Tested, not proved.
- **Web apps, with accounts and sessions**: partly<br>**Shown by:** [lib.rs](../../guizo/stack/notes/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>Pages, forms, routes, a database, sign-in and signed sessions, from separate libraries. A function that panics ends its process: the library `restart` starts a new one. Tested, not proved, and with no hosted run yet.
- **Typed queries, with a table as a struct**: partly<br>**Shown by:** [`orm::tests::suite::the_embedded_database_passes_the_suite`](../../guizo/stack/orm/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>It works with the database in one file, and with PostgreSQL. Tested, not proved.
- **A client for PostgreSQL or Redis**: partly<br>**Shown by:** [lib.rs](../../guizo/stack/postgres/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>One for each, over TLS 1.3 or plain. The TLS is experimental, and without a review. Tested, not proved, and with no hosted run yet.
- **An interface on a screen or in a browser**: partly<br>**Shown by:** [`ui::tests::rendered_html_parses_back_to_the_same_tree`](../../guizo/stack/ui/src/lib.rs)<br>**From:** [open-rattle](https://github.com/openrattleorg/rattle)<br>It makes the HTML of a page. An app can also run on the server and drive the page in the browser, or show in a terminal. It cannot run in the browser, which takes WebAssembly, and on Linux it opens no window. Tested, not proved.

## Systems

- **Programs for Linux on x86-64**: works<br>**Shown by:** [`run-proved-crate`](../../guizo/toolchain/try.sh)<br>**From:** Guizo<br>The record of the run names the systems that it was tried on.
- **AnTT, the checker, on Linux on ARM64**: works<br>**Shown by:** [`build (linux)`](../../guizo/ci/antt-smoke.sh)<br>**From:** Guizo<br>The recorded run built Rattle's checker, checked its library, refused a false statement and passed all five test jobs on Linux on ARM64.
- **Programs for ARM64**: partly<br>**Shown by:** [main.rt](../../rattle/compiler/cli/link_arm64/src/main.rt), [issue 27](https://github.com/guizo-lang/guizo/issues/27)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>The program `link_arm64` of this tree turns the objects of a program into one for Linux on ARM64, and nothing about it is proved. The workflow `arm64` runs such programs there, and there is no record of it yet. The compiler to download does not have it, and there is nothing for macOS or for Windows on ARM64.
- **AnTT, the checker, on macOS**: partly<br>**Shown by:** [ANTT_ON_A_MAC.md](../../guizo/docs/ANTT_ON_A_MAC.md)<br>**From:** Guizo<br>On Apple silicon it builds, checks its library and refuses a false statement. The December 25 run had 45 launcher failures and two elaborator failures. The full macOS test matrix still awaits a passing run.
- **Programs for Windows**: partly<br>**Shown by:** [main.rt](../../rattle/compiler/cli/link_windows/src/main.rt)<br>**From:** [Rattle](https://github.com/anthropics/rattle)<br>The program `link_windows` of this tree makes programs for Windows on Linux, and nothing about them is proved. The workflow `windows` runs them there, and there is no record of it yet. The compiler to download does not have it, and the compiler does not run on Windows.
