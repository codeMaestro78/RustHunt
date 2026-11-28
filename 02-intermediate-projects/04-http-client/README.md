# Loopback HTTP response client

A local health-check client can read a canned response or issue a GET to a trusted loopback service.

## Expected behavior

Read the HTTP/1.1 response status and a single bounded Content-Length body. Match header names case-insensitively. Continue until the declared byte count is read, responding with an error at premature EOF. Reject unsupported coding and invalid framing.

## Run and test

From this directory:

```sh
cargo run
cargo test
```

The starter builds and some behavior tests fail. Record the initial run and
your investigation in the [debugging journal](DEBUGGING_JOURNAL.md).

## Learning objectives

- Difficulty — Intermediate
- Estimated time — 85 minutes
- Intentional defects — 2
- Prerequisites — `fundamentals/08-slices`, `fundamentals/13-strings`, `fundamentals/14-error-handling`, `beginner/06-file-reader`
- Concepts — TcpStream, buffered I/O, short reads, typed framing errors
- Debugging objective — Reproduce differences between contiguous fixture input and segmented transport reads.

## Known limitations

Training subset for one loopback request per connection. No TLS, chunked coding, persistent connections, redirects, interim responses, or bodyless statuses such as 204. Demo defaults to an in-memory response.

## Protocol reference

See [RFC 9110 field names](https://www.rfc-editor.org/rfc/rfc9110.html#section-5.1)
and [RFC 9112 message body length](https://www.rfc-editor.org/rfc/rfc9112.html#section-6.3).
