//! TLS 1.3 both ways, and no authority: each side shows its own certificate, proves that it has the key, and is known by the
//! certificate's print. Who may do what is decided by `serve` from that print.
use rustls::{
    ClientConfig, ClientConnection, DigitallySignedStruct, DistinguishedName, Error, ServerConfig, ServerConnection, SignatureScheme, StreamOwned,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::{CryptoProvider, ring, verify_tls13_signature},
    pki_types::{CertificateDer, PrivatePkcs8KeyDer, ServerName, UnixTime},
    server::danger::{ClientCertVerified, ClientCertVerifier},
};
use std::{io, net::{SocketAddr, TcpStream}, sync::Arc, time::Duration};

use crate::store::{Store, print_of};

/// `ring` is called deprecated for having no keys that a quantum computer cannot break. These connections stay in a home, and the
/// phone's side (Android's own TLS) has none either.
#[allow(deprecated)]
pub fn provider() -> CryptoProvider { ring::default_provider() }

pub type Server = StreamOwned<ServerConnection, TcpStream>;
pub type Client = StreamOwned<ClientConnection, TcpStream>;

/// Takes any certificate whose key the other side has; `only`: this one alone.
#[derive(Debug)]
struct Known { provider: Arc<CryptoProvider>, only: Option<String> }

impl Known {
    fn new(only: Option<String>) -> Arc<Self> { Arc::new(Self { provider: Arc::new(provider()), only }) }
    fn check(&self, cert: &CertificateDer<'_>) -> Result<(), Error> {
        match &self.only {
            Some(p) if *p != print_of(cert) => Err(Error::General("another certificate than the paired one".into())),
            _ => Ok(()),
        }
    }
}

impl ServerCertVerifier for Known {
    fn verify_server_cert(&self, cert: &CertificateDer<'_>, _: &[CertificateDer<'_>], _: &ServerName<'_>, _: &[u8], _: UnixTime) -> Result<ServerCertVerified, Error> {
        self.check(cert).map(|()| ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(&self, _: &[u8], _: &CertificateDer<'_>, _: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> { Err(Error::General("TLS 1.3 only".into())) }
    fn verify_tls13_signature(&self, m: &[u8], c: &CertificateDer<'_>, s: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> { verify_tls13_signature(m, c, s, &self.provider.signature_verification_algorithms) }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> { self.provider.signature_verification_algorithms.supported_schemes() }
}

impl ClientCertVerifier for Known {
    fn root_hint_subjects(&self) -> &[DistinguishedName] { &[] }
    fn verify_client_cert(&self, cert: &CertificateDer<'_>, _: &[CertificateDer<'_>], _: UnixTime) -> Result<ClientCertVerified, Error> {
        self.check(cert).map(|()| ClientCertVerified::assertion())
    }
    fn verify_tls12_signature(&self, _: &[u8], _: &CertificateDer<'_>, _: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> { Err(Error::General("TLS 1.3 only".into())) }
    fn verify_tls13_signature(&self, m: &[u8], c: &CertificateDer<'_>, s: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> { verify_tls13_signature(m, c, s, &self.provider.signature_verification_algorithms) }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> { self.provider.signature_verification_algorithms.supported_schemes() }
}

fn own(store: &Store) -> (Vec<CertificateDer<'static>>, rustls::pki_types::PrivateKeyDer<'static>) {
    (vec![CertificateDer::from(store.cert.clone())], PrivatePkcs8KeyDer::from(store.key.clone()).into())
}

pub fn server(store: &Store) -> Result<Arc<ServerConfig>, Error> {
    let (cert, key) = own(store);
    let c = ServerConfig::builder_with_provider(Arc::new(provider())).with_protocol_versions(&[&rustls::version::TLS13])?
        .with_client_cert_verifier(Known::new(None)).with_single_cert(cert, key)?;
    Ok(Arc::new(c))
}

/// Answers one that connected; gives the print of its certificate along.
pub fn accept(config: &Arc<ServerConfig>, mut tcp: TcpStream) -> io::Result<(Server, String)> {
    tcp.set_nodelay(true)?;
    tcp.set_read_timeout(Some(Duration::from_secs(10)))?;
    tcp.set_write_timeout(Some(Duration::from_secs(30)))?;
    let mut c = ServerConnection::new(config.clone()).map_err(io::Error::other)?;
    while c.is_handshaking() { c.complete_io(&mut tcp)?; }
    let print = c.peer_certificates().and_then(|c| c.first()).map(|c| print_of(c)).ok_or_else(|| io::Error::other("no certificate"))?;
    Ok((StreamOwned::new(c, tcp), print))
}

/// Connects to the device with this certificate, and to no other.
pub fn connect(store: &Store, to: SocketAddr, print: &str) -> io::Result<Client> {
    let (cert, key) = own(store);
    let config = ClientConfig::builder_with_provider(Arc::new(provider())).with_protocol_versions(&[&rustls::version::TLS13]).map_err(io::Error::other)?
        .dangerous().with_custom_certificate_verifier(Known::new(Some(print.into()))).with_client_auth_cert(cert, key).map_err(io::Error::other)?;
    let mut tcp = TcpStream::connect_timeout(&to, Duration::from_secs(4))?;
    tcp.set_nodelay(true)?;
    tcp.set_read_timeout(Some(Duration::from_secs(30)))?;
    tcp.set_write_timeout(Some(Duration::from_secs(30)))?;
    let mut c = ClientConnection::new(Arc::new(config), ServerName::try_from("serene").map_err(io::Error::other)?).map_err(io::Error::other)?;
    while c.is_handshaking() { c.complete_io(&mut tcp)?; }
    Ok(StreamOwned::new(c, tcp))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{io::{Read, Write}, net::TcpListener};

    #[test]
    fn both_know_each_other_and_nobody_else_gets_through() {
        let dir = |n: &str| std::env::temp_dir().join(format!("serene-link-tls-{n}-{}", std::process::id()));
        let (pc, phone) = (Store::open(&dir("pc")).unwrap(), Store::open(&dir("phone")).unwrap());
        let listen = TcpListener::bind("127.0.0.1:0").unwrap();
        let (at, config) = (listen.local_addr().unwrap(), server(&pc).unwrap());
        let served = std::thread::spawn(move || {
            let (mut s, print) = accept(&config, listen.accept().unwrap().0).unwrap();
            let mut b = [0; 2];
            s.read_exact(&mut b).unwrap();
            s.write_all(&b).unwrap();
            s.flush().unwrap();
            assert!(accept(&config, listen.accept().unwrap().0).is_err());
            print
        });
        let mut c = connect(&phone, at, &pc.print).unwrap();
        c.write_all(b"hi").unwrap();
        let mut b = [0; 2];
        c.read_exact(&mut b).unwrap();
        assert_eq!(&b, b"hi");
        assert!(connect(&phone, at, &phone.print).is_err(), "a computer that is not ours");
        assert_eq!(served.join().unwrap(), phone.print);
        for n in ["pc", "phone"] { std::fs::remove_dir_all(dir(n)).unwrap(); }
    }
}
