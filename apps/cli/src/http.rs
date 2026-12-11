//! Minimal HTTP/1.1 client for the fixed loopback API.
//!
//! The client speaks to `127.0.0.1` only, sends no `Origin` (non-browser
//! clients do not), and reads one response per connection. This mirrors the
//! readiness probe the Desktop already uses, without adding an HTTP
//! dependency to the console build. Two shapes exist: buffered requests
//! (the overwhelmingly common JSON calls, capped at `MAX_RESPONSE_BYTES`)
//! and streaming ones for portable archives, whose bodies move between a
//! file and the wire without ever being held whole in memory.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

pub const MAX_RESPONSE_BYTES: usize = 16 * 1024 * 1024;
const MAX_HEAD_BYTES: usize = 64 * 1024;
const READ_CHUNK: usize = 64 * 1024;
/// Socket timeout for streaming archive transfers: each read/write waits
/// at most this long, so a large archive is bounded per-operation rather
/// than end-to-end.
const STREAMING_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Debug, Clone)]
pub struct ApiResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl ApiResponse {
    #[must_use]
    pub fn header(&self, name: &str) -> Option<String> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.clone())
    }
}

/// Response status and headers with the body already consumed (streamed
/// to a writer by `request_to_writer`).
#[derive(Debug, Clone)]
pub struct ResponseHead {
    pub status: u16,
    pub headers: Vec<(String, String)>,
}

impl ResponseHead {
    #[must_use]
    pub fn header(&self, name: &str) -> Option<String> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.clone())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HttpError {
    /// The loopback listener refused the connection (runtime going away).
    ConnectRefused,
    Timeout,
    Io(String),
    TooLarge,
    Malformed,
}

impl HttpError {
    #[must_use]
    pub fn describe(&self) -> String {
        match self {
            Self::ConnectRefused => "The local API listener refused the connection.".to_string(),
            Self::Timeout => "The local API request timed out.".to_string(),
            Self::Io(detail) => format!("The local API request failed: {detail}"),
            Self::TooLarge => "The local API response exceeded the size limit.".to_string(),
            Self::Malformed => "The local API response was not valid HTTP.".to_string(),
        }
    }
}

fn io_error(error: std::io::Error) -> HttpError {
    match error.kind() {
        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut => HttpError::Timeout,
        _ => HttpError::Io(error.to_string()),
    }
}

fn connect(api_port: u16, timeout: Duration) -> Result<TcpStream, HttpError> {
    let address = SocketAddr::from(([127, 0, 0, 1], api_port));
    let stream =
        TcpStream::connect_timeout(&address, timeout).map_err(|error| match error.kind() {
            std::io::ErrorKind::ConnectionRefused => HttpError::ConnectRefused,
            std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock => HttpError::Timeout,
            _ => HttpError::Io(error.to_string()),
        })?;
    stream
        .set_read_timeout(Some(timeout))
        .map_err(|error| HttpError::Io(error.to_string()))?;
    stream
        .set_write_timeout(Some(timeout))
        .map_err(|error| HttpError::Io(error.to_string()))?;
    Ok(stream)
}

fn write_request_head(
    stream: &mut TcpStream,
    api_port: u16,
    method: &str,
    path: &str,
    extra_headers: &[(&str, &str)],
    content_type: Option<&str>,
    content_length: Option<u64>,
) -> Result<(), HttpError> {
    let mut request_text = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{api_port}\r\nAccept: application/json\r\nConnection: close\r\n"
    );
    for (name, value) in extra_headers {
        request_text.push_str(&format!("{name}: {value}\r\n"));
    }
    if let Some(content_type) = content_type {
        request_text.push_str(&format!("Content-Type: {content_type}\r\n"));
    }
    if let Some(content_length) = content_length {
        request_text.push_str(&format!("Content-Length: {content_length}\r\n"));
    }
    request_text.push_str("\r\n");
    stream.write_all(request_text.as_bytes()).map_err(io_error)
}

/// One buffered response body reader over a connection: bytes past the
/// response head have already been read, the rest streams on demand.
/// Chunked, fixed-length, and close-delimited bodies all decode through
/// the same path, counting decoded bytes against a caller-set cap.
struct BodyReader<'a> {
    stream: &'a mut TcpStream,
    buffer: Vec<u8>,
    start: usize,
    eof: bool,
}

impl<'a> BodyReader<'a> {
    fn fill(&mut self) -> Result<bool, HttpError> {
        if self.eof {
            return Ok(false);
        }
        if self.start > 0 {
            self.buffer.drain(..self.start);
            self.start = 0;
        }
        let mut chunk = [0_u8; READ_CHUNK];
        match self.stream.read(&mut chunk) {
            Ok(0) => {
                self.eof = true;
                Ok(false)
            }
            Ok(read) => {
                self.buffer.extend_from_slice(&chunk[..read]);
                Ok(true)
            }
            Err(error) => Err(io_error(error)),
        }
    }

    fn available(&self) -> usize {
        self.buffer.len() - self.start
    }

    /// The next CRLF-terminated line without its terminator, or `None` at
    /// end of stream with nothing buffered.
    fn read_line(&mut self) -> Result<Option<Vec<u8>>, HttpError> {
        loop {
            if let Some(end) = self.buffer[self.start..]
                .windows(2)
                .position(|pair| pair == b"\r\n")
            {
                let line = self.buffer[self.start..self.start + end].to_vec();
                self.start += end + 2;
                return Ok(Some(line));
            }
            if !self.fill()? {
                if self.available() == 0 {
                    return Ok(None);
                }
                let line = self.buffer[self.start..].to_vec();
                self.start = self.buffer.len();
                return Ok(Some(line));
            }
        }
    }

    fn take_into(
        &mut self,
        writer: &mut dyn Write,
        count: u64,
        written: &mut u64,
        cap: u64,
    ) -> Result<(), HttpError> {
        let mut remaining = count;
        while remaining > 0 {
            if self.available() == 0 && !self.fill()? {
                return Err(HttpError::Malformed);
            }
            let take = (self.available() as u64).min(remaining);
            if *written + take > cap {
                return Err(HttpError::TooLarge);
            }
            let end = self.start + take as usize;
            writer
                .write_all(&self.buffer[self.start..end])
                .map_err(|error| HttpError::Io(error.to_string()))?;
            self.start = end;
            *written += take;
            remaining -= take;
        }
        Ok(())
    }

    fn copy_chunked(
        &mut self,
        writer: &mut dyn Write,
        written: &mut u64,
        cap: u64,
    ) -> Result<(), HttpError> {
        loop {
            let Some(line) = self.read_line()? else {
                return Err(HttpError::Malformed);
            };
            let text = std::str::from_utf8(&line).map_err(|_| HttpError::Malformed)?;
            let size_text = text.split(';').next().unwrap_or("").trim();
            let size = u64::from_str_radix(size_text, 16).map_err(|_| HttpError::Malformed)?;
            if size == 0 {
                // Trailer lines run until an empty line (or end of stream).
                loop {
                    match self.read_line()? {
                        Some(line) if line.is_empty() => return Ok(()),
                        Some(_) => {}
                        None => return Ok(()),
                    }
                }
            }
            self.take_into(writer, size, written, cap)?;
            // Chunk data is followed by CRLF.
            let mut terminator = [0_u8; 2];
            let mut filled = 0;
            while filled < 2 {
                if self.available() == 0 && !self.fill()? {
                    return Err(HttpError::Malformed);
                }
                let take = (self.available()).min(2 - filled);
                terminator[filled..filled + take]
                    .copy_from_slice(&self.buffer[self.start..self.start + take]);
                self.start += take;
                filled += take;
            }
            if &terminator != b"\r\n" {
                return Err(HttpError::Malformed);
            }
        }
    }

    fn copy_until_eof(
        &mut self,
        writer: &mut dyn Write,
        written: &mut u64,
        cap: u64,
    ) -> Result<(), HttpError> {
        loop {
            if self.available() > 0 {
                let take = self.available() as u64;
                if *written + take > cap {
                    return Err(HttpError::TooLarge);
                }
                let end = self.buffer.len();
                writer
                    .write_all(&self.buffer[self.start..end])
                    .map_err(|error| HttpError::Io(error.to_string()))?;
                self.start = end;
                *written += take;
            }
            if !self.fill()? {
                return Ok(());
            }
        }
    }
}

fn read_response_head(stream: &mut TcpStream) -> Result<(ResponseHead, BodyReader<'_>), HttpError> {
    let mut buffer: Vec<u8> = Vec::new();
    let head_end = loop {
        if let Some(position) = buffer.windows(4).position(|window| window == b"\r\n\r\n") {
            break position;
        }
        if buffer.len() > MAX_HEAD_BYTES {
            return Err(HttpError::Malformed);
        }
        let mut chunk = [0_u8; READ_CHUNK];
        match stream.read(&mut chunk) {
            Ok(0) => return Err(HttpError::Malformed),
            Ok(read) => buffer.extend_from_slice(&chunk[..read]),
            Err(error) => return Err(io_error(error)),
        }
    };
    let head = String::from_utf8_lossy(&buffer[..head_end]).into_owned();
    let mut lines = head.lines();
    let status_line = lines.next().ok_or(HttpError::Malformed)?;
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|value| value.parse().ok())
        .ok_or(HttpError::Malformed)?;
    let mut headers = Vec::new();
    for line in lines {
        if let Some((name, value)) = line.split_once(':') {
            headers.push((name.trim().to_string(), value.trim().to_string()));
        }
    }
    let leftover = buffer[head_end + 4..].to_vec();
    let reader = BodyReader {
        stream,
        buffer: leftover,
        start: 0,
        eof: false,
    };
    Ok((ResponseHead { status, headers }, reader))
}

fn header_value(headers: &[(String, String)], name: &str) -> Option<String> {
    headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.clone())
}

fn copy_body(
    reader: &mut BodyReader<'_>,
    headers: &[(String, String)],
    writer: &mut dyn Write,
    cap: u64,
) -> Result<u64, HttpError> {
    let mut written: u64 = 0;
    let chunked = header_value(headers, "transfer-encoding")
        .is_some_and(|value| value.to_ascii_lowercase().contains("chunked"));
    if chunked {
        reader.copy_chunked(writer, &mut written, cap)?;
    } else if let Some(length) =
        header_value(headers, "content-length").and_then(|value| value.trim().parse::<u64>().ok())
    {
        reader.take_into(writer, length, &mut written, cap)?;
    } else {
        reader.copy_until_eof(writer, &mut written, cap)?;
    }
    Ok(written)
}

/// Perform one request without a body against the fixed loopback API port.
pub fn request(
    api_port: u16,
    method: &str,
    path: &str,
    extra_headers: &[(&str, &str)],
    timeout: Duration,
) -> Result<ApiResponse, HttpError> {
    request_with_body(api_port, method, path, extra_headers, None, timeout)
}

/// Perform one request against the fixed loopback API port, optionally with
/// a raw request body (used for JSON payloads). The response body is
/// buffered up to `MAX_RESPONSE_BYTES`.
pub fn request_with_body(
    api_port: u16,
    method: &str,
    path: &str,
    extra_headers: &[(&str, &str)],
    body: Option<&[u8]>,
    timeout: Duration,
) -> Result<ApiResponse, HttpError> {
    let content_type = body.map(|_| "application/json");
    let content_length = body.map(|bytes| bytes.len() as u64);
    let mut stream = connect(api_port, timeout)?;
    write_request_head(
        &mut stream,
        api_port,
        method,
        path,
        extra_headers,
        content_type,
        content_length,
    )?;
    if let Some(bytes) = body {
        stream.write_all(bytes).map_err(io_error)?;
    }
    let (head, mut reader) = read_response_head(&mut stream)?;
    let mut buffered: Vec<u8> = Vec::new();
    copy_body(
        &mut reader,
        &head.headers,
        &mut buffered,
        MAX_RESPONSE_BYTES as u64,
    )?;
    Ok(ApiResponse {
        status: head.status,
        headers: head.headers,
        body: buffered,
    })
}

/// Perform one request whose body streams from `reader` (exactly
/// `content_length` bytes are sent) and buffer the response as in
/// `request_with_body`. Used to upload a portable archive file without
/// holding it in memory.
pub fn request_with_reader(
    api_port: u16,
    method: &str,
    path: &str,
    extra_headers: &[(&str, &str)],
    content_type: &str,
    content_length: u64,
    reader: &mut dyn Read,
) -> Result<ApiResponse, HttpError> {
    let mut stream = connect(api_port, STREAMING_TIMEOUT)?;
    write_request_head(
        &mut stream,
        api_port,
        method,
        path,
        extra_headers,
        Some(content_type),
        Some(content_length),
    )?;
    let mut remaining = content_length;
    let mut chunk = [0_u8; READ_CHUNK];
    while remaining > 0 {
        let want = (chunk.len() as u64).min(remaining).max(1) as usize;
        let read = reader.read(&mut chunk[..want]).map_err(io_error)?;
        if read == 0 {
            return Err(HttpError::Io(
                "request body ended before its declared length".to_string(),
            ));
        }
        stream.write_all(&chunk[..read]).map_err(io_error)?;
        remaining -= read as u64;
    }
    let (head, mut body_reader) = read_response_head(&mut stream)?;
    let mut buffered: Vec<u8> = Vec::new();
    copy_body(
        &mut body_reader,
        &head.headers,
        &mut buffered,
        MAX_RESPONSE_BYTES as u64,
    )?;
    Ok(ApiResponse {
        status: head.status,
        headers: head.headers,
        body: buffered,
    })
}

/// Perform one request and stream the response body to `writer`, counting
/// decoded bytes against `cap` (the writer receives nothing past the cap).
/// Returns the number of body bytes written.
pub fn request_to_writer(
    api_port: u16,
    method: &str,
    path: &str,
    extra_headers: &[(&str, &str)],
    body: Option<&[u8]>,
    cap: u64,
    writer: &mut dyn Write,
) -> Result<(ResponseHead, u64), HttpError> {
    let content_length = body.map(|bytes| bytes.len() as u64);
    let content_type = body.map(|_| "application/json");
    let mut stream = connect(api_port, STREAMING_TIMEOUT)?;
    write_request_head(
        &mut stream,
        api_port,
        method,
        path,
        extra_headers,
        content_type,
        content_length,
    )?;
    if let Some(bytes) = body {
        stream.write_all(bytes).map_err(io_error)?;
    }
    let (head, mut reader) = read_response_head(&mut stream)?;
    let written = copy_body(&mut reader, &head.headers, writer, cap)?;
    Ok((head, written))
}

/// Percent-encode one path segment (opaque handles stay untouched when safe).
#[must_use]
pub fn encode_path_segment(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char)
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

/// The runtime ID from `GET /health/ready` when it reports ready, else None.
#[must_use]
pub fn readiness_runtime_id(api_port: u16, timeout: Duration) -> Option<String> {
    request(api_port, "GET", "/health/ready", &[], timeout)
        .ok()
        .filter(|response| (200..300).contains(&response.status))
        .and_then(|response| {
            serde_json::from_slice::<serde_json::Value>(&response.body)
                .ok()
                .and_then(|value| {
                    value
                        .get("runtimeId")
                        .and_then(serde_json::Value::as_str)
                        .map(str::to_string)
                })
        })
}

#[must_use]
pub fn is_runtime_id(value: &str) -> bool {
    value.len() == 32
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[cfg(test)]
mod tests {
    use super::{encode_path_segment, is_runtime_id, request_to_writer, HttpError};
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::time::Duration;

    #[test]
    fn runtime_ids_and_path_segments_are_checked() {
        assert!(is_runtime_id("0123456789abcdef0123456789abcdef"));
        assert!(!is_runtime_id("0123"));
        assert!(!is_runtime_id("0123456789ABCDEF0123456789abcdef"));
        assert_eq!(encode_path_segment("handle-1_2.3~x"), "handle-1_2.3~x");
        assert_eq!(encode_path_segment("a/b c"), "a%2Fb%20c");
    }

    fn serve_once(response: &'static [u8]) -> u16 {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let port = listener.local_addr().expect("addr").port();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept");
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut raw = Vec::new();
            let mut chunk = [0_u8; 1024];
            while raw.windows(4).position(|w| w == b"\r\n\r\n").is_none() {
                match stream.read(&mut chunk) {
                    Ok(0) | Err(_) => break,
                    Ok(count) => raw.extend_from_slice(&chunk[..count]),
                }
            }
            let _ = stream.write_all(response);
            let _ = stream.shutdown(std::net::Shutdown::Write);
            // Drain any request body the client already sent so closing
            // the socket cannot reset the connection under the response.
            let mut sink = [0_u8; 1024];
            loop {
                match stream.read(&mut sink) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
            }
        });
        port
    }

    #[test]
    fn streaming_decodes_chunked_and_length_bodies() {
        let chunked = serve_once(
            b"HTTP/1.1 200 OK\r\nContent-Type: application/zip\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n6\r\n world\r\n0\r\nX-Trailer: done\r\n\r\n",
        );
        let mut out: Vec<u8> = Vec::new();
        let (head, written) = request_to_writer(
            chunked,
            "POST",
            "/v1/projects/h/exports",
            &[],
            Some(br#"{"confirmed":true}"#),
            1024,
            &mut out,
        )
        .expect("chunked streams");
        assert_eq!(head.status, 200);
        assert_eq!(written, 11);
        assert_eq!(out, b"hello world");

        let length = serve_once(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\n\r\nhelloEXTRA");
        let mut out: Vec<u8> = Vec::new();
        let (_, written) = request_to_writer(length, "GET", "/x", &[], None, 1024, &mut out)
            .expect("length streams");
        assert_eq!(written, 5);
        assert_eq!(out, b"hello");
    }

    #[test]
    fn streaming_refuses_bodies_past_the_cap() {
        let port = serve_once(b"HTTP/1.1 200 OK\r\nContent-Length: 11\r\n\r\nhello world");
        let mut out: Vec<u8> = Vec::new();
        let result = request_to_writer(port, "GET", "/x", &[], None, 4, &mut out);
        assert_eq!(result.err(), Some(HttpError::TooLarge));
    }
}
