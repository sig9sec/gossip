use crate::error::Error;
use crate::storage::types::PersonRelay1;
use crate::storage::{RawDatabase, Storage, MAX_LMDB_KEY};
use heed::DatabaseFlags;
use heed::RwTxn;
use speedy::Writable;
use std::sync::OnceLock;

// PublicKey:Url -> PersonRelay
//   key: key!(pubkey.as_bytes + url.as_str().as_bytes)
//   val: person_relay.write_to_vec) | PersonRelay::read_from_buffer(bytes)

static PERSON_RELAYS1_DB: OnceLock<RawDatabase> = OnceLock::new();

impl Storage {
    pub(super) fn db_person_relays1(&self) -> Result<RawDatabase, Error> {
        self.table(
            &PERSON_RELAYS1_DB,
            Some("person_relays"),
            DatabaseFlags::empty(),
        )
    }

    #[allow(dead_code)]
    pub(crate) fn write_person_relay1<'a>(
        &'a self,
        person_relay: &PersonRelay1,
        rw_txn: Option<&mut RwTxn<'a>>,
    ) -> Result<(), Error> {
        let mut key = person_relay.pubkey.to_bytes();
        key.extend(person_relay.url.as_str().as_bytes());
        key.truncate(MAX_LMDB_KEY);
        let bytes = person_relay.write_to_vec()?;

        let mut local_txn = None;
        let txn = maybe_local_txn!(self, rw_txn, local_txn);

        self.db_person_relays1()?.put(txn, &key, &bytes)?;

        maybe_local_txn_commit!(local_txn);

        Ok(())
    }
}
