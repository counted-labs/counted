//! What a device owes at a friends read (docs/plans/friend-names.md §3): single-use keys for those
//! who will ask, the user's name on each request they sent, and for each friend who lacks it.
//! Only to someone the user asked or accepted: a row the server serves proves nothing.

use api::friends::friends_controller::{leave_request_keys, put_request_names, take_request_keys, update_friend_names};
use dioxus::fullstack::Json;
use dioxus::prelude::{ServerFnError, Signal};
use shared::{Account, Friend, FriendsView, IssuedRequestKey, LeaveRequestKeys, TakeRequestKeys, UpdateFriendNames, MAX_NAME_BATCH, REQUEST_KEY_STOCK};
use uuid::Uuid;

use super::friend_names::{open_request_name, request_key, seal_friend_name, seal_request_name};
use super::friends_service::{notify_address, read_label, OwnKeys};
use super::friend_pins;
use crate::common::{update_ls_if_changed, LocalStorageState};
use base64::{engine::general_purpose::STANDARD as B64, Engine};

const ASK_AGAIN_MS: i64 = 3_600_000;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct NamesDue {
    pub keys: Option<LeaveRequestKeys>,
    pub requests: Vec<Uuid>,
    pub friends: Vec<UpdateFriendNames>,
    pub name: String,
}

/// Whether the label of `friend` shows that this account asked them. The server cannot write one,
/// but could move one: an address must be the friend's, and any other label sits on one row alone.
fn asked_by_me(account_key: &[u8; 32], friend: &Friend, view: &FriendsView) -> bool {
    let Some(label) = &friend.label else { return false };
    let Ok(text) = crate::crypto::decrypt(account_key, label).map(read_label) else { return false };
    match notify_address(&text) {
        Some(address) => address.eq_ignore_ascii_case(friend.email.trim()),
        None => {
            let labels = view.friends.iter().filter_map(|f| f.label.as_ref()).chain(view.outgoing.iter().map(|o| &o.label));
            labels.filter(|l| l.iv == label.iv).count() == 1
        }
    }
}

/// `view` and `changed` as this device checked them: a held key is absent from `view`. Nothing for
/// a server that says nothing of the stock: it knows none of this.
pub fn due(view: &FriendsView, changed: &[Uuid], own: &OwnKeys, account: &Account, account_key: &[u8; 32], state: &LocalStorageState, now_ms: i64) -> Option<NamesDue> {
    let left = usize::try_from(view.request_keys_left?).unwrap_or(0);
    let fresh = || request_key(own, account.id, Uuid::new_v4());
    let stock: Vec<_> = (left..REQUEST_KEY_STOCK).map(|_| fresh()).collect();
    let nameless = view.incoming.iter().filter(|r| !r.key_waiting && r.name.as_ref().and_then(|n| open_request_name(own, account.id, r.id, n)).is_none());
    let bound: Vec<_> = nameless.take(MAX_NAME_BATCH).map(|r| IssuedRequestKey { request_id: r.id, key: fresh() }).collect();
    let keypair = B64.encode(shared::box_key_hash(&own.x25519_public, &own.kem_public));
    let keys = (!stock.is_empty() || !bound.is_empty()).then_some(LeaveRequestKeys { keypair, stock, bound });

    let Some(name) = crate::crypto::decrypt_json::<String>(account_key, &account.display_name).ok().filter(|n| !n.trim().is_empty()) else {
        return Some(NamesDue { keys, ..Default::default() });
    };
    let asked_lately = |id: &Uuid| state.names_asked.get(id).is_some_and(|at| (0..ASK_AGAIN_MS).contains(&(now_ms - at)));
    let mine = |label| crate::crypto::decrypt(account_key, label).is_ok();
    let requests = view.outgoing.iter().filter(|o| mine(&o.label) && !asked_lately(&o.id)).map(|o| o.id).collect();
    let owed: Vec<_> = view
        .friends
        .iter()
        .filter(|f| f.owes_name && !changed.contains(&f.account_id))
        .filter(|f| friend_pins::is_mine(state, account.id, f.account_id) || asked_by_me(account_key, f, view))
        .filter_map(|f| seal_friend_name(own, account.id, f, &name))
        .collect();
    let friends = owed
        .chunks(MAX_NAME_BATCH)
        .map(|names| UpdateFriendNames { name_iv: account.display_name.iv.clone(), amk_epoch: Some(account.amk_epoch), amk_account: Some(account.id), names: names.to_vec() })
        .collect();
    Some(NamesDue { keys, requests, friends, name })
}

/// Each part stands alone: what fails is owed again at the next friends read.
pub async fn send(ls_ctx: Signal<LocalStorageState>, due: NamesDue) {
    if let Some(keys) = due.keys {
        leave_request_keys(Json(keys)).await.ok();
    }
    for ids in due.requests.chunks(MAX_NAME_BATCH) {
        let now = shared::time::DateTime::now_utc().unix_millis();
        update_ls_if_changed(ls_ctx, |state| state.names_asked.extend(ids.iter().map(|id| (*id, now))));
        if name_requests(ids, &due.name).await.is_err() {
            update_ls_if_changed(ls_ctx, |state| state.names_asked.retain(|id, _| !ids.contains(id)));
            break;
        }
    }
    for names in due.friends {
        let sent = update_friend_names(Json(names)).await;
        crate::auth::account_key::note(&sent);
        if sent.is_err() {
            break;
        }
    }
}

async fn name_requests(ids: &[Uuid], name: &str) -> Result<(), ServerFnError> {
    let issued = take_request_keys(Json(TakeRequestKeys { request_ids: ids.to_vec() })).await?;
    let sealed = issued.iter().filter(|k| ids.contains(&k.request_id)).filter_map(|k| seal_request_name(name, k.request_id, &k.key)).collect();
    put_request_names(Json(sealed)).await
}

/// The user accepted, compared or invited this friend: moved to the friend record at the next read.
pub fn vouch(ls_ctx: Signal<LocalStorageState>, friendships: impl IntoIterator<Item = Uuid>) {
    update_ls_if_changed(ls_ctx, |state| state.friends_vouched.extend(friendships));
}

/// Forgets what is no longer on the list.
pub fn prune(state: &mut LocalStorageState, view: &FriendsView) {
    state.names_asked.retain(|id, _| view.outgoing.iter().any(|o| o.id == *id));
    state.friends_vouched.retain(|id| view.friends.iter().any(|f| f.id == *id) || view.incoming.iter().any(|r| r.id == *id));
}
