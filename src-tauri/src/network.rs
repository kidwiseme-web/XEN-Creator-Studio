use base64::{engine::general_purpose::STANDARD, Engine};
use std::{
    io::{self, Read},
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    thread,
    time::Duration,
};
use tokio::{
    io::{self as async_io, AsyncReadExt, AsyncWriteExt},
    net::{lookup_host, TcpListener, TcpStream},
    sync::{oneshot, Semaphore},
    time::timeout,
};
use url::{Host, Url};
use uuid::Uuid;

const PORT: u16 = 443;
const HEADER_LIMIT: usize = 8192;
const IMAGE_LIMIT: u64 = 2 * 1024 * 1024;
pub(crate) const BLOCKED: &str =
    "XEN allows public HTTPS media on port 443. A local, private, or unsupported destination was blocked.";

pub(crate) struct Gateway {
    address: SocketAddr,
    credential: String,
    blocked: Arc<AtomicBool>,
    stop: Option<oneshot::Sender<()>>,
}

impl Gateway {
    pub(crate) fn start() -> Result<Self, String> {
        let start = || -> io::Result<Self> {
            let listener = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
            listener.set_nonblocking(true)?;
            let address = listener.local_addr()?;
            let credential = Uuid::new_v4().simple().to_string();
            let expected = STANDARD.encode(format!("xen:{credential}"));
            let blocked = Arc::new(AtomicBool::new(false));
            let seen = Arc::clone(&blocked);
            let (stop, shutdown) = oneshot::channel();
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            thread::Builder::new()
                .name("xen-https-policy".into())
                .spawn(move || {
                    runtime.block_on(serve(listener, expected, seen, shutdown));
                    // DNS can be waiting inside an OS resolver. Dropping a job must not wait for it.
                    runtime.shutdown_background();
                })?;
            Ok(Self {
                address,
                credential,
                blocked,
                stop: Some(stop),
            })
        };
        start().map_err(|e| format!("Could not start the network guard. {e}"))
    }

    pub(crate) fn proxy_url(&self) -> String {
        format!("http://xen:{}@{}", self.credential, self.address)
    }

    pub(crate) fn blocked_request(&self) -> bool {
        self.blocked.load(Ordering::Acquire)
    }

    pub(crate) fn thumbnail(&self, url: Url) -> Option<String> {
        validate_public_https(&url).ok()?;
        let client = reqwest::blocking::Client::builder()
            .no_proxy()
            .proxy(reqwest::Proxy::https(self.proxy_url()).ok()?)
            .https_only(true)
            .redirect(thumbnail_redirects())
            .timeout(Duration::from_secs(6))
            .build()
            .ok()?;
        let response = client.get(url).send().ok()?.error_for_status().ok()?;
        if response
            .content_length()
            .is_some_and(|size| size > IMAGE_LIMIT)
        {
            return None;
        }
        let mut bytes = Vec::new();
        response
            .take(IMAGE_LIMIT + 1)
            .read_to_end(&mut bytes)
            .ok()?;
        if bytes.len() as u64 > IMAGE_LIMIT {
            return None;
        }
        let kind = if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            "png"
        } else if bytes.starts_with(b"\xff\xd8\xff") {
            "jpeg"
        } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
            "webp"
        } else {
            return None;
        };
        Some(format!(
            "data:image/{kind};base64,{}",
            STANDARD.encode(bytes)
        ))
    }
}

fn thumbnail_redirects() -> reqwest::redirect::Policy {
    let limit = reqwest::redirect::Policy::limited(5);
    reqwest::redirect::Policy::custom(move |attempt| {
        if let Err(error) = validate_public_https(attempt.url()) {
            return attempt.error(error);
        }
        limit.redirect(attempt)
    })
}

impl Drop for Gateway {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
    }
}

pub(crate) fn validate_public_https(url: &Url) -> Result<(), &'static str> {
    if url.scheme() != "https"
        || url.port_or_known_default() != Some(PORT)
        || !url.username().is_empty()
        || url.password().is_some()
        || !url.host().is_some_and(|host| allowed_host(&host))
    {
        return Err(BLOCKED);
    }
    Ok(())
}

fn allowed_host(host: &Host<impl AsRef<str>>) -> bool {
    match host {
        Host::Ipv4(ip) => public_address((*ip).into()),
        Host::Ipv6(ip) => public_address((*ip).into()),
        Host::Domain(name) => {
            let name = name.as_ref().trim_end_matches('.');
            name.contains('.')
                && name.len() <= 253
                && name.split('.').all(|label| {
                    !label.is_empty()
                        && label.len() <= 63
                        && label
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
                        && !label.starts_with('-')
                        && !label.ends_with('-')
                })
                && ![
                    ".localhost",
                    ".local",
                    ".internal",
                    ".lan",
                    ".home",
                    ".home.arpa",
                    ".onion",
                ]
                .iter()
                .any(|suffix| name.ends_with(suffix))
        }
    }
}

fn public_address(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(ip) => !matches!(
            ip.octets(),
            [0 | 10 | 127 | 224..=255, _, _, _]
                | [100, 64..=127, _, _]
                | [169, 254, _, _]
                | [172, 16..=31, _, _]
                | [192, 0, 0 | 2, _]
                | [192, 88, 99, _]
                | [192, 168, _, _]
                | [198, 18 | 19, _, _]
                | [198, 51, 100, _]
                | [203, 0, 113, _]
                | [168, 63, 129, 16]
        ),
        IpAddr::V6(ip) => {
            let [first, second, ..] = ip.segments();
            // Allow global unicast while excluding transition, protocol and documentation ranges.
            (0x2000..=0x3fff).contains(&first)
                && !(first == 0x2001 && (second <= 0x01ff || second == 0x0db8))
                && first != 0x2002
                && !(first == 0x3fff && second <= 0x0fff)
        }
    }
}

fn validated_answers(answers: impl Iterator<Item = SocketAddr>) -> Option<Vec<SocketAddr>> {
    let addresses: Vec<_> = answers.collect();
    (!addresses.is_empty()
        && addresses
            .iter()
            .all(|s| public_address(s.ip()) && s.port() == PORT))
    .then_some(addresses)
}

fn authority(request: &str, expected: &str) -> Result<Host<String>, u16> {
    let mut lines = request.split("\r\n");
    let mut first = lines.next().unwrap_or_default().split_ascii_whitespace();
    if first.next() != Some("CONNECT") {
        return Err(403);
    }
    let target = first.next().ok_or(400u16)?;
    if !matches!(first.next(), Some("HTTP/1.0" | "HTTP/1.1")) || first.next().is_some() {
        return Err(400);
    }
    let mut credentials = lines.filter_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.eq_ignore_ascii_case("Proxy-Authorization")
            .then_some(value.trim())
    });
    let supplied = credentials.next().and_then(|value| {
        let (method, value) = value.split_once(' ')?;
        method.eq_ignore_ascii_case("Basic").then_some(value)
    });
    if supplied != Some(expected) || credentials.next().is_some() {
        return Err(407);
    }
    let (target, port) = target.rsplit_once(':').ok_or(403u16)?;
    if port != "443" || target.contains(['@', '/', '\\', '?', '#', '%']) {
        return Err(403);
    }
    let host = Host::parse(target).map_err(|_| 403u16)?;
    allowed_host(&host).then_some(host).ok_or(403)
}

async fn read_header(client: &mut TcpStream) -> io::Result<String> {
    let mut header = Vec::new();
    let mut buf = [0u8; 1024];
    loop {
        let n = client.read(&mut buf).await?;
        if n == 0 || header.len() + n > HEADER_LIMIT {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid proxy request header",
            ));
        }
        header.extend_from_slice(&buf[..n]);
        if let Some(end) = header.windows(4).position(|bytes| bytes == b"\r\n\r\n") {
            if end + 4 != header.len() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Unexpected proxy request body",
                ));
            }
            return String::from_utf8(header)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e));
        }
    }
}

async fn reply(client: &mut TcpStream, status: u16) -> io::Result<()> {
    let bytes: &[u8] = match status {
        200 => b"HTTP/1.1 200 Connection Established\r\n\r\n",
        403 => b"HTTP/1.1 403 Destination blocked\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
        407 => b"HTTP/1.1 407 Proxy Authentication Required\r\nProxy-Authenticate: Basic realm=\"XEN\"\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
        502 => b"HTTP/1.1 502 Connection failed\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
        _ => b"HTTP/1.1 400 Bad Request\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
    };
    client.write_all(bytes).await
}

async fn resolve(host: Host<String>) -> io::Result<Vec<SocketAddr>> {
    match host {
        Host::Ipv4(ip) => Ok(vec![SocketAddr::new(ip.into(), PORT)]),
        Host::Ipv6(ip) => Ok(vec![SocketAddr::new(ip.into(), PORT)]),
        Host::Domain(host) => {
            let name = format!("{}.", host.trim_end_matches('.'));
            Ok(lookup_host((name, PORT)).await?.collect())
        }
    }
}

async fn tunnel(mut client: TcpStream, expected: &str, blocked: &AtomicBool) -> io::Result<()> {
    let request = match timeout(Duration::from_secs(5), read_header(&mut client)).await {
        Ok(Ok(request)) => request,
        _ => return reply(&mut client, 400).await,
    };
    let host = match authority(&request, expected) {
        Ok(host) => host,
        Err(status) => {
            if status == 403 {
                blocked.store(true, Ordering::Release);
            }
            return reply(&mut client, status).await;
        }
    };
    let resolved = match timeout(Duration::from_secs(7), resolve(host)).await {
        Ok(Ok(addresses)) if !addresses.is_empty() => addresses,
        _ => return reply(&mut client, 502).await,
    };
    let Some(addresses) = validated_answers(resolved.into_iter()) else {
        blocked.store(true, Ordering::Release);
        return reply(&mut client, 403).await;
    };
    let upstream = async {
        for address in addresses {
            if let Ok(Ok(socket)) =
                timeout(Duration::from_secs(3), TcpStream::connect(address)).await
            {
                return Some(socket);
            }
        }
        None
    };
    let Ok(Some(mut upstream)) = timeout(Duration::from_secs(12), upstream).await else {
        return reply(&mut client, 502).await;
    };
    reply(&mut client, 200).await?;
    async_io::copy_bidirectional(&mut client, &mut upstream).await?;
    Ok(())
}

async fn serve(
    listener: std::net::TcpListener,
    expected: String,
    blocked: Arc<AtomicBool>,
    mut shutdown: oneshot::Receiver<()>,
) {
    let Ok(listener) = TcpListener::from_std(listener) else {
        return;
    };
    let expected: Arc<str> = expected.into();
    let slots = Arc::new(Semaphore::new(32));
    loop {
        tokio::select! {
            biased;
            _ = &mut shutdown => break,
            accepted = listener.accept() => {
                let Ok((client, _)) = accepted else { break };
                let Ok(slot) = Arc::clone(&slots).try_acquire_owned() else { continue };
                let expected = Arc::clone(&expected);
                let blocked = Arc::clone(&blocked);
                tokio::spawn(async move {
                    let _slot = slot;
                    let _ = tunnel(client, &expected, &blocked).await;
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};

    #[test]
    fn address_policy_denies_internal_and_special_networks() {
        for value in [
            "0.0.0.0",
            "10.1.2.3",
            "100.100.100.200",
            "127.0.0.1",
            "169.254.169.254",
            "172.16.0.1",
            "192.168.1.1",
            "198.18.0.1",
            "224.0.0.1",
            "168.63.129.16",
            "::",
            "::1",
            "::ffff:127.0.0.1",
            "fc00::1",
            "fe80::1",
            "ff02::1",
            "2001:db8::1",
            "2002::1",
            "64:ff9b::1",
        ] {
            assert!(!public_address(value.parse().unwrap()), "{value}");
        }
        for value in ["1.1.1.1", "8.8.8.8", "2606:4700::1111", "2001:4860::8888"] {
            assert!(public_address(value.parse().unwrap()), "{value}");
        }
    }

    #[test]
    fn policy_rechecks_complete_dns_answers() {
        let public: SocketAddr = "1.1.1.1:443".parse().unwrap();
        let private: SocketAddr = "192.168.1.1:443".parse().unwrap();
        assert_eq!(validated_answers([public].into_iter()), Some(vec![public]));
        assert_eq!(validated_answers([public, private].into_iter()), None);
        assert_eq!(validated_answers([private].into_iter()), None);
        assert_eq!(validated_answers([].into_iter()), None);
    }

    #[test]
    fn initial_url_and_tunnel_use_same_authority_policy() {
        for value in [
            "http://example.org",
            "https://example.org:444",
            "https://127.1",
            "https://a.local",
            "https://metadata.google.internal",
            "https://[::ffff:192.168.1.1]",
            "https://user@example.org",
        ] {
            assert!(
                validate_public_https(&Url::parse(value).unwrap()).is_err(),
                "{value}"
            );
        }
        assert!(validate_public_https(&Url::parse("https://example.org/media").unwrap()).is_ok());
        assert_eq!(
            authority(
                "CONNECT example.org:443 HTTP/1.1\r\nProxy-Authorization: Basic token\r\n\r\n",
                "token"
            ),
            Ok(Host::Domain("example.org".into()))
        );
        assert_eq!(
            authority(
                "CONNECT example.org:444 HTTP/1.1\r\nProxy-Authorization: Basic token\r\n\r\n",
                "token"
            ),
            Err(403)
        );
    }

    #[test]
    fn live_thumbnail_redirect_policy_rejects_nonpublic_location() {
        use std::net::TcpListener;
        let fixture = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/fixture", fixture.local_addr().unwrap());
        let serve = std::thread::spawn(move || {
            let (mut socket, _) = fixture.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            let mut received = [0; 2048];
            assert!(socket.read(&mut received).unwrap() > 0);
            socket.write_all(b"HTTP/1.1 302 Found\r\nLocation: https://127.0.0.1/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
        });
        let client = reqwest::blocking::Client::builder()
            .no_proxy()
            .redirect(thumbnail_redirects())
            .timeout(Duration::from_secs(3))
            .build()
            .unwrap();
        let error = client.get(url).send().unwrap_err();
        assert!(error.is_redirect(), "{error}");
        serve.join().unwrap();
    }

    #[test]
    fn live_gateway_rejects_unauthenticated_and_non_public_tunnels() {
        let gateway = Gateway::start().unwrap();
        let send = |head: &str| {
            let mut client = std::net::TcpStream::connect(gateway.address).unwrap();
            client
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            client.write_all(head.as_bytes()).unwrap();
            let mut line = String::new();
            BufReader::new(client).read_line(&mut line).unwrap();
            line
        };
        assert!(send("CONNECT example.org:443 HTTP/1.1\r\n\r\n").contains("407"));
        let token = STANDARD.encode(format!("xen:{}", gateway.credential));
        for host in [
            "127.0.0.1",
            "192.168.1.1",
            "[fd00::1]",
            "169.254.169.254",
            "[fe80::1]",
            "168.63.129.16",
        ] {
            assert!(
                send(&format!(
                    "CONNECT {host}:443 HTTP/1.1\r\nProxy-Authorization: Basic {token}\r\n\r\n"
                ))
                .contains("403"),
                "{host}"
            );
        }
        assert!(send("GET http://example.org/ HTTP/1.1\r\n\r\n").contains("403"));
        assert!(gateway.blocked_request());
    }
}
