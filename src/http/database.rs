use std::{path::PathBuf, sync::Arc, time::Duration};

use tokio::{sync::Mutex, task::spawn_blocking, time::timeout};

use crate::{ReadStore, StoreError};

use super::ApiError;

const CONNECTION_WAIT: Duration = Duration::from_secs(2);
const SQLITE_BUSY_WAIT: Duration = Duration::from_millis(500);

pub(super) struct Database {
    path: PathBuf,
    connection: Arc<Mutex<Option<ReadStore>>>,
}

impl Database {
    pub(super) fn new(path: PathBuf) -> Self {
        Self {
            path,
            connection: Arc::new(Mutex::new(None)),
        }
    }

    pub(super) async fn run<T, F>(&self, operation: F) -> Result<T, ApiError>
    where
        T: Send + 'static,
        F: FnOnce(&mut ReadStore) -> Result<T, StoreError> + Send + 'static,
    {
        let mut connection = timeout(CONNECTION_WAIT, Arc::clone(&self.connection).lock_owned())
            .await
            .map_err(|_| ApiError::unavailable())?;
        let path = self.path.clone();
        spawn_blocking(move || {
            if connection.is_none() {
                *connection = Some(
                    ReadStore::open_with_busy_timeout(path, SQLITE_BUSY_WAIT)
                        .map_err(|_| ApiError::unavailable())?,
                );
            }
            let result = operation(connection.as_mut().expect("connection initialized"))
                .map_err(ApiError::from);
            if matches!(&result, Err(error) if error.is_unavailable()) {
                *connection = None;
            }
            result
        })
        .await
        .map_err(|_| ApiError::internal())?
    }
}
