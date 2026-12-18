use crate::globals::GLOBALS;
use nostr_types::{Event, EventKind, PublicKey, Unixtime};
use sha2::Digest;

/// This represents a DM (direct message) channel which includes a set
/// of participants (usually just one, but can be a small group).
// internally the pubkeys are kept sorted so they can be compared
// that is why we don't expose the inner field directly.
//
// The pubkey of the gossip user is not included. If they send themselves
// a note, that channel has an empty vec.
//
// The second field indicates whether or not we can use NIP-17
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DmChannel(Vec<PublicKey>, bool);

impl DmChannel {
    pub fn new(public_keys: &[PublicKey]) -> DmChannel {
        let mut vec = public_keys.to_owned();
        vec.sort();
        vec.dedup();

        let can_use_nip17 = {
            if let Some(pk) = GLOBALS.identity.public_key() {
                if !matches!(GLOBALS.db().has_dm_relays(pk), Ok(true)) {
                    false
                } else {
                    let mut others_can_use_nip17 = true;
                    for pk in &vec {
                        if !matches!(GLOBALS.db().has_dm_relays(*pk), Ok(true)) {
                            others_can_use_nip17 = false;
                            break;
                        }
                    }
                    others_can_use_nip17
                }
            } else {
                false
            }
        };

        DmChannel(vec, can_use_nip17)
    }

    pub fn keys(&self) -> &[PublicKey] {
        &self.0
    }

    pub fn name(&self) -> String {
        if self.0.is_empty() {
            return match GLOBALS.identity.public_key() {
                Some(pk) => crate::names::best_name_from_pubkey_lookup(&pk),
                None => "[NOBODY]".to_string(),
            };
        }

        let mut output = String::new();
        let mut first = true;
        for pubkey in &self.0 {
            if first {
                first = false;
            } else {
                output.push_str(", ");
            }

            let name = crate::names::best_name_from_pubkey_lookup(pubkey);
            output.push_str(&name);
        }
        output
    }

    pub fn unique_id(&self) -> String {
        let mut hasher = sha2::Sha256::new();
        for pk in &self.0 {
            hasher.update(pk.as_bytes());
        }
        hex::encode(hasher.finalize())
    }

    pub fn can_use_nip17(&self) -> bool {
        self.1
    }

    pub async fn from_event(event: &Event, my_pubkey: Option<PublicKey>) -> Option<DmChannel> {
        let my_pubkey = match my_pubkey {
            Some(pk) => pk,
            None => GLOBALS.identity.public_key()?,
        };

        if event.kind == EventKind::EncryptedDirectMessage {
            let mut people: Vec<PublicKey> = event.people().iter().map(|(pk, _, _)| *pk).collect();
            people.push(event.pubkey);
            people.retain(|p| *p != my_pubkey);
            if people.len() > 1 {
                None
            } else {
                Some(Self::new(&people))
            }
        } else if event.kind == EventKind::GiftWrap {
            if let Ok(rumor) = GLOBALS.identity.unwrap_giftwrap(event).await {
                let rumor_event = rumor.into_event_with_bad_signature();
                let mut people: Vec<PublicKey> =
                    rumor_event.people().iter().map(|(pk, _, _)| *pk).collect();
                people.push(rumor_event.pubkey); // include author too
                people.retain(|p| *p != my_pubkey);
                Some(Self::new(&people))
            } else {
                None
            }
        } else if event.kind == EventKind::DmChat {
            // unwrapped rumor
            let mut people: Vec<PublicKey> = event.people().iter().map(|(pk, _, _)| *pk).collect();
            people.push(event.pubkey); // include author too
            people.retain(|p| *p != my_pubkey);
            Some(Self::new(&people))
        } else {
            None
        }
    }
}

/// Data about a DM channel such as when the latest message occurred, how many massages
/// it has, and how many are unread.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DmChannelData {
    pub dm_channel: DmChannel,
    pub latest_message_created_at: Unixtime,
    pub latest_message_content: Option<String>,
    pub message_count: usize,
    pub unread_message_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::{test_identity, test_storage};
    use nostr_types::{EventReference, Id, Identity, PreEvent, PrivateKey, Tag};

    /// A private message from `sender` to `partner`.
    fn message(sender: PublicKey, partner: PublicKey, created: i64) -> PreEvent {
        PreEvent {
            pubkey: sender,
            created_at: Unixtime(created),
            kind: EventKind::DmChat,
            tags: vec![Tag::new(&["p", partner.as_hex_string().as_str()])],
            content: "a private message".to_owned(),
        }
    }

    #[tokio::test]
    async fn own_private_messages_are_not_counted_as_unread() {
        let storage = test_storage();
        let my_pubkey = test_identity();
        let other = Identity::from_private_key(PrivateKey::generate(), "", 1).unwrap();
        let other_pubkey = other.public_key().unwrap();

        // what the other side sends us, and the copy we keep of our own answer
        let incoming = other
            .giftwrap(message(other_pubkey, my_pubkey, 2000), my_pubkey)
            .await
            .unwrap();
        let own = GLOBALS
            .identity
            .giftwrap(message(my_pubkey, other_pubkey, 2001), my_pubkey)
            .await
            .unwrap();
        for wrap in [&incoming, &own] {
            storage.write_event(wrap, None).await.unwrap();
        }
        storage.index_unindexed_giftwraps().await.unwrap();

        let channels: Vec<_> = storage
            .dm_channels()
            .await
            .unwrap()
            .into_iter()
            .filter(|data| data.dm_channel.keys() == [other_pubkey])
            .collect();
        assert_eq!(channels.len(), 1);
        assert_eq!(channels[0].message_count, 2);
        assert_eq!(
            channels[0].unread_message_count, 1,
            "our own message must not count as unread"
        );
    }

    /// A private message from us to `partner`, wrapped for us, with a lifetime
    /// (NIP-40) or without one.
    async fn own_message_with_lifetime(
        partner: PublicKey,
        created: i64,
        expiration: Option<i64>,
    ) -> Event {
        let mut wrap = GLOBALS
            .identity
            .giftwrap(message(test_identity(), partner, created), test_identity())
            .await
            .unwrap();
        if let Some(expiration) = expiration {
            wrap.tags
                .push(Tag::new(&["expiration", expiration.to_string().as_str()]));
        }
        wrap
    }

    #[tokio::test]
    async fn a_private_message_past_its_lifetime_is_not_stored() {
        let storage = test_storage();
        let partner = PrivateKey::generate().public_key();
        let now = Unixtime::now().0;

        // The lifetime reaches far beyond any later point in time another test looks at.
        let within = own_message_with_lifetime(partner, now - 60, Some(now + 7 * 86400)).await;
        let past = own_message_with_lifetime(partner, now - 60, Some(now - 1)).await;
        for wrap in [&within, &past] {
            crate::process::process_new_event(wrap, None, None, false, false)
                .await
                .unwrap();
        }

        assert!(
            storage.has_event(within.id).unwrap(),
            "a message still within its lifetime is stored"
        );
        assert!(
            !storage.has_event(past.id).unwrap(),
            "a message past its lifetime is not stored"
        );
    }

    #[tokio::test]
    async fn a_private_message_is_deleted_when_its_lifetime_passes() {
        async fn messages(
            storage: &crate::storage::Storage,
            channel: &DmChannel,
            time: i64,
        ) -> Vec<Id> {
            storage.dm_events_at(channel, Unixtime(time)).await.unwrap()
        }
        fn count(channels: &[DmChannelData], channel: &DmChannel) -> Option<usize> {
            channels
                .iter()
                .find(|data| &data.dm_channel == channel)
                .map(|data| data.message_count)
        }

        let storage = test_storage();
        let partner = PrivateKey::generate().public_key();
        let now = Unixtime::now().0;
        let expiration = now + 3600;
        let wrap = own_message_with_lifetime(partner, now - 60, Some(expiration)).await;
        storage.write_event(&wrap, None).await.unwrap();
        storage.index_unindexed_giftwraps().await.unwrap();
        let channel = DmChannel::new(&[partner]);

        // Within its lifetime the message is there
        assert_eq!(messages(storage, &channel, now).await, vec![wrap.id]);
        assert_eq!(
            count(
                &storage.dm_channels_at(Unixtime(now)).await.unwrap(),
                &channel
            ),
            Some(1)
        );

        // From its time on it is not shown, and the next pass over the messages deletes it
        assert!(messages(storage, &channel, expiration).await.is_empty());
        storage.dm_channels_at(Unixtime(expiration)).await.unwrap();
        assert!(!storage.has_event(wrap.id).unwrap());
        assert_eq!(
            count(
                &storage.dm_channels_at(Unixtime(expiration)).await.unwrap(),
                &channel
            ),
            None
        );
    }
    #[tokio::test]
    async fn a_private_message_is_removed_by_a_deletion_request() {
        let storage = test_storage();
        let me = test_identity();
        let other = Identity::from_private_key(PrivateKey::generate(), "", 1).unwrap();
        let other_pubkey = other.public_key().unwrap();
        let now = Unixtime::now().0;

        let written = message(other_pubkey, me, now - 60);
        let wrap = other.giftwrap(written.clone(), me).await.unwrap();
        let number = GLOBALS.identity.unwrap_giftwrap(&wrap).await.unwrap().id;
        storage.write_event(&wrap, None).await.unwrap();

        // The other side asks us to delete that message, inside a private message
        let mut request = written;
        request.created_at = Unixtime(now - 30);
        request.kind = EventKind::EventDeletion;
        request
            .tags
            .push(Tag::new(&["e", number.as_hex_string().as_str()]));
        let request = other.giftwrap(request, me).await.unwrap();
        crate::process::process_new_event(&request, None, None, false, false)
            .await
            .unwrap();

        let channel = DmChannel::new(&[other_pubkey]);
        let shown = storage.dm_events_at(&channel, Unixtime(now)).await.unwrap();
        assert!(
            !shown.contains(&request.id),
            "a request to delete is not a message and is not shown"
        );

        // The next pass over the messages applies it
        storage.dm_channels_at(Unixtime(now)).await.unwrap();
        assert!(
            !storage.has_event(wrap.id).unwrap(),
            "the message is removed"
        );
        assert!(
            !storage.has_event(request.id).unwrap(),
            "the request is not kept"
        );
        assert!(storage
            .dm_events_at(&channel, Unixtime(now))
            .await
            .unwrap()
            .is_empty());

        // The message does not come back when another relay delivers it again
        let again = other
            .giftwrap(message(other_pubkey, me, now - 60), me)
            .await
            .unwrap();
        crate::process::process_new_event(&again, None, None, false, false)
            .await
            .unwrap();
        assert!(!storage.has_event(again.id).unwrap());
    }

    #[tokio::test]
    async fn deleting_our_private_message_tells_the_conversation() {
        let _ = test_storage();
        let me = test_identity();
        let partner = PrivateKey::generate().public_key();
        let now = Unixtime::now().0;

        // the copy we keep of a message we sent
        let wrap = own_message_with_lifetime(partner, now - 60, None).await;
        let written = GLOBALS
            .identity
            .unwrap_giftwrap(&wrap)
            .await
            .unwrap()
            .into_event_with_bad_signature();

        let deletions = crate::post::prepare_private_message_deletion(me, &written)
            .await
            .unwrap();
        assert_eq!(deletions.len(), 2, "one for the partner and one for us");

        // Our copy names the message, and the conversation it belongs to
        let ours = deletions
            .iter()
            .find(|(deletion, _)| deletion.is_tagged(&me))
            .map(|(deletion, _)| deletion)
            .unwrap();
        let ours = GLOBALS
            .identity
            .unwrap_giftwrap(ours)
            .await
            .unwrap()
            .into_event_with_bad_signature();
        assert_eq!(ours.kind, EventKind::EventDeletion);
        let (targets, _reason) = ours.deletes().unwrap();
        assert_eq!(targets.len(), 1);
        assert!(matches!(
            targets[0],
            EventReference::Id { id, .. } if id == written.id
        ));
        assert!(ours
            .people()
            .iter()
            .any(|(pubkey, _, _)| *pubkey == partner));

        // The other one is for the partner only. It is sealed for them, so we
        // cannot read it back; we can only see who it is for.
        let theirs = deletions
            .iter()
            .find(|(deletion, _)| deletion.is_tagged(&partner))
            .map(|(deletion, _)| deletion)
            .unwrap();
        assert_eq!(theirs.kind, EventKind::GiftWrap);
        assert!(GLOBALS.identity.unwrap_giftwrap(theirs).await.is_err());
    }
}
