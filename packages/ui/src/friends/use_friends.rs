use dioxus::prelude::*;
use crate::tid;
use shared::Account;
use uuid::Uuid;

use super::friends_service::{self, FriendRow, FriendsLists};
use super::friend_projects::{leading, Person, SharedProject};
use super::friends_store::FriendsStore;
use crate::common::{copy_text, error_message, haptic, share_message, use_switch_tab, DockTab, Flash, Haptic, LocalStorageState};

/// Set by email verification, which then opens the projects list as always: once the list's own
/// friends read answers, a waiting request (an invitation, typically) opens Amis instead.
pub static AFTER_VERIFICATION: GlobalSignal<bool> = Signal::global(|| false);

pub fn use_requests_after_verification(friends: Friends) {
    let switch = use_switch_tab();
    let mut flash = use_context::<Signal<Option<Flash>>>();
    use_effect(move || {
        if !AFTER_VERIFICATION() || !friends.answered() {
            return;
        }
        let waiting = friends.current().is_some_and(|lists| !lists.incoming.is_empty());
        *AFTER_VERIFICATION.write() = false;
        if waiting {
            flash.set(Some(Flash::ok(tid!("verify-email-request-waiting"))));
            switch.call(DockTab::Friends);
        }
    });
}

#[derive(Clone, PartialEq, Default)]
pub struct SharedProjects(std::rc::Rc<std::collections::BTreeMap<Person, Vec<SharedProject>>>);

impl SharedProjects {
    pub fn with(&self, person: Person) -> &[SharedProject] {
        self.0.get(&person).map(Vec::as_slice).unwrap_or_default()
    }

    /// The oldest one, for a row that has no name to show.
    pub fn clue(&self, person: Person) -> Option<&SharedProject> {
        leading(self.with(person))
    }
}

/// The app's friends list, a page's own form and every action on it. The page renders what this
/// holds and calls back into it; nothing on the page decides anything.
#[derive(Clone, Copy)]
pub struct Friends {
    store: FriendsStore,
    /// The read this page asked for when it opened: an older list may be shown until it answers.
    since: u64,
    pub email: Signal<String>,
    pub busy: Signal<bool>,
    pub error: Signal<Option<String>>,
    /// The address of the request just sent, offered "Let them know by message" until the next one.
    pub sent_to: Signal<Option<String>>,
    /// "Also email them an invitation", remembered on the device once changed.
    pub send_mail: Signal<bool>,
    /// For the request just sent, whether the box was ticked; `None` when the server mails nothing.
    pub sent_mail: Signal<Option<bool>>,
    auth_ctx: Signal<Option<Account>>,
    account_key: Signal<Option<[u8; 32]>>,
    flash: Signal<Option<Flash>>,
    ls_ctx: Signal<LocalStorageState>,
    owner: ScopeId,
}

/// One handle per `use_friends` call: two are the same when they hold the same signals.
impl PartialEq for Friends {
    fn eq(&self, other: &Self) -> bool {
        self.email == other.email
    }
}

/// `reuse`: the first load takes a list checked within `recent::REUSE_MS` (the projects list, backlog
/// 0.850); every reload reads it again.
pub fn use_friends(reuse: bool) -> Friends {
    let auth_ctx = use_context::<Signal<Option<Account>>>();
    let account_key = use_context::<Signal<Option<[u8; 32]>>>();
    let flash = use_context::<Signal<Option<Flash>>>();
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let store = use_context::<FriendsStore>();
    let since = use_hook(|| store.next_read());
    let email = use_signal(String::new);
    let busy = use_signal(|| false);
    let error = use_signal(|| None);
    let sent_to = use_signal(|| None);
    let send_mail = use_signal(|| !ls_ctx.peek().invite_mail_off);
    let sent_mail = use_signal(|| None);

    // Not `auth_ctx()`: every write to the account (a preference saved, a refill) would reload the
    // lists. The keypair is all `load` reads from it.
    let identity = use_memo(move || auth_ctx.read().as_ref().map(|a| (a.id, a.public_key.clone(), a.private_key.clone())));
    let first_run = use_hook(|| std::rc::Rc::new(std::cell::Cell::new(true)));
    use_effect(move || {
        let _ = identity();
        let _ = account_key();
        store.ask(first_run.replace(false) && reuse);
    });

    crate::common::returned::use_returned(crate::common::returned::LISTS_STALE_MS, move || store.ask(false));

    // What the last account typed or was told must not greet the next one.
    let mut drafts = (email, error, sent_to, sent_mail);
    use_effect(move || {
        let _ = identity();
        drafts.0.set(String::new());
        drafts.1.set(None);
        drafts.2.set(None);
        drafts.3.set(None);
    });

    let owner = dioxus::core::current_scope_id();
    Friends { store, since, email, busy, error, sent_to, send_mail, sent_mail, auth_ctx, account_key, flash, ls_ctx, owner }
}

impl Friends {
    /// The lists, only if they were loaded for the account signed in now.
    pub fn current(&self) -> Option<FriendsLists> {
        let account = self.auth_ctx.read().as_ref().map(|a| a.id)?;
        self.store.lists_of(account)
    }

    /// Whether a read asked since this page opened has answered for the account signed in now.
    pub fn answered(&self) -> bool {
        let account = self.auth_ctx.read().as_ref().map(|a| a.id);
        account.is_some() && self.store.answered(self.since, account)
    }

    pub fn load_error(&self) -> Option<String> {
        self.answered().then(|| self.store.error()).flatten()
    }

    /// The projects shared with each friend and each person asking, for the account signed in now.
    pub fn shared_projects(&self) -> SharedProjects {
        let account = self.auth_ctx.read().as_ref().map(|a| a.id);
        account.map(|a| SharedProjects(self.store.shared_projects(a))).unwrap_or_default()
    }

    /// The name and address a request shows of the user, once the name opens on this device.
    pub fn own_identity(&self) -> Option<(String, String)> {
        let (account, key) = (self.auth_ctx.read(), (self.account_key)()?);
        let account = account.as_ref()?;
        Some((crate::crypto::decrypt_json::<String>(&key, &account.display_name).ok()?, account.email.clone()))
    }

    pub fn reload(self) {
        self.store.ask(false);
    }

    /// Spawned in the scope that called `use_friends`, not the caller's: a sheet or row that starts
    /// a request may unmount before it ends, and its task must not die with it and leave `busy` set.
    fn run(mut self, fut: impl std::future::Future<Output = Result<(), ServerFnError>> + 'static, done: Option<String>) {
        dioxus::core::Runtime::current().in_scope(self.owner, || spawn(async move {
            self.busy.set(true);
            self.error.set(None);
            match fut.await {
                Ok(()) => {
                    if let Some(msg) = done {
                        self.flash.set(Some(Flash::ok(msg)));
                    }
                    self.reload();
                }
                Err(e) => self.error.set(Some(error_message(&e))),
            }
            self.busy.set(false);
        }));
    }

    pub fn add_by_email(mut self) {
        let email = (self.email)().trim().to_string();
        if email.is_empty() || *self.busy.peek() {
            return;
        }
        let Some(key) = (self.account_key)() else {
            self.error.set(Some(tid!("friends-no-account-key")));
            return;
        };
        let invite_mail = self.current().is_some_and(|lists| lists.invite_mail);
        let send_mail = invite_mail && (self.send_mail)();
        let lang = crate::i18n::current_lang();
        self.sent_to.set(None);
        let (mut field, mut sent_to, mut sent_mail) = (self.email, self.sent_to, self.sent_mail);
        self.run(
            async move {
                friends_service::add_by_email(&email, &key, send_mail, lang).await?;
                field.set(String::new());
                sent_mail.set(invite_mail.then_some(send_mail));
                sent_to.set(Some(email));
                Ok(())
            },
            None,
        );
    }

    pub fn set_send_mail(mut self, on: bool) {
        self.send_mail.set(on);
        crate::common::update_ls_if_changed(self.ls_ctx, |state| state.invite_mail_off = !on);
    }

    /// Back to the empty form in the same sheet, the checkbox as it was.
    pub fn add_another(mut self) {
        haptic(Haptic::Light);
        self.sent_to.set(None);
        self.sent_mail.set(None);
    }

    /// Hands the user's own messaging app a note to the address: the site and the address to sign
    /// up with, never a project link. Offered whether or not the address has an account.
    pub fn notify(self, email: String) {
        haptic(Haptic::Light);
        let text = friends_service::plain_message(&tid!("friends-notify-message", email: email));
        let copied = tid!("friends-notify-copied");
        let failed = tid!("friends-notify-copy-failed");
        let (mut flash, mut error) = (self.flash, self.error);
        spawn(async move {
            if share_message(&text).await {
                return;
            }
            if copy_text(&text).await {
                flash.set(Some(Flash::ok(copied)));
            } else {
                error.set(Some(failed));
            }
        });
    }

    pub fn accept(self, id: Uuid) {
        self.run(friends_service::accept(self.ls_ctx, id), None);
    }

    pub fn decline_or_withdraw(self, id: Uuid) {
        self.run(friends_service::decline_or_withdraw(id), None);
    }

    /// "The code matches": the friend read out the code shown, so its new key is pinned.
    pub fn trust_new_key(mut self, row: FriendRow) {
        if row.kem_only_change() {
            return;
        }
        let Some(key) = row.new_key else { return };
        super::vouch(self.ls_ctx, [row.id]);
        crate::common::update_ls_if_changed(self.ls_ctx, |state| friends_service::trust_key(state, row.account_id, &key, row.new_kem_key.as_deref(), row.new_identity_key.as_deref()));
        self.flash.set(Some(Flash::ok(tid!("friends-code-trusted"))));
        crate::badges::award(crate::badges::CODE_VERIFIE);
        self.reload();
    }

    /// The opt-in Verified mark, after comparing the code: it reaches every device with the record,
    /// written at the next load. False when the pin no longer holds the key `row` showed.
    pub fn set_verified(mut self, row: FriendRow, verified: bool) -> bool {
        let mut marked = false;
        crate::common::update_ls_if_changed(self.ls_ctx, |state| marked = friends_service::mark_row(state, &row, verified));
        haptic(if marked { Haptic::Light } else { Haptic::Error });
        if marked && verified {
            super::vouch(self.ls_ctx, [row.id]);
        }
        if !marked {
            self.flash.set(Some(Flash::err(tid!("friends-code-changed-row"))));
        }
        self.reload();
        marked
    }

    pub fn remove(self, row: FriendRow) {
        self.run(friends_service::remove(self.ls_ctx, row.id, row.account_id), None);
    }
}
