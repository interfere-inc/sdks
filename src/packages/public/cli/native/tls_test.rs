use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::thread;

use rustls::crypto::{aws_lc_rs, CryptoProvider};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName};
use rustls::{
    version, ClientConfig, ClientConnection, NamedGroup, RootCertStore, ServerConfig,
    ServerConnection,
};

const HOST: &str = "pq.test";
const LOCK: &str = include_str!("../Cargo.lock");

struct PqOnlyServer {
    address: SocketAddr,
    certificate: CertificateDer<'static>,
}

fn pq_only_server() -> PqOnlyServer {
    let certified = rcgen::generate_simple_self_signed(vec![HOST.to_string()]).unwrap();
    let certificate = certified.cert.der().clone();
    let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(certified.key_pair.serialize_der()));
    let provider = CryptoProvider {
        kx_groups: vec![aws_lc_rs::kx_group::X25519MLKEM768],
        ..aws_lc_rs::default_provider()
    };
    let config = Arc::new(
        ServerConfig::builder_with_provider(Arc::new(provider))
            .with_protocol_versions(&[&version::TLS13])
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![certificate.clone()], key)
            .unwrap(),
    );
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let config = config.clone();
            thread::spawn(move || respond(config, stream));
        }
    });
    PqOnlyServer {
        address,
        certificate,
    }
}

fn respond(config: Arc<ServerConfig>, mut stream: TcpStream) {
    let Ok(mut connection) = ServerConnection::new(config) else {
        return;
    };
    let mut tls = rustls::Stream::new(&mut connection, &mut stream);
    let mut request = Vec::new();
    let mut chunk = [0u8; 1024];
    while !request.windows(4).any(|window| window == b"\r\n\r\n") {
        match tls.read(&mut chunk) {
            Ok(0) | Err(_) => return,
            Ok(read) => request.extend_from_slice(&chunk[..read]),
        }
    }
    let _ = tls.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nconnection: close\r\n\r\nok");
    tls.conn.send_close_notify();
    let _ = tls.flush();
}

fn handshake(
    server: &PqOnlyServer,
    provider: Arc<CryptoProvider>,
) -> Result<ClientConnection, std::io::Error> {
    let mut roots = RootCertStore::empty();
    roots.add(server.certificate.clone()).unwrap();
    let config = ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&version::TLS13])
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let mut stream = TcpStream::connect(server.address)?;
    let mut connection =
        ClientConnection::new(Arc::new(config), ServerName::try_from(HOST).unwrap()).unwrap();
    while connection.is_handshaking() {
        connection.complete_io(&mut stream)?;
    }
    Ok(connection)
}

#[test]
fn install_makes_aws_lc_rs_with_ml_kem_the_process_default() {
    super::install().unwrap();
    let provider = CryptoProvider::get_default().unwrap();
    assert_eq!(provider.kx_groups[0].name(), NamedGroup::X25519MLKEM768);
}

#[test]
fn process_default_handshakes_with_a_pq_only_server_over_ml_kem() {
    super::install().unwrap();
    let server = pq_only_server();
    let connection = handshake(&server, CryptoProvider::get_default().unwrap().clone()).unwrap();
    assert_eq!(
        connection.negotiated_key_exchange_group().unwrap().name(),
        NamedGroup::X25519MLKEM768
    );
}

#[test]
fn classical_only_client_is_refused_by_the_pq_only_server() {
    let server = pq_only_server();
    let classical = CryptoProvider {
        kx_groups: vec![aws_lc_rs::kx_group::X25519],
        ..aws_lc_rs::default_provider()
    };
    assert!(handshake(&server, Arc::new(classical)).is_err());
}

#[tokio::test]
async fn reqwest_reaches_a_pq_only_server() {
    super::install().unwrap();
    let server = pq_only_server();
    let client = reqwest::Client::builder()
        .add_root_certificate(reqwest::Certificate::from_der(&server.certificate).unwrap())
        .resolve(HOST, server.address)
        .build()
        .unwrap();
    let response = client
        .get(format!("https://{HOST}:{}/", server.address.port()))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(response.text().await.unwrap(), "ok");
}

#[test]
fn every_platform_links_rustls_with_aws_lc_rs_and_no_native_tls() {
    for package in ["native-tls", "hyper-tls", "tokio-native-tls"] {
        assert!(
            !LOCK.contains(&format!("name = \"{package}\"")),
            "{package} is in Cargo.lock"
        );
    }
    assert!(LOCK.contains("name = \"aws-lc-rs\""));
}
