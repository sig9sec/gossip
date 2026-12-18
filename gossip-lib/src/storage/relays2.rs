use crate::error::{Error, ErrorKind};
use crate::storage::types::Relay2;
use crate::storage::{RawDatabase, Storage};
use heed::DatabaseFlags;
use heed::RwTxn;
use indexmap::IndexSet;
use std::sync::OnceLock;

// Url -> Relay
//   key: key!(url.0.as_bytes())
//   val: serde_json::to_vec(relay) | serde_json::from_slice(bytes)

static RELAYS2_DB: OnceLock<RawDatabase> = OnceLock::new();

impl Storage {
    pub(super) fn db_relays2(&self) -> Result<RawDatabase, Error> {
        self.table(&RELAYS2_DB, Some("relays2"), DatabaseFlags::empty())
    }

    #[allow(dead_code)]
    pub(crate) fn write_relay2<'a>(
        &'a self,
        relay: &Relay2,
        rw_txn: Option<&mut RwTxn<'a>>,
    ) -> Result<(), Error> {
        // Note that we use serde instead of speedy because the complexity of the
        // serde_json::Value type makes it difficult. Any other serde serialization
        // should work though: Consider bincode.
        let key = key!(relay.url.as_str().as_bytes());
        if key.is_empty() {
            return Err(ErrorKind::Empty("relay url".to_owned()).into());
        }
        let bytes = serde_json::to_vec(relay)?;

        let mut local_txn = None;
        let txn = maybe_local_txn!(self, rw_txn, local_txn);

        self.db_relays2()?.put(txn, key, &bytes)?;

        maybe_local_txn_commit!(local_txn);

        Ok(())
    }

    pub(crate) fn filter_relays2<F>(&self, f: F) -> Result<IndexSet<Relay2>, Error>
    where
        F: Fn(&Relay2) -> bool,
    {
        let txn = self.env.read_txn()?;
        let mut output = IndexSet::new();
        let iter = self.db_relays2()?.iter(&txn)?;
        for result in iter {
            let (_key, val) = result?;
            let relay: Relay2 = serde_json::from_slice(val)?;
            if f(&relay) {
                output.insert(relay); // @TODO assert duplicates?
            }
        }
        Ok(output)
    }
}
