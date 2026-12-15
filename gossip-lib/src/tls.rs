//! TLS policy for outgoing connections: which crypto provider to use, which
//! certificate authorities to trust, and how HTTP clients are built.

#[cfg(all(
    any(feature = "rustls-tls", feature = "rustls-tls-native"),
    not(feature = "ring"),
    not(feature = "aws-lc-rs")
))]
compile_error!("rustls needs a crypto provider: enable the `ring` or the `aws-lc-rs` feature");

/// The crypto provider for TLS, selected by the `ring` and `aws-lc-rs` features.
#[cfg(all(
    any(feature = "rustls-tls", feature = "rustls-tls-native"),
    any(feature = "ring", feature = "aws-lc-rs")
))]
pub fn crypto_provider() -> std::sync::Arc<tokio_rustls::rustls::crypto::CryptoProvider> {
    #[cfg(feature = "ring")]
    {
        // ring has no post-quantum algorithms and rustls deprecates it. It stays
        // available because it builds on systems where aws-lc-rs does not.
        #[allow(deprecated)]
        let provider = tokio_rustls::rustls::crypto::ring::default_provider();
        std::sync::Arc::new(provider)
    }

    #[cfg(all(feature = "aws-lc-rs", not(feature = "ring")))]
    {
        std::sync::Arc::new(tokio_rustls::rustls::crypto::aws_lc_rs::default_provider())
    }
}

/// Make the crypto provider of this build the process-wide default for rustls.
///
/// This is safe to call more than once. The first call wins, later calls do
/// nothing. Libraries that build their own TLS connections, `reqwest` among
/// them, pick the default up from here.
pub fn install_crypto_provider() {
    #[cfg(all(
        any(feature = "rustls-tls", feature = "rustls-tls-native"),
        any(feature = "ring", feature = "aws-lc-rs")
    ))]
    {
        // The first installation wins. A later one reports an error that is of
        // no interest here.
        let _ = std::sync::Arc::unwrap_or_clone(crypto_provider()).install_default();
    }
}

/// The certificate authorities to trust for TLS.
///
/// A `rustls-tls` build trusts the Mozilla roots that are compiled into the
/// program. A `rustls-tls-native` build trusts the certificate store of the
/// operating system. With both features, both are trusted.
#[cfg(any(feature = "rustls-tls", feature = "rustls-tls-native"))]
pub fn root_cert_store() -> std::io::Result<tokio_rustls::rustls::RootCertStore> {
    let mut store = tokio_rustls::rustls::RootCertStore::empty();

    #[cfg(feature = "rustls-tls")]
    for cert in webpki_root_certs::TLS_SERVER_ROOT_CERTS {
        store.add(cert.clone()).map_err(std::io::Error::other)?;
    }

    #[cfg(feature = "rustls-tls-native")]
    for cert in rustls_native_certs::load_native_certs().certs {
        store.add(cert).map_err(std::io::Error::other)?;
    }

    Ok(store)
}

/// An HTTP client builder that follows the TLS policy of this build.
///
/// `reqwest` verifies servers against the certificate store of the operating
/// system and uses whichever crypto provider it finds. This builder installs
/// the provider selected by the features and, for a `rustls-tls` build, replaces
/// the certificate store with the compiled-in Mozilla roots.
pub fn client_builder() -> reqwest::ClientBuilder {
    install_crypto_provider();

    let builder = reqwest::Client::builder();

    #[cfg(feature = "rustls-tls")]
    let builder = builder.tls_certs_only(
        webpki_root_certs::TLS_SERVER_ROOT_CERTS
            .iter()
            .filter_map(|cert| reqwest::Certificate::from_der(cert).ok()),
    );

    builder
}
