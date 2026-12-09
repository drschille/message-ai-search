//! Shared loopback HTTP service for the local v1 API.

pub mod annotations;
pub mod browser;
mod database;
mod error;
mod reads;

pub use error::ApiError;

use std::{
    io,
    net::{Ipv4Addr, SocketAddr, SocketAddrV4},
    path::PathBuf,
    sync::Arc,
};

use axum::Router;
use tokio::net::TcpListener;

use crate::{ReadStore, StoreError};

use database::Database;

pub const DEFAULT_PORT: u16 = 8987;

/// Shared state for read routes and separately mounted application routes.
#[derive(Clone)]
pub struct ServiceState {
    origin: Arc<str>,
    database: Arc<Database>,
}

impl ServiceState {
    pub fn origin(&self) -> &str {
        &self.origin
    }

    /// Run a synchronous store operation on the shared database connection.
    pub async fn with_store<T, F>(&self, operation: F) -> Result<T, ApiError>
    where
        T: Send + 'static,
        F: FnOnce(&mut ReadStore) -> Result<T, StoreError> + Send + 'static,
    {
        self.database.run(operation).await
    }
}

pub struct LocalService {
    listener: TcpListener,
    state: ServiceState,
}

impl LocalService {
    /// Start listening on IPv4 loopback. Port zero selects a free port.
    pub async fn bind(database: impl Into<PathBuf>, port: u16) -> io::Result<Self> {
        Self::bind_on(database, loopback(port).into()).await
    }

    /// Start listening on the supplied address.
    pub async fn bind_on(database: impl Into<PathBuf>, address: SocketAddr) -> io::Result<Self> {
        let listener = TcpListener::bind(address).await?;
        let origin = format!("http://{}", listener.local_addr()?);
        let database = Arc::new(Database::new(database.into()));
        let state = ServiceState {
            origin: origin.into(),
            database,
        };
        Ok(Self { listener, state })
    }

    pub fn origin(&self) -> &str {
        self.state.origin()
    }

    /// Serve the API and any additional routes using the same service state.
    pub async fn serve(self, additional_routes: Router<ServiceState>) -> io::Result<()> {
        let app = reads::routes()
            .merge(additional_routes)
            .fallback(|| async { ApiError::not_found("Route not found.") })
            .method_not_allowed_fallback(|| async { ApiError::method_not_allowed() })
            .with_state(self.state);
        axum::serve(self.listener, app).await
    }
}

fn loopback(port: u16) -> SocketAddrV4 {
    SocketAddrV4::new(Ipv4Addr::LOCALHOST, port)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_address_is_ipv4_loopback_on_the_contract_port() {
        assert_eq!(loopback(DEFAULT_PORT).to_string(), "127.0.0.1:8987");
    }
}
