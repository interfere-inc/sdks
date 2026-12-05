use rustls::crypto::{aws_lc_rs, CryptoProvider};
use rustls::NamedGroup;

pub fn install() -> Result<(), String> {
    let _ = aws_lc_rs::default_provider().install_default();
    let preferred = CryptoProvider::get_default()
        .and_then(|provider| provider.kx_groups.first().map(|group| group.name()));
    if preferred == Some(NamedGroup::X25519MLKEM768) {
        Ok(())
    } else {
        Err("TLS provider does not prefer the X25519MLKEM768 key exchange".into())
    }
}

#[cfg(test)]
#[path = "tls_test.rs"]
mod tests;
