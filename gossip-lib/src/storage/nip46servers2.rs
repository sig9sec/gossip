use crate::error::Error;
use crate::nostr_connect_server::Nip46Server;
use crate::storage::{RawDatabase, Storage};
use heed::DatabaseFlags;
use heed::RwTxn;
use nostr_types::PublicKey;
use speedy::{Readable, Writable};
use std::sync::OnceLock;

// PublicKey -> Nip46Server
//   key: pubkey.as_bytes()
//   val: nip46server.write_to_vec() | Nip46Server::read_from_buffer(val)

static NIP46SERVER2_DB: OnceLock<RawDatabase> = OnceLock::new();

impl Storage {
    pub(super) fn db_nip46servers2(&self) -> Result<RawDatabase, Error> {
        self.table(
            &NIP46SERVER2_DB,
            Some("nip46server2"),
            DatabaseFlags::empty(),
        )
    }

    #[allow(dead_code)]
    pub(crate) fn write_nip46server2<'a>(
        &'a self,
        server: &Nip46Server,
        rw_txn: Option<&mut RwTxn<'a>>,
    ) -> Result<(), Error> {
        let key = server.peer_pubkey.as_bytes();
        let bytes = server.write_to_vec()?;

        let mut local_txn = None;
        let txn = maybe_local_txn!(self, rw_txn, local_txn);

        self.db_nip46servers2()?.put(txn, key, &bytes)?;

        maybe_local_txn_commit!(local_txn);

        Ok(())
    }

    pub(crate) fn read_nip46server2(
        &self,
        pubkey: PublicKey,
    ) -> Result<Option<Nip46Server>, Error> {
        let key = pubkey.as_bytes();
        let txn = self.env.read_txn()?;
        Ok(match self.db_nip46servers2()?.get(&txn, key)? {
            Some(bytes) => Some(Nip46Server::read_from_buffer(bytes)?),
            None => None,
        })
    }

    pub(crate) fn read_all_nip46servers2(&self) -> Result<Vec<Nip46Server>, Error> {
        let txn = self.env.read_txn()?;
        let mut output: Vec<Nip46Server> = Vec::new();
        for result in self.db_nip46servers2()?.iter(&txn)? {
            let (_key, val) = result?;
            let server = Nip46Server::read_from_buffer(val)?;
            output.push(server);
        }
        Ok(output)
    }

    pub(crate) fn delete_nip46server2<'a>(
        &'a self,
        pubkey: PublicKey,
        rw_txn: Option<&mut RwTxn<'a>>,
    ) -> Result<(), Error> {
        let key = pubkey.as_bytes();

        let mut local_txn = None;
        let txn = maybe_local_txn!(self, rw_txn, local_txn);

        self.db_nip46servers2()?.delete(txn, key)?;

        maybe_local_txn_commit!(local_txn);

        Ok(())
    }
}
