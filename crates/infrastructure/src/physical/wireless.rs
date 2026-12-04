//! Explicit Android Wireless debugging operations through the shared local ADB
//! server. Never spawn a CLI with a pairing code in argv, enable legacy TCP mode,
//! restart ADB, or disconnect another client's transport.
use super::wire;
use std::{
    fmt,
    net::{IpAddr, SocketAddr},
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpStream,
    sync::watch,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Endpoint(SocketAddr);
impl Endpoint {
    /// Numeric LAN address plus explicit port from Android's Wireless debugging
    /// UI. Do not resolve arbitrary hostnames or silently default to port 5555.
    pub fn parse(value: &str) -> Result<Self, Error> {
        let address: SocketAddr = value.trim().parse().map_err(|_| Error::Address)?;
        let local = match address.ip() {
            IpAddr::V4(ip) => ip.is_private() || ip.is_link_local(),
            IpAddr::V6(ip) => ip.is_unique_local() || ip.is_unicast_link_local(),
        };
        if !local || address.port() == 0 {
            return Err(Error::Address);
        }
        Ok(Self(address))
    }
}
impl fmt::Display for Endpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// Deliberately redacted even if a parent event is accidentally debug-formatted.
/// Not serializable and never persisted. Desktop must clear the input on dispatch.
pub struct PairingCode(String);
impl PairingCode {
    pub fn parse(value: String) -> Result<Self, Error> {
        if value.len() != 6 || !value.bytes().all(|c| c.is_ascii_digit()) {
            return Err(Error::Code);
        }
        Ok(Self(value))
    }
}
impl fmt::Debug for PairingCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PairingCode([redacted])")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Address,
    Code,
    Server,
    Rejected,
    Protocol,
    /// Timeout/cancellation cannot undo work already accepted by shared ADB.
    /// Never report a rollback or automatically retry after this result.
    OutcomeUnknown,
    Canceled,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceKind {
    Pairing,
    Connect,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Service {
    pub name: String,
    pub kind: ServiceKind,
    pub endpoint: Endpoint,
}

pub fn parse_services(raw: &str) -> Result<Vec<Service>, Error> {
    if raw.len() > 32 * 1024 {
        return Err(Error::Protocol);
    }
    let mut services = Vec::new();
    for line in raw.lines().filter(|line| !line.trim().is_empty()) {
        let fields: Vec<_> = line.split_whitespace().collect();
        if fields.len() != 3 || fields[0].len() > 256 {
            return Err(Error::Protocol);
        }
        let kind = match fields[1].trim_end_matches('.') {
            "_adb-tls-pairing._tcp" => ServiceKind::Pairing,
            "_adb-tls-connect._tcp" => ServiceKind::Connect,
            _ => continue, // Never offer legacy _adb._tcp services as TLS pairing.
        };
        let endpoint = Endpoint::parse(fields[2])?;
        let service = Service {
            name: fields[0].into(),
            kind,
            endpoint,
        };
        if !services.contains(&service) {
            services.push(service);
        }
        if services.len() > 128 {
            return Err(Error::Protocol);
        }
    }
    Ok(services)
}

async fn response(stream: &mut TcpStream) -> Result<String, Error> {
    let mut length = [0; 4];
    stream
        .read_exact(&mut length)
        .await
        .map_err(|_| Error::Protocol)?;
    let length = std::str::from_utf8(&length)
        .ok()
        .and_then(|s| usize::from_str_radix(s, 16).ok())
        .ok_or(Error::Protocol)?;
    if length > 32 * 1024 {
        return Err(Error::Protocol);
    }
    let mut bytes = vec![0; length];
    stream
        .read_exact(&mut bytes)
        .await
        .map_err(|_| Error::Protocol)?;
    String::from_utf8(bytes).map_err(|_| Error::Protocol)
}

/// Fixed service prefixes, validated endpoints/codes. Raw server diagnostics are
/// discarded: an error response may echo the secret-bearing request.
async fn exchange(mut stream: TcpStream, request: &str) -> Result<String, Error> {
    stream
        .write_all(format!("{:04x}", request.len()).as_bytes())
        .await
        .map_err(|_| Error::Server)?;
    stream
        .write_all(request.as_bytes())
        .await
        .map_err(|_| Error::Server)?;
    let mut status = [0; 4];
    stream
        .read_exact(&mut status)
        .await
        .map_err(|_| Error::Protocol)?;
    if &status == b"FAIL" {
        return Err(Error::Rejected);
    }
    if &status != b"OKAY" {
        return Err(Error::Protocol);
    }
    response(&mut stream).await
}

async fn query(
    request: String,
    cancel: watch::Receiver<bool>,
    mutation: bool,
) -> Result<String, Error> {
    let work = async {
        wire::check_version().await.map_err(|_| Error::Server)?;
        let stream = wire::connect().await.map_err(|_| Error::Server)?;
        exchange(stream, &request).await.map_err(|error| {
            if mutation && error != Error::Rejected {
                Error::OutcomeUnknown
            } else {
                error
            }
        })
    };
    bounded_query(
        work,
        cancel,
        mutation,
        Duration::from_secs(if mutation { 40 } else { 5 }),
    )
    .await
}

async fn bounded_query(
    work: impl std::future::Future<Output = Result<String, Error>>,
    mut cancel: watch::Receiver<bool>,
    mutation: bool,
    timeout: Duration,
) -> Result<String, Error> {
    if *cancel.borrow() {
        return Err(Error::Canceled);
    }
    tokio::select! {
        biased;
        _ = cancel.changed() => Err(if mutation { Error::OutcomeUnknown } else { Error::Canceled }),
        result = tokio::time::timeout(timeout, work) => {
            result.unwrap_or(Err(if mutation { Error::OutcomeUnknown } else { Error::Server }))
        }
    }
}

pub async fn discover(cancel: watch::Receiver<bool>) -> Result<Vec<Service>, Error> {
    parse_services(&query("host:mdns:services".into(), cancel, false).await?)
}
pub async fn pair(
    endpoint: Endpoint,
    code: PairingCode,
    cancel: watch::Receiver<bool>,
) -> Result<(), Error> {
    let request = format!("host:pair:{}:{endpoint}", code.0);
    let reply = query(request, cancel, true).await?;
    if reply.starts_with(&format!("Successfully paired to {endpoint} [guid=")) {
        Ok(())
    } else if reply.starts_with("Failed") || reply.starts_with("failed") {
        Err(Error::Rejected)
    } else {
        Err(Error::OutcomeUnknown)
    }
}
pub async fn connect(endpoint: Endpoint, cancel: watch::Receiver<bool>) -> Result<(), Error> {
    let reply = query(format!("host:connect:{endpoint}"), cancel, true).await?;
    let reply = reply.trim();
    if reply == format!("connected to {endpoint}")
        || reply == format!("already connected to {endpoint}")
    {
        Ok(())
    } else if reply.starts_with("failed")
        || reply.starts_with("cannot")
        || reply.starts_with("unable")
    {
        Err(Error::Rejected)
    } else {
        Err(Error::OutcomeUnknown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn endpoint_requires_explicit_lan_address_and_port() {
        for valid in ["192.168.1.3:40000", "10.0.0.3:41000", "[fd00::3]:42000"] {
            assert!(Endpoint::parse(valid).is_ok());
        }
        for invalid in [
            "192.168.1.3",
            "192.168.1.3:0",
            "8.8.8.8:40000",
            "localhost:5000",
            "127.0.0.1:5555",
            "[::1]:5555",
            "192.168.1.3:40000\nhost:kill",
            "224.0.0.1:40000",
        ] {
            assert_eq!(Endpoint::parse(invalid), Err(Error::Address), "{invalid}");
        }
    }
    #[test]
    fn pairing_secret_is_validated_and_debug_redacted() {
        let code = PairingCode::parse("123456".into()).unwrap();
        assert!(!format!("{code:?}").contains("123456"));
        for invalid in ["", "12345", "1234567", "12:456", "１２３４５６"] {
            assert!(PairingCode::parse(invalid.into()).is_err());
        }
    }
    #[test]
    fn mdns_separates_ports_and_ignores_legacy_services() {
        let services = parse_services("phone _adb-tls-pairing._tcp. 192.168.1.2:40001\nphone _adb-tls-connect._tcp. 192.168.1.2:40002\nold _adb._tcp. 192.168.1.2:5555\n").unwrap();
        assert_eq!(services.len(), 2);
        assert_eq!(services[0].kind, ServiceKind::Pairing);
        assert_eq!(services[1].endpoint.to_string(), "192.168.1.2:40002");
        assert!(parse_services("phone _adb-tls-connect._tcp.").is_err());
        assert!(parse_services("phone _adb-tls-connect._tcp. 8.8.8.8:4000").is_err());
    }
    #[tokio::test]
    async fn pre_canceled_pair_never_contacts_adb() {
        let (_sender, cancel) = watch::channel(true);
        assert_eq!(
            pair(
                Endpoint::parse("192.168.1.2:40000").unwrap(),
                PairingCode::parse("123456".into()).unwrap(),
                cancel
            )
            .await,
            Err(Error::Canceled)
        );
    }
    #[tokio::test]
    async fn cancellation_after_dispatch_never_claims_mutation_rollback() {
        for mutation in [false, true] {
            let (sender, cancel) = watch::channel(false);
            let work = async move {
                sender.send(true).unwrap();
                std::future::pending::<Result<String, Error>>().await
            };
            let result = bounded_query(work, cancel, mutation, Duration::from_secs(1)).await;
            assert_eq!(
                result,
                Err(if mutation {
                    Error::OutcomeUnknown
                } else {
                    Error::Canceled
                })
            );
        }
    }
    #[tokio::test]
    async fn deadline_distinguishes_unknown_mutation_from_failed_discovery() {
        for mutation in [false, true] {
            let (_sender, cancel) = watch::channel(false);
            let result =
                bounded_query(std::future::pending(), cancel, mutation, Duration::ZERO).await;
            assert_eq!(
                result,
                Err(if mutation {
                    Error::OutcomeUnknown
                } else {
                    Error::Server
                })
            );
        }
    }
    #[tokio::test]
    async fn response_handles_fragmentation_and_rejects_unbounded_or_invalid_frames() {
        for (frame, expected) in [
            (&b"0005hello"[..], Ok("hello".to_owned())),
            (&b"8001"[..], Err(Error::Protocol)),
            (&b"zzzz"[..], Err(Error::Protocol)),
            (&b"0005hi"[..], Err(Error::Protocol)),
            (&b"0001\xff"[..], Err(Error::Protocol)),
        ] {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = listener.local_addr().unwrap();
            let server = tokio::spawn(async move {
                let (mut socket, _) = listener.accept().await.unwrap();
                for byte in frame {
                    socket.write_all(&[*byte]).await.unwrap();
                    tokio::task::yield_now().await;
                }
            });
            let mut client = TcpStream::connect(address).await.unwrap();
            assert_eq!(response(&mut client).await, expected);
            server.await.unwrap();
        }
    }
    #[tokio::test]
    async fn rejects_raw_server_error_without_exposing_its_contents() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = [0; 4];
            socket.read_exact(&mut request).await.unwrap();
            let length = usize::from_str_radix(std::str::from_utf8(&request).unwrap(), 16).unwrap();
            let mut bytes = vec![0; length];
            socket.read_exact(&mut bytes).await.unwrap();
            socket.write_all(b"FAIL0006123456").await.unwrap();
        });
        let result = exchange(
            TcpStream::connect(address).await.unwrap(),
            "host:pair:123456:192.168.1.2:40000",
        )
        .await;
        assert_eq!(result, Err(Error::Rejected));
        assert!(!format!("{result:?}").contains("123456"));
        server.await.unwrap();
    }
}
