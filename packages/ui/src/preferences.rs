//! UI preferences that follow the account rather than the device.
//!
//! The server stores them as an opaque blob encrypted with the account key, exactly as it does the
//! display name, so syncing a preference never tells it anything about the account. Everything that
//! decides *what* to sync lives here; the picker and the settings page only call in.

use api::auth::auth_controller::{me, update_preferences};
use dioxus::fullstack::Json;
use dioxus::prelude::*;
use shared::{Account, Preferences, UpdatePreferences};
use shared::time::Date;
use std::collections::{BTreeMap, HashSet};
use uuid::Uuid;

use crate::common::{is_preferences_stale_error, read_from_ls, request_once, update_ls_if_changed, Flash, LocalStorageState};
use crate::crypto::{decrypt_json, encrypt_padded_json_within};
use crate::tid;

/// The account's stored language, or `None` when it has never saved one, the blob does not decrypt,
/// or the code is not one we ship.
pub fn account_language(account: &Account, key: &[u8; 32]) -> Option<String> {
    let pair = account.preferences.as_ref()?;
    let prefs: Preferences = decrypt_json(key, pair).ok()?;
    let code = prefs.language?;
    crate::i18n::SUPPORTED.iter().find(|(c, _)| *c == code).map(|(c, _)| c.to_string())
}

/// Encrypts and stores the language on the account. Best effort: a failure leaves the local choice
/// in place, which is the one that is actually driving the UI, so there is nothing to tell the user
/// and nothing they could do about it.
pub fn push_language(mut auth: Signal<Option<Account>>, account: &Account, key: [u8; 32], code: String) {
    let account = account.clone();
    spawn(async move {
        if let Ok(written) = save(account, key, move |prefs| with_language(prefs, code.clone())).await {
            auth.set(Some(written));
        }
    });
}

/// The badges switch, a deliberate choice: written at once, with the earned badges merged in as on
/// every write.
pub fn push_badges(mut auth: Signal<Option<Account>>, account: &Account, key: [u8; 32]) {
    let account = account.clone();
    spawn(async move {
        if let Ok(written) = save(account, key, |prefs| prefs).await {
            auth.set(Some(written));
        }
    });
}

/// The one shown badge, or none (docs/plans/gamification.md §4): saved, then signed and published for
/// every membership this device holds a key for, or taken down everywhere.
pub fn push_shown(mut auth: Signal<Option<Account>>, account: &Account, key: [u8; 32], ls: LocalStorageState, shown: Option<String>) {
    let account = account.clone();
    spawn(async move {
        let chosen = shown.clone();
        if let Ok(written) = save(account, key, move |mut prefs| {
            prefs.badges.shown = chosen.clone();
            prefs
        })
        .await
        {
            auth.set(Some(written));
        }
        let _ = crate::badges::shown::publish(&ls, shown.as_deref()).await;
    });
}

/// Writes `change` over the stored blob, on condition that it is still the stored one: an
/// unconditional write let a device left open revert what another had switched since (audit
/// 2026-10-19 L3). When another device did write in between, the account is read again and the
/// change applied to what it holds now, once. Returns the account as written.
async fn save(
    account: Account,
    key: [u8; 32],
    change: impl Fn(Preferences) -> Preferences,
) -> Result<Account, ServerFnError> {
    match write(&account, &key, &change).await {
        Err(e) if is_preferences_stale_error(&e) => {
            let fresh = me().await?.ok_or_else(|| ServerFnError::new(shared::errors::UNAUTHENTICATED))?;
            write(&fresh, &key, &change).await
        }
        other => other,
    }
}

async fn write(
    account: &Account,
    key: &[u8; 32],
    change: &impl Fn(Preferences) -> Preferences,
) -> Result<Account, ServerFnError> {
    let mut prefs = change(stored(account, key));
    crate::badges::merge_into(&mut prefs, account.id);
    prefs.personal_project = prefs.personal_project.or_else(|| held_personal(&read_from_ls(), account));
    let expected_iv = account.preferences.as_ref().map(|p| p.iv.clone());
    let action = request_once::action(&[b"update_preferences", &serde_json::to_vec(&(&prefs, &expected_iv)).unwrap_or_default()]);
    let (id, update) = match request_once::kept::<UpdatePreferences>(&action) {
        Some(kept) => kept,
        None => {
            let (amk_epoch, amk_account) = crate::auth::account_key::amk_named_for(key)?;
            let pair = encrypt_padded_json_within(key, &prefs, shared::MAX_PREFERENCES_LENGTH).map_err(ServerFnError::new)?;
            (uuid::Uuid::new_v4(), UpdatePreferences { preferences: pair, expected_iv, amk_epoch, amk_account })
        }
    };
    let pair = update.preferences.clone();
    let written = request_once::send(action, id, update, |u| update_preferences(Json(u))).await;
    crate::auth::account_key::note(&written);
    written?;
    Ok(Account { preferences: Some(pair), ..account.clone() })
}

/// A blob that does not decrypt is replaced: nothing in it can be kept but the personal project this
/// device holds, which `write` puts back.
fn stored(account: &Account, key: &[u8; 32]) -> Preferences {
    account
        .preferences
        .as_ref()
        .and_then(|pair| decrypt_json::<Preferences>(key, pair).ok())
        .unwrap_or_default()
}


fn with_language(prefs: Preferences, code: String) -> Preferences {
    Preferences { language: Some(code), ..prefs }
}

/// What the account says its personal project is. Preferences that do not open are never taken for
/// an account without one, or a second would be created over the first (backlog 37.143).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PersonalNamed {
    Project(Uuid),
    Nothing,
    Unreadable,
}

pub fn personal_named(account: &Account, key: Option<&[u8; 32]>) -> PersonalNamed {
    let Some(key) = key else { return PersonalNamed::Unreadable };
    let Some(pair) = &account.preferences else { return PersonalNamed::Nothing };
    match decrypt_json::<Preferences>(key, pair) {
        Ok(prefs) => prefs.personal_project.map_or(PersonalNamed::Nothing, PersonalNamed::Project),
        Err(_) => PersonalNamed::Unreadable,
    }
}

/// The personal project this device holds for `account`, unless a reset retired its memberships.
pub(crate) fn held_personal(state: &LocalStorageState, account: &Account) -> Option<Uuid> {
    state
        .personal_project
        .filter(|_| state.personal_project_owner == Some(account.id))
        .filter(|_| !crate::auth::recovery_flow::memberships_reset(state, account))
}

/// Only the account names the personal project: a payload's `kind` and its participants' `removed`
/// are any key holder's to write, so no project is adopted from what it holds (backlog 0.942). An
/// answer that names none leaves the one this account named before.
pub fn settle_personal(state: &mut LocalStorageState, account: &Account, key: Option<&[u8; 32]>) {
    state.personal_project = match personal_named(account, key) {
        PersonalNamed::Project(id) => Some(id),
        PersonalNamed::Nothing | PersonalNamed::Unreadable => held_personal(state, account),
    };
    state.personal_project_owner = state.personal_project.map(|_| account.id);
}

pub fn sync_personal_project(account: &Account, key: Option<&[u8; 32]>, ls_ctx: Signal<LocalStorageState>) {
    update_ls_if_changed(ls_ctx, |state| settle_personal(state, account, key));
}

/// Names the held personal project again when the account does not: the write that followed its
/// creation failed, or an older blob was served.
pub async fn name_held_personal(account: Account, key: [u8; 32]) -> Account {
    if personal_named(&account, Some(&key)) != PersonalNamed::Nothing {
        return account;
    }
    let Some(id) = held_personal(&read_from_ls(), &account) else { return account };
    remember_personal_project(account.clone(), key, id).await.unwrap_or(account)
}

/// Names `id`, unless another device named one first: the account returned says which holds.
pub async fn remember_personal_project(account: Account, key: [u8; 32], id: Uuid) -> Result<Account, ServerFnError> {
    save(account, key, move |prefs| with_personal(prefs, id)).await
}

fn with_personal(prefs: Preferences, id: Uuid) -> Preferences {
    Preferences { personal_project: prefs.personal_project.or(Some(id)), ..prefs }
}

/// The account stops naming `gone`, a project it no longer holds, so another can be created. This
/// device forgets it first, or `write` would put it back; a refused write leaves the account naming
/// it, and the next start brings it back here.
pub async fn unname_personal(account: Account, key: [u8; 32], gone: Uuid, ls_ctx: Signal<LocalStorageState>) -> Result<Account, ServerFnError> {
    update_ls_if_changed(ls_ctx, |state| forget_personal(state, gone));
    let written = save(account, key, move |prefs| without_personal(prefs, gone)).await?;
    sync_personal_project(&written, Some(&key), ls_ctx);
    Ok(written)
}

fn forget_personal(state: &mut LocalStorageState, gone: Uuid) {
    if state.personal_project == Some(gone) {
        state.personal_project = None;
        state.personal_project_owner = None;
    }
}

fn without_personal(prefs: Preferences, gone: Uuid) -> Preferences {
    Preferences { personal_project: prefs.personal_project.filter(|id| *id != gone), ..prefs }
}

/// The groups switched off "Compter dans mes dépenses" (designs R4, R5), now and month by month.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Uncounted {
    now: HashSet<Uuid>,
    flips: BTreeMap<Uuid, Vec<String>>,
}

impl Uncounted {
    pub fn contains(&self, id: &Uuid) -> bool {
        self.now.contains(id)
    }

    pub fn is_empty(&self) -> bool {
        self.now.is_empty()
    }

    /// Whether `id`'s shares of `month` count, as the switch stood that month.
    pub fn counts_in(&self, id: Uuid, month: Date) -> bool {
        let month = month_key(month);
        settled(self.flips.get(&id).cloned().unwrap_or_default(), self.now.contains(&id)).iter().filter(|f| **f <= month).count() % 2 == 0
    }
}

#[cfg(test)]
impl Uncounted {
    pub fn off_since(id: Uuid, month: Date) -> Self {
        Uncounted { now: HashSet::from([id]), flips: BTreeMap::from([(id, vec![month_key(month)])]) }
    }
}

impl<const N: usize> From<[Uuid; N]> for Uncounted {
    fn from(ids: [Uuid; N]) -> Self {
        Uncounted { now: ids.into_iter().collect(), flips: BTreeMap::new() }
    }
}

pub fn uncounted_projects(account: &Account, key: &[u8; 32]) -> Uncounted {
    let prefs = stored(account, key);
    Uncounted { now: prefs.uncounted_projects.into_iter().collect(), flips: prefs.uncounted_since }
}

/// Before any month: a group switched off before its months were kept stays off in all of them.
const EVER: &str = "0000-01";

fn month_key(month: Date) -> String {
    format!("{:04}-{:02}", month.year(), month.month())
}

/// Flips that end where the list stands now: an older build's flip, which wrote the list alone,
/// undoes the last kept one, or dates the switch from before any month.
fn settled(mut flips: Vec<String>, off_now: bool) -> Vec<String> {
    if (flips.len() % 2 == 1) != off_now && flips.pop().is_none() {
        flips.push(EVER.to_string());
    }
    flips
}

fn with_counted(mut prefs: Preferences, project_id: Uuid, counted: bool, month: Date) -> Preferences {
    let off_now = prefs.uncounted_projects.contains(&project_id);
    let mut flips = settled(prefs.uncounted_since.remove(&project_id).unwrap_or_default(), off_now);
    if off_now == counted {
        let month = month_key(month);
        match flips.last() {
            Some(last) if *last >= month => {
                flips.pop();
            }
            _ => flips.push(month),
        }
    }
    if !flips.is_empty() {
        prefs.uncounted_since.insert(project_id, flips);
    }
    prefs.uncounted_projects.retain(|id| *id != project_id);
    if !counted {
        prefs.uncounted_projects.push(project_id);
    }
    prefs
}

/// Applied to the signed-in account at once, so every page reading it follows the switch, and put
/// back if the server refuses it.
pub fn push_counted(
    mut auth: Signal<Option<Account>>,
    key: [u8; 32],
    project_id: Uuid,
    counted: bool,
    mut flash: Signal<Option<Flash>>,
) {
    let Some(account) = auth.peek().clone() else { return };
    let month = crate::common::local_today();
    let Ok(pair) = encrypt_padded_json_within(&key, &with_counted(stored(&account, &key), project_id, counted, month), shared::MAX_PREFERENCES_LENGTH) else {
        return;
    };
    if let Some(a) = auth.write().as_mut() {
        a.preferences = Some(pair);
    }
    spawn(async move {
        match save(account.clone(), key, move |prefs| with_counted(prefs, project_id, counted, month)).await {
            Ok(written) => auth.set(Some(written)),
            Err(_) => {
                auth.set(Some(account));
                flash.set(Some(Flash::err(tid!("counted-save-failed"))));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use shared::time::Date;
    use super::*;
    use crate::crypto::encrypt_json;
    use shared::EncryptedPair;
    use uuid::Uuid;

    const KEY: [u8; 32] = [7u8; 32];

    fn account(preferences: Option<EncryptedPair>) -> Account {
        Account {
            id: Uuid::new_v4(),
            email: "a@b.c".to_string(),
            display_name: EncryptedPair::default(),
            created_at: Date::from_ymd_opt(2026, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap(),
            email_verified: true,
            kdf_salt: vec![0; 16],
            kdf_version: 1,
            preferences,
            payment_methods: None,
            public_key: None,
            private_key: None,
            ..Default::default()
        }
    }

    #[test]
    fn a_stored_language_round_trips() {
        let pair = encrypt_json(&KEY, &Preferences { language: Some("de".to_string()), ..Default::default() }).unwrap();

        assert_eq!(account_language(&account(Some(pair)), &KEY), Some("de".to_string()));
    }

    #[test]
    fn an_account_that_never_saved_one_has_none() {
        assert_eq!(account_language(&account(None), &KEY), None);
    }

    /// The wrong key is an ordinary case, not an attack: a device can hold a session without the
    /// account key (local store cleared), and the display name already degrades the same way.
    #[test]
    fn an_undecryptable_blob_is_none_rather_than_a_panic() {
        let pair = encrypt_json(&KEY, &Preferences { language: Some("de".to_string()), ..Default::default() }).unwrap();

        assert_eq!(account_language(&account(Some(pair)), &[9u8; 32]), None);
    }

    /// The blob is written by a client, so a language we no longer ship - or never did - must not
    /// reach `set_language` and be persisted onward.
    #[test]
    fn a_language_we_do_not_ship_is_rejected() {
        let pair = encrypt_json(&KEY, &Preferences { language: Some("ja".to_string()), ..Default::default() }).unwrap();

        assert_eq!(account_language(&account(Some(pair)), &KEY), None);
    }

    #[test]
    fn changing_the_language_keeps_preferences_from_newer_builds() {
        let saved: Preferences = serde_json::from_str(r#"{"language":"de","theme":"dark"}"#).unwrap();
        let pair = encrypt_json(&KEY, &saved).unwrap();

        let prefs = with_language(stored(&account(Some(pair)), &KEY), "fr".to_string());

        assert_eq!(serde_json::to_string(&prefs).unwrap(), r#"{"language":"fr","theme":"dark"}"#);
        assert_eq!(with_language(stored(&account(None), &KEY), "fr".to_string()).language.as_deref(), Some("fr"));
    }

    #[test]
    fn switching_a_group_off_and_on_keeps_the_rest() {
        let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
        let saved: Preferences = serde_json::from_str(r#"{"language":"de","theme":"dark"}"#).unwrap();
        let pair = encrypt_json(&KEY, &saved).unwrap();

        let off = with_counted(stored(&account(Some(pair)), &KEY), a, false, december());
        assert_eq!(off.uncounted_projects, vec![a]);
        assert_eq!(off.language.as_deref(), Some("de"));
        assert!(off.extra.contains_key("theme"));

        let pair = encrypt_json(&KEY, &with_counted(stored(&account(Some(encrypt_json(&KEY, &off).unwrap())), &KEY), b, false, december())).unwrap();
        let both = uncounted_projects(&account(Some(pair.clone())), &KEY);
        assert!(both.contains(&a) && both.contains(&b));

        let on = with_counted(stored(&account(Some(pair)), &KEY), a, true, december());
        assert_eq!(on.uncounted_projects, vec![b]);
    }

    fn december() -> Date {
        Date::parse_ymd("2026-12-10").unwrap()
    }

    fn month(ymd: &str) -> Date {
        Date::parse_ymd(ymd).unwrap()
    }

    fn reading(prefs: &Preferences) -> Uncounted {
        Uncounted { now: prefs.uncounted_projects.iter().copied().collect(), flips: prefs.uncounted_since.clone() }
    }

    #[test]
    fn a_switch_leaves_the_months_before_it_as_they_were() {
        let a = Uuid::new_v4();
        let off = with_counted(Preferences::default(), a, false, december());
        let off = reading(&off);
        assert!(off.counts_in(a, month("2026-11-30")), "November still counts");
        assert!(!off.counts_in(a, month("2026-12-01")));
        assert!(!off.counts_in(a, month("2027-03-01")));

        let on = with_counted(with_counted(Preferences::default(), a, false, december()), a, true, month("2027-02-14"));
        assert_eq!(on.uncounted_since.get(&a), Some(&vec!["2026-12".to_string(), "2027-02".to_string()]));
        let on = reading(&on);
        assert!(on.counts_in(a, month("2026-11-01")));
        assert!(!on.counts_in(a, month("2027-01-31")), "January stays off once the group is back on");
        assert!(on.counts_in(a, month("2027-02-01")));
    }

    #[test]
    fn a_switch_undone_in_its_month_leaves_nothing() {
        let a = Uuid::new_v4();
        let undone = with_counted(with_counted(Preferences::default(), a, false, december()), a, true, december());
        assert!(undone.uncounted_since.is_empty() && undone.uncounted_projects.is_empty());
        assert!(!serde_json::to_string(&undone).unwrap().contains("uncountedSince"));
    }

    /// Switched off before months were kept, or by an older build that flips the list alone.
    #[test]
    fn the_list_wins_from_the_last_kept_flip() {
        let a = Uuid::new_v4();
        let legacy = Preferences { uncounted_projects: vec![a], ..Default::default() };
        assert!(!reading(&legacy).counts_in(a, month("2020-01-01")), "off in every month, as before");
        let back = with_counted(legacy, a, true, december());
        let back = reading(&back);
        assert!(!back.counts_in(a, month("2026-11-01")));
        assert!(back.counts_in(a, month("2026-12-01")));

        let mut older_on = with_counted(Preferences::default(), a, false, december());
        older_on.uncounted_projects.clear();
        assert!(reading(&older_on).counts_in(a, month("2027-01-01")), "an older build switched it back on");
        let off_again = with_counted(older_on, a, false, month("2027-03-02"));
        assert_eq!(off_again.uncounted_since.get(&a), Some(&vec!["2027-03".to_string()]));
    }

    /// The same switch, pressed twice, writes once.
    #[test]
    fn a_switch_to_where_it_stands_changes_nothing() {
        let a = Uuid::new_v4();
        let off = with_counted(Preferences::default(), a, false, december());
        assert_eq!(with_counted(off.clone(), a, false, month("2027-02-01")), off);
    }

    /// Every group counts until switched off, so an account that never touched it writes nothing new.
    #[test]
    fn no_switched_off_group_writes_no_field() {
        let prefs = with_language(stored(&account(None), &KEY), "fr".to_string());
        assert_eq!(serde_json::to_string(&prefs).unwrap(), r#"{"language":"fr"}"#);
        assert!(uncounted_projects(&account(None), &KEY).is_empty());
    }

    /// Fields are added over time and old blobs must keep deserialising, or a preference added
    /// later would silently wipe the language of everyone who had not opened the new build.
    #[test]
    fn an_empty_blob_deserialises() {
        let pair = encrypt_json(&KEY, &serde_json::json!({})).unwrap();

        assert_eq!(account_language(&account(Some(pair)), &KEY), None);
    }

    mod adoption {
        use super::*;
        #[cfg(not(target_arch = "wasm32"))]
        use crate::common::test_fixtures::{make_project, make_user, test_key};
        #[cfg(not(target_arch = "wasm32"))]
        use crate::common::LocalStorageProject;
        #[cfg(not(target_arch = "wasm32"))]
        use shared::{ProjectPayload, User, UserPayload};

        #[cfg(not(target_arch = "wasm32"))]
        fn cached(kind: Option<&str>, users: Vec<User>, me: i32) -> LocalStorageProject {
            let k = test_key();
            let mut project = make_project(&k, Uuid::new_v4(), "Mes dépenses", "EUR");
            if let Some(kind) = kind {
                let mut payload: ProjectPayload = decrypt_json(&k, &project.payload).unwrap();
                payload.extra.insert("kind".into(), kind.into());
                project.payload = encrypt_json(&k, &payload).unwrap();
            }
            LocalStorageProject {
                project_id: project.id,
                user_id: Some(me),
                encryption_key: Some(crate::crypto::key_to_fragment(&k)),
                cached_project: Some(project),
                cached_users: Some(users),
                ..Default::default()
            }
        }

        #[cfg(not(target_arch = "wasm32"))]
        fn removed(id: i32) -> User {
            User {
                id,
                payload: encrypt_json(&test_key(), &UserPayload { name: "Bob".into(), removed: true, extra: Default::default() }).unwrap(),
                ..Default::default()
            }
        }

        #[cfg(not(target_arch = "wasm32"))]
        fn synced(account: &Account, projects: Vec<LocalStorageProject>) -> Option<Uuid> {
            use dioxus::dioxus_core::{ScopeId, VirtualDom};
            let mut dom = VirtualDom::new(|| rsx! {});
            dom.rebuild_in_place();
            crate::common::test_fixtures::with_data_dir("personal_sync", |_| {
                dom.in_scope(ScopeId::APP, || {
                    let ls = Signal::new(LocalStorageState { projects, ..Default::default() });
                    sync_personal_project(account, Some(&KEY), ls);
                    let id = ls.peek().personal_project;
                    id
                })
            })
        }

        /// Backlog 0.942: a co-member writes `kind: personal` and marks every other participant
        /// removed, themselves included, which any key holder can.
        #[cfg(not(target_arch = "wasm32"))]
        #[test]
        fn a_group_left_with_me_alone_by_a_co_member_is_not_adopted() {
            let k = test_key();
            let group = cached(Some("personal"), vec![make_user(&k, 1, "Me"), removed(2)], 1);

            assert_eq!(synced(&account(None), vec![group]), None);
        }

        #[cfg(not(target_arch = "wasm32"))]
        #[test]
        fn the_device_keeps_the_project_the_account_names() {
            let k = test_key();
            let group = cached(Some("personal"), vec![make_user(&k, 1, "Me"), removed(2)], 1);
            let id = Uuid::new_v4();
            let pair = encrypt_json(&KEY, &Preferences { personal_project: Some(id), ..Default::default() }).unwrap();

            assert_eq!(synced(&account(Some(pair)), vec![group]), Some(id));
        }

        #[cfg(not(target_arch = "wasm32"))]
        fn named(id: Uuid) -> EncryptedPair {
            encrypt_json(&KEY, &Preferences { personal_project: Some(id), ..Default::default() }).unwrap()
        }

        #[cfg(not(target_arch = "wasm32"))]
        fn after(run: impl FnOnce(Signal<LocalStorageState>)) -> Option<Uuid> {
            use dioxus::dioxus_core::{ScopeId, VirtualDom};
            let mut dom = VirtualDom::new(|| rsx! {});
            dom.rebuild_in_place();
            crate::common::test_fixtures::with_data_dir("personal_after", |_| {
                dom.in_scope(ScopeId::APP, || {
                    let ls = Signal::new(LocalStorageState::default());
                    run(ls);
                    let id = ls.peek().personal_project;
                    id
                })
            })
        }

        /// Backlog 37.143: read as none, it offered to create a second one over the first.
        #[cfg(not(target_arch = "wasm32"))]
        #[test]
        fn preferences_that_do_not_open_leave_the_held_project() {
            let id = Uuid::new_v4();
            let mut me = account(Some(named(id)));

            let held = after(|ls| {
                sync_personal_project(&me, Some(&KEY), ls);
                me.preferences = Some(encrypt_json(&[9; 32], &Preferences::default()).unwrap());
                sync_personal_project(&me, Some(&KEY), ls);
            });

            assert_eq!(held, Some(id));
        }

        #[cfg(not(target_arch = "wasm32"))]
        #[test]
        fn a_served_none_leaves_the_held_project_until_a_reset() {
            let id = Uuid::new_v4();
            let mut me = account(Some(named(id)));

            let held = after(|ls| {
                sync_personal_project(&me, Some(&KEY), ls);
                me.preferences = None;
                sync_personal_project(&me, Some(&KEY), ls);
            });
            assert_eq!(held, Some(id));

            me.preferences = Some(named(id));
            let reset = after(|ls| {
                sync_personal_project(&me, Some(&KEY), ls);
                me.preferences = None;
                me.membership_epoch += 1;
                sync_personal_project(&me, Some(&KEY), ls);
            });
            assert_eq!(reset, None);
        }

        /// Backlog 37.144: every sign-in goes through `remember`, before the account is shown.
        #[cfg(not(target_arch = "wasm32"))]
        #[test]
        fn a_sign_in_never_keeps_another_accounts_project() {
            let (alices, bobs) = (Uuid::new_v4(), Uuid::new_v4());
            let alice = account(Some(named(alices)));

            for (bob, expected) in [
                (account(Some(named(bobs))), Some(bobs)),
                (account(None), None),
                (account(Some(encrypt_json(&[9; 32], &Preferences::default()).unwrap())), None),
            ] {
                let held = after(|ls| {
                    sync_personal_project(&alice, Some(&KEY), ls);
                    crate::auth::account_key::remember(ls, &bob, &KEY);
                });
                assert_eq!(held, expected);
            }
        }

        #[test]
        fn the_accounts_choice_reads_back() {
            let id = Uuid::new_v4();
            let pair = encrypt_json(&KEY, &Preferences { personal_project: Some(id), ..Default::default() }).unwrap();

            assert_eq!(personal_named(&account(Some(pair.clone())), Some(&KEY)), PersonalNamed::Project(id));
            assert_eq!(personal_named(&account(None), Some(&KEY)), PersonalNamed::Nothing);
            assert_eq!(personal_named(&account(Some(pair.clone())), Some(&[9; 32])), PersonalNamed::Unreadable);
            assert_eq!(personal_named(&account(Some(pair)), None), PersonalNamed::Unreadable);
        }

        #[test]
        fn naming_one_keeps_the_one_another_device_named() {
            let (first, second) = (Uuid::new_v4(), Uuid::new_v4());

            assert_eq!(with_personal(Preferences { personal_project: Some(first), ..Default::default() }, second).personal_project, Some(first));
            assert_eq!(with_personal(Preferences::default(), second).personal_project, Some(second));
        }

        #[test]
        fn starting_again_unnames_only_the_project_that_is_gone() {
            let (gone, other) = (Uuid::new_v4(), Uuid::new_v4());
            let naming = |id| Preferences { personal_project: Some(id), language: Some("fr".into()), ..Default::default() };

            assert_eq!(without_personal(naming(gone), gone), Preferences { personal_project: None, ..naming(gone) });
            assert_eq!(without_personal(naming(other), gone), naming(other), "another device named one meanwhile");

            let mut state = LocalStorageState { personal_project: Some(gone), personal_project_owner: Some(other), ..Default::default() };
            forget_personal(&mut state, other);
            assert_eq!(state.personal_project, Some(gone));
            forget_personal(&mut state, gone);
            assert_eq!((state.personal_project, state.personal_project_owner), (None, None));
        }
    }
}
