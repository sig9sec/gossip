use crate::error::{Error, ErrorKind};
use crate::storage::{RawDatabase, Storage};
use heed::{DatabaseFlags, RwTxn};
use nostr_types::Id;
use std::sync::OnceLock;

// Hashtag -> Id
// (dup keys, so multiple Ids per hashtag)
//   key: key!(hashtag.as_bytes())
//   val: id.as_slice() | Id(val[0..32].try_into()?)

static HASHTAGS1_DB: OnceLock<RawDatabase> = OnceLock::new();

impl Storage {
    pub(super) fn db_hashtags1(&self) -> Result<RawDatabase, Error> {
        self.table(
            &HASHTAGS1_DB,
            Some("hashtags"),
            DatabaseFlags::DUP_SORT | DatabaseFlags::DUP_FIXED,
        )
    }

    pub(crate) fn add_hashtag1<'a>(
        &'a self,
        hashtag: &String,
        id: Id,
        rw_txn: Option<&mut RwTxn<'a>>,
    ) -> Result<(), Error> {
        let key = key!(hashtag.as_bytes());
        if key.is_empty() {
            return Err(ErrorKind::Empty("hashtag".to_owned()).into());
        }
        let bytes = id.as_slice();

        let mut local_txn = None;
        let txn = maybe_local_txn!(self, rw_txn, local_txn);

        self.db_hashtags1()?.put(txn, key, bytes)?;

        maybe_local_txn_commit!(local_txn);

        Ok(())
    }

    #[allow(dead_code)]
    pub(crate) fn get_event_ids_with_hashtag1(&self, hashtag: &str) -> Result<Vec<Id>, Error> {
        let key = key!(hashtag.as_bytes());
        if key.is_empty() {
            return Err(ErrorKind::Empty("hashtag".to_owned()).into());
        }
        let txn = self.env.read_txn()?;
        let mut output: Vec<Id> = Vec::new();
        let iter = match self.db_hashtags1()?.get_duplicates(&txn, key)? {
            Some(i) => i,
            None => return Ok(vec![]),
        };
        for result in iter {
            let (_key, val) = result?;
            let id = Id(val[0..32].try_into()?);
            output.push(id);
        }
        Ok(output)
    }
}
