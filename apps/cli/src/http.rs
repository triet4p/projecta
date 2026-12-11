//! Minimal HTTP/1.1 client for the fixed loopback API.
//!
//! The client speaks to `127.0.0.1` only, sends no `Origin` (non-browser
//! clients do not), and reads one bounded response per connection. This
//! mirrors the readiness probe the Desktop already uses, without adding an
//! HTTP dependency to the console build.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

pub const MAX_RESPONSE_BYTES: usize = 16 * 1024 * 1024;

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

fn read_bounded(stream: &mut TcpStream) -> Result<Vec<u8>, HttpError> {
    let mut buffer = Vec::new();
    let mut chunk = [0_u8; 8192];
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => {
                if buffer.len() + read > MAX_RESPONSE_BYTES {
                    return Err(HttpError::TooLarge);
                }
                buffer.extend_from_slice(&chunk[..read]);
            }
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                return Err(HttpError::Timeout);
            }
            Err(error) => return Err(HttpError::Io(error.to_string())),
        }
    }
    Ok(buffer)
}

fn decode_chunked(body: &[u8]) -> Option<Vec<u8>> {
    let mut decoded = Vec::new();
    let mut rest = body;
    loop {
        let line_end = rest.windows(2).position(|pair| pair == b"\r\n")?;
        let size_text = std::str::from_utf8(&rest[..line_end]).ok()?;
        let size = usize::from_str_radix(size_text.trim(), 16).ok()?;
        rest = &rest[line_end + 2..];
        if size == 0 {
            return Some(decoded);
        }
        if rest.len() < size + 2 {
            return None;
        }
        decoded.extend_from_slice(&rest[..size]);
        rest = &rest[size + 2..];
    }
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
/// a raw request body (used for JSON payloads).
pub fn request_with_body(
    api_port: u16,
    method: &str,
    path: &str,
    extra_headers: &[(&str, &str)],
    body: Option<&[u8]>,
    timeout: Duration,
) -> Result<ApiResponse, HttpError> {
    let address = SocketAddr::from(([127, 0, 0, 1], api_port));
    let mut stream =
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

    let mut request_text = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{api_port}\r\nAccept: application/json\r\nConnection: close\r\n"
    );
    for (name, value) in extra_headers {
        request_text.push_str(&format!("{name}: {value}\r\n"));
    }
    if let Some(bytes) = body {
        request_text.push_str("Content-Type: application/json\r\n");
        request_text.push_str(&format!("Content-Length: {}\r\n", bytes.len()));
    }
    request_text.push_str("\r\n");
    stream
        .write_all(request_text.as_bytes())
        .map_err(|error| HttpError::Io(error.to_string()))?;
    if let Some(bytes) = body {
        stream
            .write_all(bytes)
            .map_err(|error| HttpError::Io(error.to_string()))?;
    }

    let raw = read_bounded(&mut stream)?;
    let (head, body) = split_head(&raw).ok_or(HttpError::Malformed)?;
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
    let chunked = headers.iter().any(|(name, value)| {
        name.eq_ignore_ascii_case("transfer-encoding")
            && value.to_ascii_lowercase().contains("chunked")
    });
    let body = if chunked {
        decode_chunked(body).ok_or(HttpError::Malformed)?
    } else if let Some(length) = headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .and_then(|(_, value)| value.parse::<usize>().ok())
    {
        body[..length.min(body.len())].to_vec()
    } else {
        body.to_vec()
    };
    Ok(ApiResponse {
        status,
        headers,
        body,
    })
}

fn split_head(raw: &[u8]) -> Option<(String, &[u8])> {
    if let Some(position) = raw.windows(4).position(|window| window == b"\r\n\r\n") {
        let head = String::from_utf8_lossy(&raw[..position]).into_owned();
        return Some((head, &raw[position + 4..]));
    }
    let position = raw.windows(2).position(|window| window == b"\n\n")?;
    let head = String::from_utf8_lossy(&raw[..position]).into_owned();
    Some((head, &raw[position + 2..]))
}

/// The runtime ID from `GET /health/ready` when it reports ready, else None.
#[must_use]
pub fn readiness_runtime_id(api_port: u16, timeout: Duration) -> Option<String> {
    let response = request(api_port, "GET", "/health/ready", &[], timeout).ok()?;
    if response.status != 200 {
        return None;
    }
    let document: serde_json::Value = serde_json::from_slice(&response.body).ok()?;
    if document.get("status").and_then(serde_json::Value::as_str) != Some("ready") {
        return None;
    }
    let runtime_id = document.get("runtimeId")?.as_str()?;
    is_runtime_id(runtime_id).then(|| runtime_id.to_string())
}

#[must_use]
pub fn is_runtime_id(value: &str) -> bool {
    value.len() == 32
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Percent-encode one path segment (opaque handles stay untouched when safe).
#[must_use]
pub fn encode_path_segment(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(char::from(byte));
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::{decode_chunked, encode_path_segment, is_runtime_id};

    #[test]
    fn runtime_ids_and_path_segments_are_checked() {
        assert!(is_runtime_id("0123456789abcdef0123456789abcdef"));
        assert!(!is_runtime_id("0123"));
        assert!(!is_runtime_id("0123456789ABCDEF0123456789abcdef"));
        assert_eq!(encode_path_segment("handle-1_2.3~x"), "handle-1_2.3~x");
        assert_eq!(encode_path_segment("a/b c"), "a%2Fb%20c");
    }

    #[test]
    fn chunked_bodies_decode() {
        let body = b"5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n";
        assert_eq!(decode_chunked(body), Some(b"hello world".to_vec()));
    }
}
