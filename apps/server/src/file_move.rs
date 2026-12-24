//! Moves the stored files to where new ones go (V0.12.148): to the bucket once the server has one, and back to the disk when it is
//! being left. It runs beside everything else from the start of the server, one file at a time, and ends when nothing is left.

use std::time::Duration;

use repomemo_storage::StorageEngine;

/// How long it waits after a failure; the object store may be down for a while.
const AGAIN_AFTER: Duration = Duration::from_secs(300);

pub(crate) fn start(storage: StorageEngine) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        while storage.files_in_bucket() {
            // Servers that share the database take turns.
            match storage.exclusive("file move").await {
                Ok(Some(_claim)) => match storage.move_files().await {
                    Ok(done) => {
                        if done.moved + done.damaged > 0 {
                            tracing::info!(
                                moved = done.moved,
                                damaged = done.damaged,
                                "Moved the stored files to where new ones go"
                            );
                        }
                        return;
                    }
                    Err(error) => {
                        tracing::warn!(error = %format!("{error:#}"), "Moving the stored files stopped; it goes on in a while")
                    }
                },
                Ok(None) => {}
                Err(error) => tracing::warn!(%error, "The move of the stored files could not start"),
            }
            tokio::time::sleep(AGAIN_AFTER).await;
        }
    })
}
