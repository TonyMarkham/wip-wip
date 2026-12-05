use russh::{
    client::Handler,
    keys::{PublicKeyOrCertificate, check_known_hosts_path},
};
use std::path::PathBuf;

/// Accepts the server only if its host key is recorded in `known_hosts`.
#[derive(Debug)]
pub(crate) struct KnownHostsCheck {
    host: &'static str,
    port: u16,
    known_hosts: PathBuf,
}

impl KnownHostsCheck {
    pub(crate) fn new(host: &'static str, port: u16, known_hosts: PathBuf) -> Self {
        Self {
            host,
            port,
            known_hosts,
        }
    }
}

impl Handler for KnownHostsCheck {
    type Error = russh::Error;

    async fn check_server_key(
        &mut self,
        server_key: &PublicKeyOrCertificate,
    ) -> Result<bool, Self::Error> {
        let PublicKeyOrCertificate::PublicKey {
            key: server_public_key,
            ..
        } = server_key
        else {
            tracing::warn!(
                "the server offered a host certificate; only known_hosts keys are accepted"
            );
            return Ok(false);
        };
        match check_known_hosts_path(self.host, self.port, server_public_key, &self.known_hosts) {
            Ok(known) => Ok(known),
            Err(error) => {
                // The caller reports the rejection; this says why, such as a
                // changed host key.
                tracing::warn!(%error, known_hosts = %self.known_hosts.display(), "host key check failed");
                Ok(false)
            }
        }
    }
}
