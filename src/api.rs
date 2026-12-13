//! Minimal HTTP/1.1 client for the loopback `bw serve` Vault Management API.
//!
//! Only loopback hosts are accepted: the API returns decrypted vault data, so
//! it must never be pointed at a remote machine.

use crate::i18n::{tr, tr_format};
use anyhow::{Context, Result, anyhow, bail};
use serde_json::Value;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct Api {
    addr: SocketAddr,
    host_header: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Unauthenticated,
    Locked,
    Unlocked,
}

#[derive(Debug, Clone)]
pub struct VaultStatus {
    pub status: Status,
    pub email: String,
    pub server_url: String,
    pub last_sync: Option<String>,
}

impl Api {
    pub fn from_env() -> Result<Self> {
        let port: u16 = std::env::var("bwport")
            .ok()
            .filter(|p| !p.trim().is_empty())
            .map(|p| p.trim().parse())
            .transpose()
            .context("bwport must be a port number")?
            .unwrap_or(8087);
        // BWUI_API is a test hook (stub server); it is still loopback-only.
        if let Ok(raw) = std::env::var("BWUI_API") {
            let addr: SocketAddr = raw
                .trim()
                .trim_start_matches("http://")
                .trim_end_matches('/')
                .parse()
                .context("BWUI_API must be http://127.0.0.1:PORT")?;
            return Self::new(addr);
        }
        Self::new(SocketAddr::from(([127, 0, 0, 1], port)))
    }

    pub fn new(addr: SocketAddr) -> Result<Self> {
        if !addr.ip().is_loopback() {
            bail!("bw serve must listen on loopback");
        }
        Ok(Self {
            host_header: format!("localhost:{}", addr.port()),
            addr,
        })
    }

    pub fn port(&self) -> u16 {
        self.addr.port()
    }

    pub fn is_listening(&self) -> bool {
        TcpStream::connect_timeout(&self.addr, Duration::from_millis(300)).is_ok()
    }

    pub fn get(&self, path: &str) -> Result<Value> {
        self.request("GET", path, None, Duration::from_secs(10))
    }

    pub fn post(&self, path: &str, body: Option<&Value>, timeout: Duration) -> Result<Value> {
        self.request("POST", path, body, timeout)
    }

    pub fn put(&self, path: &str, body: &Value) -> Result<Value> {
        self.request("PUT", path, Some(body), Duration::from_secs(20))
    }

    /// Unwraps `{ success, data }`, turning `{ success: false, message }` into an error.
    pub fn data(resp: Value) -> Result<Value> {
        if resp.get("success").and_then(Value::as_bool) == Some(true) {
            Ok(resp.get("data").cloned().unwrap_or(Value::Null))
        } else {
            let msg = resp.get("message").and_then(Value::as_str).unwrap_or(tr(
                "Bitwarden request failed",
                "Bitwarden 요청이 실패했습니다",
            ));
            Err(anyhow!(msg.to_string()))
        }
    }

    pub fn status(&self) -> Result<VaultStatus> {
        let data = Self::data(self.get("/status")?)?;
        let t = data.get("template").unwrap_or(&data);
        let s = t.get("status").and_then(Value::as_str).unwrap_or("");
        let status = match s {
            "unlocked" => Status::Unlocked,
            "locked" => Status::Locked,
            "unauthenticated" => Status::Unauthenticated,
            other => bail!(tr_format!(
                "Unknown vault status ({other})",
                "알 수 없는 상태: {other}"
            )),
        };
        let str_of = |k: &str| {
            t.get(k)
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string()
        };
        Ok(VaultStatus {
            status,
            email: str_of("userEmail"),
            server_url: str_of("serverUrl"),
            last_sync: t
                .get("lastSync")
                .and_then(Value::as_str)
                .map(str::to_string),
        })
    }

    pub fn items(&self) -> Result<Vec<Value>> {
        match Self::data(self.get("/list/object/items")?)? {
            Value::Object(mut o) => match o.remove("data") {
                Some(Value::Array(a)) => Ok(a),
                _ => Ok(Vec::new()),
            },
            _ => Ok(Vec::new()),
        }
    }

    pub fn folders(&self) -> Result<Vec<(String, String)>> {
        let data = Self::data(self.get("/list/object/folders")?)?;
        Ok(data
            .get("data")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|f| {
                        Some((
                            f.get("id")?.as_str()?.to_string(),
                            f.get("name")?.as_str()?.to_string(),
                        ))
                    })
                    .collect()
            })
            .unwrap_or_default())
    }

    pub fn item(&self, id: &str) -> Result<Value> {
        Self::data(self.get(&format!("/object/item/{}", encode(id)))?)
    }

    pub fn totp(&self, id: &str) -> Result<String> {
        let data = Self::data(self.get(&format!("/object/totp/{}", encode(id)))?)?;
        data.get("data")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| anyhow!(tr("No TOTP code is available", "TOTP 코드가 없습니다")))
    }

    fn request(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
        timeout: Duration,
    ) -> Result<Value> {
        let mut stream = TcpStream::connect_timeout(&self.addr, Duration::from_millis(800))
            .context(tr(
                "Cannot connect to Bitwarden",
                "Bitwarden 서비스에 연결할 수 없습니다",
            ))?;
        stream.set_read_timeout(Some(timeout))?;
        stream.set_write_timeout(Some(Duration::from_secs(5)))?;

        let payload = body.map(|b| b.to_string()).unwrap_or_default();
        let mut req = format!(
            "{method} {path} HTTP/1.1\r\nHost: {}\r\nAccept: application/json\r\nConnection: close\r\n",
            self.host_header
        );
        if body.is_some() {
            req.push_str("Content-Type: application/json\r\n");
        }
        req.push_str(&format!("Content-Length: {}\r\n\r\n", payload.len()));
        let mut bytes = req.into_bytes();
        bytes.extend_from_slice(payload.as_bytes());
        stream.write_all(&bytes)?;
        // The request may contain the master password; drop it promptly.
        zero(&mut bytes);

        let mut raw = Vec::with_capacity(16 * 1024);
        stream.read_to_end(&mut raw)?;
        let resp = parse_response(&raw);
        zero(&mut raw);
        resp
    }
}

fn zero(buf: &mut [u8]) {
    for b in buf.iter_mut() {
        // Volatile write so the optimiser keeps the wipe.
        unsafe { std::ptr::write_volatile(b, 0) };
    }
}

pub fn encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn parse_response(raw: &[u8]) -> Result<Value> {
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| anyhow!(tr("Invalid HTTP response", "잘못된 HTTP 응답")))?;
    let head = std::str::from_utf8(&raw[..split])
        .context(tr("Invalid HTTP header", "잘못된 HTTP 헤더"))?;
    let mut body = raw[split + 4..].to_vec();
    let mut lines = head.split("\r\n");
    let status_line = lines.next().unwrap_or_default();
    let code: u16 = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|c| c.parse().ok())
        .unwrap_or(0);
    let chunked = lines.any(|l| {
        let l = l.to_ascii_lowercase();
        l.starts_with("transfer-encoding:") && l.contains("chunked")
    });
    if chunked {
        body = dechunk(&body)?;
    }
    let value: Value = if body.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&body)
            .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(&body).trim().to_string()))
    };
    if code >= 400 && value.get("success").is_none() {
        let msg = match &value {
            Value::String(s) if !s.is_empty() => s.clone(),
            _ => format!("HTTP {code}"),
        };
        bail!(msg);
    }
    Ok(value)
}

fn dechunk(mut data: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(data.len());
    loop {
        let line_end = data
            .windows(2)
            .position(|w| w == b"\r\n")
            .ok_or_else(|| anyhow!(tr("Invalid HTTP chunk", "잘못된 chunk")))?;
        let size_str = std::str::from_utf8(&data[..line_end])?;
        let size = usize::from_str_radix(size_str.split(';').next().unwrap_or("").trim(), 16)?;
        data = &data[line_end + 2..];
        if size == 0 {
            break;
        }
        if data.len() < size {
            bail!(tr("Incomplete HTTP chunk", "잘린 chunk"));
        }
        out.extend_from_slice(&data[..size]);
        data = data.get(size + 2..).unwrap_or_default();
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plain_and_chunked() {
        let plain = b"HTTP/1.1 200 OK\r\nContent-Length: 16\r\n\r\n{\"success\":true}";
        assert_eq!(parse_response(plain).unwrap()["success"], true);
        let chunked =
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n7\r\n{\"a\":1,\r\n4\r\n\"b\":\r\n2\r\n2}\r\n0\r\n\r\n";
        assert_eq!(parse_response(chunked).unwrap()["b"], 2);
    }

    #[test]
    fn http_error_without_envelope_is_error() {
        let raw = b"HTTP/1.1 400 Bad Request\r\n\r\nInvalid origin";
        assert!(parse_response(raw).is_err());
    }

    #[test]
    fn refuses_remote_hosts() {
        assert!(Api::new("10.0.0.1:8087".parse().unwrap()).is_err());
        assert!(Api::new("127.0.0.1:8087".parse().unwrap()).is_ok());
    }

    #[test]
    fn encodes_path_segments() {
        assert_eq!(encode("ab-12_x"), "ab-12_x");
        assert_eq!(encode("a/b c"), "a%2Fb%20c");
    }
}
