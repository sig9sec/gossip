use crate::error::{Error, ErrorKind};
use crate::storage::types::Relay3;
use crate::storage::{RawDatabase, Storage};
use heed::DatabaseFlags;
use heed::RwTxn;
use indexmap::IndexSet;
use nostr_types::RelayUrl;
use std::sync::OnceLock;

// Url -> Relay
//   key: key!(url.0.as_bytes())
//   val: serde_json::to_vec(relay) | serde_json::from_slice(bytes)

static RELAYS3_DB: OnceLock<RawDatabase> = OnceLock::new();

impl Storage {
    pub(super) fn db_relays3(&self) -> Result<RawDatabase, Error> {
        self.table(&RELAYS3_DB, Some("relays3"), DatabaseFlags::empty())
    }

    pub(crate) fn get_relays3_size(&self) -> Result<usize, Error> {
        let txn = self.env.read_txn()?;
        let stat = self.db_relays3()?.stat(&txn)?;
        Ok(stat.page_size as usize
            * (stat.branch_pages + stat.leaf_pages + stat.overflow_pages + 2))
    }

    #[allow(dead_code)]
    pub(crate) fn write_relay3<'a>(
        &'a self,
        relay: &Relay3,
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

        self.db_relays3()?.put(txn, key, &bytes)?;

        maybe_local_txn_commit!(local_txn);

        Ok(())
    }

    pub(crate) fn delete_relay3<'a>(
        &'a self,
        url: &RelayUrl,
        rw_txn: Option<&mut RwTxn<'a>>,
    ) -> Result<(), Error> {
        // Note that we use serde instead of speedy because the complexity of the
        // serde_json::Value type makes it difficult. Any other serde serialization
        // should work though: Consider bincode.
        let key = key!(url.as_str().as_bytes());
        if key.is_empty() {
            return Err(ErrorKind::Empty("relay url".to_owned()).into());
        }

        let mut local_txn = None;
        let txn = maybe_local_txn!(self, rw_txn, local_txn);

        // Delete any PersonRelay with this url
        self.delete_person_relays(|f| f.url == *url, Some(txn))?;

        // Delete the relay
        self.db_relays3()?.delete(txn, key)?;

        maybe_local_txn_commit!(local_txn);

        Ok(())
    }

    pub(crate) fn modify_relay3<'a, M>(
        &'a self,
        url: &RelayUrl,
        mut modify: M,
        rw_txn: Option<&mut RwTxn<'a>>,
    ) -> Result<(), Error>
    where
        M: FnMut(&mut Relay3),
    {
        let key = key!(url.as_str().as_bytes());
        if key.is_empty() {
            return Err(ErrorKind::Empty("relay url".to_owned()).into());
        }

        let mut local_txn = None;
        let txn = maybe_local_txn!(self, rw_txn, local_txn);

        let bytes = self.db_relays3()?.get(txn, key)?;
        let mut relay = match bytes {
            Some(bytes) => serde_json::from_slice(bytes)?,
            None => Relay3::new(url.to_owned()),
        };
        modify(&mut relay);
        let bytes = serde_json::to_vec(&relay)?;
        self.db_relays3()?.put(txn, key, &bytes)?;

        maybe_local_txn_commit!(local_txn);

        Ok(())
    }

    pub(crate) fn modify_all_relays3<'a, M>(
        &'a self,
        mut modify: M,
        rw_txn: Option<&mut RwTxn<'a>>,
    ) -> Result<(), Error>
    where
        M: FnMut(&mut Relay3),
    {
        let mut local_txn = None;
        let txn = maybe_local_txn!(self, rw_txn, local_txn);

        {
            let mut iter = self.db_relays3()?.iter_mut(txn)?;
            while let Some(result) = iter.next() {
                let (key, val) = result?;
                let mut dbrelay: Relay3 = serde_json::from_slice(val)?;
                modify(&mut dbrelay);
                let bytes = serde_json::to_vec(&dbrelay)?;
                // to deal with the unsafety of put_current
                let key = key.to_owned();
                unsafe {
                    iter.put_current(&key, &bytes)?;
                }
            }
        }

        maybe_local_txn_commit!(local_txn);

        Ok(())
    }

    pub(crate) fn read_relay3(&self, url: &RelayUrl) -> Result<Option<Relay3>, Error> {
        let txn = self.get_read_txn()?;

        // Note that we use serde instead of speedy because the complexity of the
        // serde_json::Value type makes it difficult. Any other serde serialization
        // should work though: Consider bincode.
        let key = key!(url.as_str().as_bytes());
        if key.is_empty() {
            return Err(ErrorKind::Empty("relay url".to_owned()).into());
        }
        match self.db_relays3()?.get(&txn, key)? {
            Some(bytes) => Ok(Some(serde_json::from_slice(bytes)?)),
            None => Ok(None),
        }
    }

    pub(crate) fn filter_relays3<F>(&self, f: F) -> Result<IndexSet<Relay3>, Error>
    where
        F: Fn(&Relay3) -> bool,
    {
        let txn = self.env.read_txn()?;
        let mut output = IndexSet::new();
        let iter = self.db_relays3()?.iter(&txn)?;
        for result in iter {
            let (_key, val) = result?;
            let relay: Relay3 = serde_json::from_slice(val)?;
            if f(&relay) {
                output.insert(relay); // @TODO assert duplicates?
            }
        }
        Ok(output)
    }
}
