use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use crate::error::{Error, Result};

/// Minimal WebDAV client: MKCOL, PUT, GET, HEAD, PROPFIND.
///
/// DELETE and MOVE are intentionally not implemented. A device may only add
/// its own files; the test server rejects those verbs with 405.
#[derive(Debug)]
pub struct WebDav {
    host: String,
    port: u16,
    /// Path prefix, no trailing slash. Empty when the share is at `/`.
    prefix: String,
}

#[derive(Clone, Debug)]
pub struct DavEntry {
    pub path: String,
    pub is_dir: bool,
}

pub struct HttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

impl WebDav {
    pub fn connect(base_url: &str) -> Result<Self> {
        let rest = base_url
            .strip_prefix("http://")
            .ok_or_else(|| Error::new("webdav url must be http:// for the local test server"))?;
        let (hostport, path) = match rest.find('/') {
            Some(i) => (&rest[..i], &rest[i..]),
            None => (rest, ""),
        };
        let (host, port) = match hostport.split_once(':') {
            Some((h, p)) => (
                h.to_string(),
                p.parse::<u16>()
                    .map_err(|_| Error::new("bad webdav port"))?,
            ),
            None => (hostport.to_string(), 80),
        };
        if host != "127.0.0.1" && host != "localhost" {
            return Err(Error::new(
                "webdav host must be local (127.0.0.1). This spike does not call the network.",
            ));
        }
        let prefix = path.trim_end_matches('/').to_string();
        Ok(WebDav { host, port, prefix })
    }

    pub fn mkcol(&self, path: &str) -> Result<()> {
        let status = self.request("MKCOL", path, None, None, true)?.status;
        if matches!(status, 200 | 201 | 204 | 405) {
            Ok(())
        } else {
            Err(Error::new(format!("MKCOL {path} -> {status}")))
        }
    }

    pub fn put(&self, path: &str, body: &[u8], content_type: &str) -> Result<()> {
        let status = self
            .request("PUT", path, Some(body), Some(content_type), true)?
            .status;
        if matches!(status, 200 | 201 | 204) {
            Ok(())
        } else {
            Err(Error::new(format!("PUT {path} -> {status}")))
        }
    }

    pub fn get(&self, path: &str) -> Result<Vec<u8>> {
        let res = self.request("GET", path, None, None, true)?;
        if res.status != 200 {
            return Err(Error::new(format!("GET {path} -> {}", res.status)));
        }
        Ok(res.body)
    }

    pub fn exists(&self, path: &str) -> Result<bool> {
        // HEAD has a Content-Length and no body. Don't treat that as a short read.
        let status = self.request("HEAD", path, None, None, false)?.status;
        Ok(status == 200)
    }

    pub fn list(&self, path: &str) -> Result<Vec<DavEntry>> {
        let body = br#"<?xml version="1.0" encoding="utf-8"?>
<D:propfind xmlns:D="DAV:"><D:prop><D:resourcetype/><D:getcontentlength/></D:prop></D:propfind>"#;
        let res = self.request("PROPFIND", path, Some(body), Some("application/xml"), true)?;
        if res.status != 207 && res.status != 200 {
            return Err(Error::new(format!("PROPFIND {path} -> {}", res.status)));
        }
        let text = String::from_utf8_lossy(&res.body);
        let self_path = self.abs_path(path);
        let mut entries = Vec::new();
        for href in extract_hrefs(&text) {
            let href = href.trim_end_matches(|c: char| c == ' ').to_string();
            if href.trim_end_matches('/') == self_path.trim_end_matches('/') {
                continue;
            }
            let is_dir = href.ends_with('/');
            entries.push(DavEntry { path: href, is_dir });
        }
        Ok(entries)
    }

    /// Used by tests to prove the server refuses verbs the client never sends
    /// during sync. Sync itself does not call this.
    pub fn raw(&self, method: &str, path: &str) -> Result<u16> {
        Ok(self.request(method, path, None, None, true)?.status)
    }

    fn request(
        &self,
        method: &str,
        path: &str,
        body: Option<&[u8]>,
        content_type: Option<&str>,
        read_body: bool,
    ) -> Result<HttpResponse> {
        let abs = self.abs_path(path);
        let body = body.unwrap_or(b"");
        let mut req = format!(
            "{method} {abs} HTTP/1.1\r\nHost: {}:{}\r\nConnection: close\r\nContent-Length: {}\r\n",
            self.host,
            self.port,
            body.len()
        );
        if method == "PROPFIND" {
            req.push_str("Depth: 1\r\n");
        }
        if let Some(ct) = content_type {
            req.push_str(&format!("Content-Type: {ct}\r\n"));
        }
        req.push_str("\r\n");
        let mut bytes = req.into_bytes();
        bytes.extend_from_slice(body);

        let mut stream = TcpStream::connect((self.host.as_str(), self.port)).map_err(|err| {
            Error::new(format!("webdav connect {}:{}: {err}", self.host, self.port))
        })?;
        stream.set_read_timeout(Some(Duration::from_secs(15)))?;
        stream.set_write_timeout(Some(Duration::from_secs(15)))?;
        stream.write_all(&bytes)?;
        let mut buf = Vec::new();
        stream.read_to_end(&mut buf)?;
        parse_response(&buf, read_body)
    }

    fn abs_path(&self, path: &str) -> String {
        let path = path.trim_start_matches('/');
        if self.prefix.is_empty() {
            format!("/{path}")
        } else {
            format!("{}/{path}", self.prefix)
        }
    }
}

fn parse_response(buf: &[u8], read_body: bool) -> Result<HttpResponse> {
    let sep = find_subsequence(buf, b"\r\n\r\n")
        .ok_or_else(|| Error::new("webdav response missing header terminator"))?;
    let head = std::str::from_utf8(&buf[..sep])
        .map_err(|_| Error::new("webdav response headers are not utf-8"))?;
    let mut lines = head.split("\r\n");
    let status_line = lines.next().unwrap_or("");
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .ok_or_else(|| Error::new(format!("bad status line '{status_line}'")))?
        .parse()
        .map_err(|_| Error::new(format!("bad status line '{status_line}'")))?;
    let mut content_length: Option<usize> = None;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                content_length = v.trim().parse().ok();
            }
        }
    }
    let mut body = if read_body {
        buf[sep + 4..].to_vec()
    } else {
        Vec::new()
    };
    if read_body {
        if let Some(n) = content_length {
            if body.len() < n {
                return Err(Error::new(format!(
                    "short webdav body: got {got} of {n} bytes, status {status}",
                    got = body.len()
                )));
            }
            body.truncate(n);
        }
    }
    Ok(HttpResponse { status, body })
}

fn find_subsequence(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

fn extract_hrefs(xml: &str) -> Vec<String> {
    let lower = xml.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut out = Vec::new();
    let mut search = 0;
    while search < bytes.len() {
        let Some(rel) = lower[search..].find("href>") else {
            break;
        };
        let at = search + rel;
        let content_at = at + "href>".len();
        // Opening tags look like `<href>` or `<D:href>`. Closing tags contain `/`.
        let opener = at > 0 && matches!(bytes[at - 1], b'<' | b':');
        let lookback = lower[..at].rfind('<').unwrap_or(0);
        let closing = lower[lookback..at].contains('/');
        if !opener || closing {
            search = content_at;
            continue;
        }
        let Some(end_rel) = lower[content_at..].find("</") else {
            break;
        };
        let raw = xml[content_at..content_at + end_rel].trim();
        if !raw.is_empty() {
            out.push(decode_basic(raw));
        }
        search = content_at + end_rel;
    }
    out
}

fn decode_basic(text: &str) -> String {
    text.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_local_host() {
        let err = WebDav::connect("http://example.com/dav").unwrap_err();
        assert!(err.to_string().contains("local"));
    }

    #[test]
    fn href_parser_reads_namespaced_tags() {
        let xml =
            r#"<D:href>/devices/phone/</D:href><D:href>/devices/phone/batches/a.log</D:href>"#;
        let hrefs = extract_hrefs(xml);
        assert_eq!(
            hrefs,
            vec![
                "/devices/phone/".to_string(),
                "/devices/phone/batches/a.log".to_string()
            ]
        );
    }
}
