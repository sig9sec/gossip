use crate::error::Error;
use crate::nostr_connect_server::Nip46Server;
use crate::storage::{RawDatabase, Storage};
use heed::DatabaseFlags;
use heed::RwTxn;
use speedy::Writable;
use std::sync::OnceLock;

// PublicKey -> Nip46Server
//   key: pubkey.as_bytes()
//   val: nip46server.write_to_vec() | Nip46Server::read_from_buffer(val)

static NIP46SERVER1_DB: OnceLock<RawDatabase> = OnceLock::new();

impl Storage {
    pub(super) fn db_nip46servers1(&self) -> Result<RawDatabase, Error> {
        self.table(
            &NIP46SERVER1_DB,
            Some("nip46server1"),
            DatabaseFlags::empty(),
        )
    }

    #[allow(dead_code)]
    pub(crate) fn write_nip46server1<'a>(
        &'a self,
        server: &Nip46Server,
        rw_txn: Option<&mut RwTxn<'a>>,
    ) -> Result<(), Error> {
        let key = server.peer_pubkey.as_bytes();
        let bytes = server.write_to_vec()?;

        let mut local_txn = None;
        let txn = maybe_local_txn!(self, rw_txn, local_txn);

        self.db_nip46servers1()?.put(txn, key, &bytes)?;

        maybe_local_txn_commit!(local_txn);

        Ok(())
    }
}
