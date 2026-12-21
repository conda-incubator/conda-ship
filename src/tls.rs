#[cfg(feature = "rustls-tls")]
pub(crate) fn install_default_provider() {
    // Rustls 0.23.48 deprecates the ring provider because ring has no
    // post-quantum key exchange. Builds keep ring on purpose so release
    // binaries do not depend on platform OpenSSL or AWS-LC.
    #[allow(deprecated)]
    let provider = rustls::crypto::ring::default_provider();
    let _ = provider.install_default();
}

#[cfg(not(feature = "rustls-tls"))]
pub(crate) fn install_default_provider() {}
