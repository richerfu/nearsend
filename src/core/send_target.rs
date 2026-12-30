//! The receiver's transport is independent of our local server settings.

#[derive(Clone, Debug)]
pub struct DeviceEndpoint {
    pub ip: String,
    pub port: u16,
    /// Only a manually entered address has no advertised protocol.
    pub https: Option<bool>,
}

impl DeviceEndpoint {
    pub fn discovered(ip: String, port: u16, https: bool) -> Self {
        Self {
            ip,
            port,
            https: Some(https),
        }
    }

    pub fn manual(ip: String, port: u16) -> Self {
        Self {
            ip,
            port,
            https: None,
        }
    }

    pub fn schemes(&self) -> &'static [&'static str] {
        match self.https {
            Some(true) => &["https"],
            Some(false) => &["http", "https"],
            None => &["https", "http"],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovered_https_never_sends_a_plaintext_request() {
        let peer = DeviceEndpoint::discovered("10.0.0.2".into(), 53318, true);
        assert_eq!(peer.schemes(), ["https"]);
        let retry = peer.clone();
        assert_eq!(retry.schemes(), ["https"]);
        assert_eq!(retry.ip, "10.0.0.2");
        assert_eq!(retry.port, 53318);
    }

    #[test]
    fn manual_addresses_try_tls_first_and_keep_http_compatibility() {
        let peer = DeviceEndpoint::manual("10.0.0.2".into(), 53317);
        assert_eq!(peer.schemes(), ["https", "http"]);
        let http = DeviceEndpoint::discovered(peer.ip, peer.port, false);
        assert_eq!(http.schemes()[0], "http");
    }
}
