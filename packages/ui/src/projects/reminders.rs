//! The debt reminder (backlog 14.6) on the device. The sender seals who, how much and the project's
//! name under the project key, which the server never holds; the recipient's device opens it into
//! its own sentence. A participant claimed by no account and with no published handle
//! (reminder_handles.rs) gets the share sheet as before.
use api::reminders::reminders_controller::{get_reminders, reminders_seen, send_reminder, tag_reminders, tag_reminders_seen};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use shared::{EncryptedPair, Reminder, TagInboxItem, ReminderOutcome, RemindersSeen, SendReminder, TagRemindersSeen};
use uuid::Uuid;

use crate::common::local_storage::previous_keys_of;
use crate::common::{copy_text, key_of, read_from_ls, recent, share_link_for, share_message, Flash, LocalStorageState};
use crate::crypto::{decrypt_json, encrypt_padded_json};
use crate::projects::home_balances::Debt;
use crate::tid;

const USE: &str = "reminder";

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
struct Sealed {
    #[serde(rename = "use")]
    use_: String,
    project: Uuid,
    to: i32,
    from: String,
    amount: f64,
    currency: String,
    name: String,
}

/// Where a reminder waits: on the account, or on the participant's tag of a device without one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Origin {
    Account,
    Tag,
}

/// One reminder this device opened: `from` reminds me that I owe `amount` in `project`.
#[derive(Clone, Debug, PartialEq)]
pub struct OpenReminder {
    pub id: Uuid,
    pub origin: Origin,
    pub project_id: Uuid,
    pub from: String,
    pub amount: f64,
    pub currency: String,
    pub project: String,
}

/// What a tap on "Remind" came to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reminded {
    Sent,
    /// Nobody to ring: no account here, or the person claimed no participant. The share sheet.
    Share,
}

pub fn seal(key: &[u8; 32], debt: &Debt, to: i32) -> Result<EncryptedPair, String> {
    encrypt_padded_json(
        key,
        &Sealed {
            use_: USE.into(),
            project: debt.project_id,
            to,
            from: debt.my_name.clone(),
            amount: debt.amount,
            currency: debt.currency.clone(),
            name: debt.project_name.clone(),
        },
    )
}

/// Opens with the project's key or one it replaced. Refused when it names another project, or
/// another participant than mine: the server could move a reminder between rows, never forge one.
pub fn open(reminder: &Reminder, keys: &[[u8; 32]], me: Option<i32>) -> Option<OpenReminder> {
    let sealed = keys.iter().find_map(|k| decrypt_json::<Sealed>(k, &reminder.payload).ok())?;
    if sealed.use_ != USE || sealed.project != reminder.project_id || me.is_some_and(|m| m != sealed.to) {
        return None;
    }
    Some(OpenReminder {
        id: reminder.id,
        origin: Origin::Account,
        project_id: reminder.project_id,
        from: sealed.from,
        amount: sealed.amount,
        currency: sealed.currency,
        project: sealed.name,
    })
}

pub fn open_all(reminders: &[Reminder], state: &LocalStorageState) -> Vec<OpenReminder> {
    reminders
        .iter()
        .filter_map(|r| {
            let entry = state.projects.iter().find(|p| p.project_id == r.project_id)?;
            let keys: Vec<[u8; 32]> = key_of(entry).into_iter().chain(previous_keys_of(entry)).collect();
            open(r, &keys, entry.user_id)
        })
        .collect()
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Deserialize)]
struct Pushed {
    kind: String,
    reminder: Option<Reminder>,
}

/// The sentence the Android push service shows for a pushed reminder (backlog 14.8), in the
/// phone's language, before the app runs: the store is opened with the store key the Keystore
/// unwrapped, and nothing here needs the Dioxus runtime. `None` for whatever the bell would not
/// open, or a store that is not sealed: the generic line stays.
#[cfg(not(target_arch = "wasm32"))]
pub fn lock_screen_sentence(data_dir: &std::path::Path, store_key: &[u8; 32], lang: &str, record: &str) -> Option<String> {
    use crate::common::{local_storage::LS_KEY, store_seal};
    let pushed: Pushed = serde_json::from_str(record).ok()?;
    let reminder = pushed.reminder.filter(|_| pushed.kind == "generic")?;
    let bytes = std::fs::read(data_dir.join(format!("{LS_KEY}.json"))).ok()?;
    let state: LocalStorageState = serde_json::from_slice(&store_seal::open(store_key, LS_KEY, &bytes)?).ok()?;
    let opened = open_all(std::slice::from_ref(&reminder), &state).pop()?;
    let lang = crate::i18n::SUPPORTED.iter().map(|(code, _)| *code).find(|code| *code == lang).unwrap_or(crate::i18n::FALLBACK);
    let mut args = crate::i18n::FluentArgs::new();
    args.set("amount", crate::common::amount_in(opened.amount, &opened.currency, lang));
    args.set("project", opened.project);
    crate::i18n::translate_in(lang, "notifications-reminder", Some(&args))
}

/// Rings the participant's account, or the devices without one that published a handle there
/// (anonymous-reminders.md §3.3). A device without an account sends as its anonymous membership.
pub async fn remind(debt: &Debt, signed_in: bool) -> Reminded {
    let entry = read_from_ls().projects.into_iter().find(|p| p.project_id == debt.project_id);
    let (Some(entry), Some(to)) = (entry, debt.person_id.legacy_row()) else {
        return Reminded::Share;
    };
    let Some(key) = key_of(&entry) else { return Reminded::Share };
    let member_id = if signed_in { None } else { entry.anon_member_id };
    if !signed_in && member_id.is_none() {
        return Reminded::Share;
    }
    let Ok(payload) = seal(&key, debt, to) else { return Reminded::Share };
    let handles = match crate::common::claim_tags::tag_for(&entry, to) {
        Some(tag) => crate::projects::reminder_handles::handles_for(&key, debt.project_id, tag).await,
        None => Vec::new(),
    };
    let claim_tag = if handles.is_empty() { crate::common::claim_tags::held_tag(&entry, to) } else { crate::common::claim_tags::tag_for(&entry, to) };
    if !handles.is_empty() || member_id.is_some() {
        crate::common::project_token::scope_key(Some(&key));
    }
    match send_reminder(dioxus::fullstack::Json(SendReminder { claim_tag, project_id: debt.project_id, user_id: Some(to), payload, handles, member_id })).await {
        Ok(ReminderOutcome::Sent) => Reminded::Sent,
        Err(_) => Reminded::Share,
    }
}

/// The share sheet with a sentence and the project link, or the clipboard where there is none.
pub async fn share(debt: &Debt, mut flash: Signal<Option<Flash>>) {
    let Some(key) = read_from_ls().projects.iter().find(|p| p.project_id == debt.project_id).and_then(key_of) else {
        return;
    };
    let text = format!("{}\n{}", tid!("home-remind-message", project: debt.project_name.clone()), share_link_for(debt.project_id, &key));
    if share_message(&text).await {
        return;
    }
    if copy_text(&text).await {
        flash.set(Some(Flash::ok(tid!("link-copied"))));
    } else {
        flash.set(Some(Flash::err(tid!("copy-link-failed"))));
    }
}

thread_local! {
    static FOUND: std::cell::RefCell<Option<recent::Recent<Vec<Reminder>>>> = const { std::cell::RefCell::new(None) };
}

/// `reuse`: the reminders read for `account` within `recent::REUSE_MS`, none seen since.
pub fn load(mut list: Signal<Vec<OpenReminder>>, account: Uuid, reuse: bool) {
    if let Some(found) = reuse.then(|| recent::reuse(&FOUND, Some(account))).flatten() {
        list.set(open_all(&found, &read_from_ls()));
        return;
    }
    let since = recent::since();
    spawn(async move {
        if let Ok(found) = get_reminders().await {
            list.set(open_all(&found, &read_from_ls()));
            recent::keep(&FOUND, account, since, found);
        }
    });
}

/// A device without an account: the reminders waiting on its tag, in each project where it
/// published a handle, one project per request at nginx's pace (DOCUMENTATION.md §8).
pub fn load_tagged(mut list: Signal<Vec<OpenReminder>>) {
    spawn(async move {
        let state = read_from_ls();
        let items: Vec<TagInboxItem> = state
            .projects
            .iter()
            .filter(|p| p.anon_member_id.is_some())
            .filter_map(|entry| {
                let (held, key) = (entry.reminder_handle.as_ref()?, key_of(entry)?);
                Some(TagInboxItem { project_id: entry.project_id, claim_tag: held.tag, token: Some(crate::crypto::claim_token(&key).to_vec()) })
            })
            .take(shared::MAX_TAG_INBOX_ITEMS)
            .collect();
        if items.is_empty() {
            return;
        }
        if let Ok(found) = tag_reminders(dioxus::fullstack::Json(items)).await {
            list.set(open_all(&found, &state).into_iter().map(|r| OpenReminder { origin: Origin::Tag, ..r }).collect());
        }
    });
}

/// Shown in the open sheet is opened: the server forgets them, and they leave the list once the
/// sheet closes.
pub fn mark_seen(list: Signal<Vec<OpenReminder>>, mut posted: Signal<Vec<Uuid>>) {
    let ids: Vec<Uuid> = list.read().iter().map(|r| r.id).filter(|id| !posted.peek().contains(id)).collect();
    if ids.is_empty() {
        return;
    }
    posted.write().extend(ids.iter().copied());
    recent::forget_all();
    let fresh: Vec<OpenReminder> = list.read().iter().filter(|r| ids.contains(&r.id)).cloned().collect();
    spawn(async move {
        let on_account: Vec<Uuid> = fresh.iter().filter(|r| r.origin == Origin::Account).map(|r| r.id).collect();
        if !on_account.is_empty() {
            let _ = reminders_seen(dioxus::fullstack::Json(RemindersSeen { ids: on_account })).await;
        }
        let mut projects: Vec<Uuid> = fresh.iter().filter(|r| r.origin == Origin::Tag).map(|r| r.project_id).collect();
        projects.sort();
        projects.dedup();
        for (i, project_id) in projects.into_iter().enumerate() {
            if i > 0 {
                crate::common::sleep(crate::common::REQUEST_PACE_MS).await;
            }
            let ids = fresh.iter().filter(|r| r.origin == Origin::Tag && r.project_id == project_id).map(|r| r.id).collect();
            crate::common::project_token::scope(project_id);
            let _ = tag_reminders_seen(dioxus::fullstack::Json(TagRemindersSeen { project_id, ids })).await;
        }
    });
}

pub fn drop_seen(mut list: Signal<Vec<OpenReminder>>, mut posted: Signal<Vec<Uuid>>) {
    let seen = std::mem::take(&mut *posted.write());
    list.write().retain(|r| !seen.contains(&r.id));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{encrypt_json, generate_key};
    use crate::ids::ParticipantId;

    fn debt(project_id: Uuid) -> Debt {
        Debt {
            project_id,
            project_name: "Trip to Lisbon".into(),
            person: "Bob".into(),
            person_id: ParticipantId::from_row(7),
            amount: 12.5,
            currency: "EUR".into(),
            owed_to_me: true,
            my_name: "Alex".into(),
        }
    }

    fn reminder(project_id: Uuid, payload: EncryptedPair) -> Reminder {
        Reminder { id: Uuid::new_v4(), project_id, payload }
    }

    use base64::{engine::general_purpose::STANDARD as B64, Engine as _};

    /// In the decoded bytes of every ciphertext: a string the sealing leaks is in each, where one
    /// random ciphertext holds "EUR" by chance about once in 60 000 runs.
    fn in_clear(cts: &[&str], clear: &str) -> bool {
        cts.iter().all(|ct| B64.decode(ct).unwrap().windows(clear.len()).any(|w| w == clear.as_bytes()))
    }

    /// Backlog 0.1033: base64 is no plaintext. A ciphertext whose encoding happens to spell "EUR"
    /// carries no "EUR", which failed the test about once in 700 runs.
    #[test]
    fn a_ciphertext_whose_base64_spells_a_clear_string_carries_none() {
        assert!(!B64.decode("EURAAAAA").unwrap().windows(3).any(|w| w == b"EUR"));
        assert!(!in_clear(&["EURAAAAA"], "EUR"));
        let leaked = B64.encode(b"--EUR--");
        assert!(in_clear(&[&leaked, &leaked], "EUR"));
        assert!(!in_clear(&[&leaked, "EURAAAAA"], "EUR"));
    }

    #[test]
    fn the_server_carries_bytes_that_name_nobody_and_no_amount() {
        let (key, project) = (generate_key(), Uuid::new_v4());
        let (sealed, again) = (seal(&key, &debt(project), 7).unwrap(), seal(&key, &debt(project), 7).unwrap());
        let bytes = B64.decode(&sealed.ct).unwrap();
        for clear in ["Alex", "Trip to Lisbon", "12.5", "EUR", "reminder"] {
            assert!(!in_clear(&[&sealed.ct, &again.ct], clear), "{clear} in clear");
        }
        assert_eq!(bytes.len(), 256 + 16, "padded: the length says nothing of the names");
        assert!(bytes.len() <= shared::MAX_REMINDER_LENGTH);
    }

    #[test]
    fn the_recipient_opens_it_with_the_project_key_or_one_it_replaced() {
        let (old, new, other, project) = (generate_key(), generate_key(), generate_key(), Uuid::new_v4());
        let r = reminder(project, seal(&old, &debt(project), 7).unwrap());

        let opened = open(&r, &[new, old], Some(7)).unwrap();
        assert_eq!((opened.from.as_str(), opened.amount, opened.currency.as_str()), ("Alex", 12.5, "EUR"));
        assert_eq!(opened.project, "Trip to Lisbon");
        assert_eq!(open(&r, &[other], Some(7)), None);
    }

    #[test]
    fn a_reminder_moved_to_another_project_participant_or_use_is_refused() {
        let (key, project) = (generate_key(), Uuid::new_v4());
        let sealed = seal(&key, &debt(project), 7).unwrap();

        assert_eq!(open(&reminder(Uuid::new_v4(), sealed.clone()), &[key], Some(7)), None);
        assert_eq!(open(&reminder(project, sealed.clone()), &[key], Some(8)), None);
        assert!(open(&reminder(project, sealed), &[key], None).is_some());

        let mut other_use: serde_json::Value = serde_json::from_str(&crate::crypto::decrypt(&key, &seal(&key, &debt(project), 7).unwrap()).unwrap()).unwrap();
        other_use["use"] = "escrow".into();
        assert_eq!(open(&reminder(project, encrypt_json(&key, &other_use).unwrap()), &[key], Some(7)), None);
    }

    #[cfg(not(target_arch = "wasm32"))]
    struct Phone {
        dir: std::path::PathBuf,
        store_key: [u8; 32],
        project_key: [u8; 32],
        project: Uuid,
    }

    #[cfg(not(target_arch = "wasm32"))]
    impl Phone {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("counted_lock_screen_{name}_{}", std::process::id()));
            std::fs::remove_dir_all(&dir).ok();
            std::fs::create_dir_all(&dir).unwrap();
            let phone = Phone { dir, store_key: generate_key(), project_key: generate_key(), project: Uuid::new_v4() };
            phone.store(Some(7), phone.project_key, true);
            phone
        }

        fn store(&self, me: Option<i32>, key: [u8; 32], sealed: bool) {
            let state = LocalStorageState {
                projects: vec![crate::common::LocalStorageProject {
                    project_id: self.project,
                    user_id: me,
                    encryption_key: Some(crate::crypto::key_to_fragment(&key)),
                    ..Default::default()
                }],
                ..Default::default()
            };
            let json = serde_json::to_vec(&state).unwrap();
            let bytes = if sealed { crate::common::store_seal::seal(&self.store_key, crate::common::local_storage::LS_KEY, &json).unwrap() } else { json };
            std::fs::write(self.dir.join("counted_local_storage.json"), bytes).unwrap();
        }

        fn pushed(&self, payload: EncryptedPair) -> String {
            serde_json::json!({ "kind": "generic", "reminder": reminder(self.project, payload) }).to_string()
        }

        fn sentence(&self, lang: &str, record: &str) -> Option<String> {
            lock_screen_sentence(&self.dir, &self.store_key, lang, record).map(|s| s.replace(['\u{2068}', '\u{2069}'], ""))
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    impl Drop for Phone {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.dir).ok();
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_lock_screen_opens_a_pushed_reminder_into_the_sentence_in_the_phone_language() {
        let phone = Phone::new("opens");
        let record = phone.pushed(seal(&phone.project_key, &debt(phone.project), 7).unwrap());

        assert_eq!(phone.sentence("en", &record).as_deref(), Some("You owe €12.50 in Trip to Lisbon"));
        assert_eq!(phone.sentence("fr", &record).as_deref(), Some("Vous devez 12,50\u{a0}€ dans Trip to Lisbon"));
        assert_eq!(phone.sentence("xx", &record), phone.sentence("en", &record));
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_lock_screen_opens_a_reminder_sealed_under_a_key_the_project_replaced() {
        let phone = Phone::new("replaced");
        let old = generate_key();
        let state = LocalStorageState {
            projects: vec![crate::common::LocalStorageProject {
                project_id: phone.project,
                user_id: Some(7),
                encryption_key: Some(crate::crypto::key_to_fragment(&phone.project_key)),
                previous_keys: vec![(0, crate::crypto::key_to_fragment(&old))],
                ..Default::default()
            }],
            ..Default::default()
        };
        let sealed_store = crate::common::store_seal::seal(&phone.store_key, crate::common::local_storage::LS_KEY, &serde_json::to_vec(&state).unwrap()).unwrap();
        std::fs::write(phone.dir.join("counted_local_storage.json"), sealed_store).unwrap();

        assert!(phone.sentence("en", &phone.pushed(seal(&old, &debt(phone.project), 7).unwrap())).is_some());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_lock_screen_keeps_the_generic_line_for_anything_it_cannot_open() {
        let phone = Phone::new("refuses");
        let good = seal(&phone.project_key, &debt(phone.project), 7).unwrap();
        let record = phone.pushed(good.clone());
        assert!(phone.sentence("en", &record).is_some());

        assert_eq!(lock_screen_sentence(&phone.dir, &generate_key(), "en", &record), None, "another store key");
        assert_eq!(phone.sentence("en", r#"{"kind":"generic"}"#), None, "a server before 14.8 sends no reminder");
        assert_eq!(phone.sentence("en", &record.replace("\"generic\"", "\"key_changed\"")), None, "another kind");
        assert_eq!(phone.sentence("en", "not json"), None);
        assert_eq!(phone.sentence("en", &phone.pushed(seal(&generate_key(), &debt(phone.project), 7).unwrap())), None, "a key this phone lacks");
        assert_eq!(phone.sentence("en", &phone.pushed(seal(&phone.project_key, &debt(phone.project), 8).unwrap())), None, "another participant");
        let moved = serde_json::json!({ "kind": "generic", "reminder": reminder(Uuid::new_v4(), good.clone()) }).to_string();
        assert_eq!(phone.sentence("en", &moved), None, "moved to another project");

        let mut other_use: serde_json::Value = serde_json::from_str(&crate::crypto::decrypt(&phone.project_key, &good).unwrap()).unwrap();
        other_use["use"] = "escrow".into();
        assert_eq!(phone.sentence("en", &phone.pushed(encrypt_json(&phone.project_key, &other_use).unwrap())), None, "another use");

        phone.store(Some(7), phone.project_key, false);
        assert_eq!(phone.sentence("en", &record), None, "a plain store is never believed");

        phone.store(Some(7), generate_key(), true);
        assert_eq!(phone.sentence("en", &record), None, "the phone holds another key for the project");

        std::fs::remove_file(phone.dir.join("counted_local_storage.json")).unwrap();
        assert_eq!(phone.sentence("en", &record), None, "no store on the phone");
    }
}
