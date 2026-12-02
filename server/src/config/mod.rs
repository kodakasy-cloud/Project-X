use std::{env, io, net::SocketAddr};

pub fn address() -> Result<SocketAddr, Box<dyn std::error::Error>> {
    let address: SocketAddr = env::var("PROJECT_X_BIND")
        .unwrap_or_else(|_| "127.0.0.1:3100".into())
        .parse()?;
    if !address.ip().is_loopback() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Somente acesso local nesta versão",
        )
        .into());
    }
    Ok(address)
}
