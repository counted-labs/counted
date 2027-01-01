use dioxus::prelude::*;
use shared::{Account, ProjectPeople};
use uuid::Uuid;

use super::friend_projects::{asked_projects, shared_projects, Person, SharedProject};
use super::friends_service::{self, FriendsLists};
use super::name_exchange;
use std::collections::BTreeMap;
use std::rc::Rc;
use crate::common::{error_message, LocalStorageState};

/// What the last reads of the friends list left, for every page that shows part of it.
#[derive(Debug, Clone, PartialEq, Default)]
struct Held {
    lists: Option<FriendsLists>,
    error: Option<String>,
    /// The last read answered, and the account it was made for.
    answered: u64,
    account: Option<Uuid>,
}

impl Held {
    /// A failed read keeps the last lists of the same account: a changed friend code already shown
    /// is never taken back by an error.
    fn land(&mut self, read: u64, account: Option<Uuid>, result: Result<Option<FriendsLists>, String>) {
        self.keep_only(account);
        self.answered = read;
        self.account = account;
        match result {
            Ok(lists) => {
                self.lists = lists;
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
    }

    /// Addresses and labels of an account that left are not kept. Returns whether anything went.
    fn keep_only(&mut self, account: Option<Uuid>) -> bool {
        if self.account == account {
            return false;
        }
        let held = self.lists.take().is_some();
        self.error.take().is_some() || held
    }
}

#[derive(Clone, Copy, PartialEq, Default)]
struct Asked {
    read: u64,
    reuse: bool,
}

type SharedByPerson = Rc<BTreeMap<Person, Vec<SharedProject>>>;

/// How long a list never shown yet waits for its projects, so that rows seldom grow after.
const FIRST_WAIT_MS: u32 = 600;

/// One friends list for the whole app, held by `AppLayout`, which never remounts. It reads only when
/// a page asks: a project opened from its link sends no friends read.
#[derive(Clone, Copy, PartialEq)]
pub struct FriendsStore {
    held: Signal<Held>,
    /// Who the last read found in which project, and the account it was made for.
    people: Signal<Option<(Uuid, Vec<ProjectPeople>)>>,
    shared: Memo<SharedByPerson>,
    asked: Signal<Asked>,
}

pub fn use_friends_store() -> FriendsStore {
    let auth_ctx = use_context::<Signal<Option<Account>>>();
    let account_key = use_context::<Signal<Option<[u8; 32]>>>();
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let mut held = use_signal(Held::default);
    let mut people = use_signal(|| None::<(Uuid, Vec<ProjectPeople>)>);
    let shared = use_memo(move || match &*people.read() {
        Some((account, answer)) => Rc::new(shared_projects(&ls_ctx.read(), *account, answer)),
        None => SharedByPerson::default(),
    });
    let asked = use_signal(Asked::default);

    use_resource(move || {
        let Asked { read, reuse } = asked();
        async move {
            if read == 0 {
                return;
            }
            let account = auth_ctx.peek().clone();
            let asked_for = account.as_ref().map(|a| a.id);
            let result = match account {
                None => Ok(None),
                Some(account) => {
                    let raw_ok = ls_ctx.peek().raw_wraps_ok(account.id);
                    let key = *account_key.peek();
                    friends_service::load(ls_ctx, key, account, raw_ok, reuse).await.map(Some)
                }
            };
            if auth_ctx.peek().as_ref().map(|a| a.id) != asked_for {
                return;
            }
            if result.as_ref().is_ok_and(|l| l.as_ref().is_some_and(|(l, _)| !l.friends.is_empty())) {
                crate::badges::award(crate::badges::PREMIER_AMI);
            }
            let anyone = result.as_ref().ok().and_then(|l| l.as_ref()).is_some_and(|(l, _)| !l.friends.is_empty() || !l.incoming.is_empty());
            let first = held.peek().lists.is_none();
            let mut lookup = std::pin::pin!(async {
                let account = asked_for.filter(|_| anyone)?;
                let asked = asked_projects(&ls_ctx.peek(), account);
                let found = friends_service::people_in_projects(asked, account, reuse).await.ok()?;
                Some((account, found))
            });
            let early = if first { crate::common::within(FIRST_WAIT_MS, lookup.as_mut()).await } else { None };
            let (lists, due) = match result {
                Ok(Some((lists, due))) => (Ok(Some(lists)), due),
                Ok(None) => (Ok(None), None),
                Err(e) => (Err(error_message(&e)), None),
            };
            if auth_ctx.peek().as_ref().map(|a| a.id) != asked_for {
                return;
            }
            if let Some(Some(found)) = &early {
                people.set(Some(found.clone()));
            }
            held.write().land(read, asked_for, lists);
            if let Some(due) = due {
                name_exchange::send(ls_ctx, due).await;
            }
            let late = match early {
                Some(_) => None,
                None => lookup.await,
            };
            if let Some(found) = late.filter(|(account, _)| auth_ctx.peek().as_ref().map(|a| a.id) == Some(*account)) {
                people.set(Some(found));
            }
        }
    });

    let signed_in = use_memo(move || auth_ctx.read().as_ref().map(|a| a.id));
    use_effect(move || {
        let account = signed_in();
        let mut kept = held.peek().clone();
        if kept.keep_only(account) {
            held.set(kept);
        }
        if people.peek().as_ref().is_some_and(|(a, _)| Some(*a) != account) {
            people.set(None);
        }
    });

    FriendsStore { held, people, shared, asked }
}

impl FriendsStore {
    /// `reuse` takes a list checked within `recent::REUSE_MS` (backlog 0.850).
    pub fn ask(mut self, reuse: bool) {
        let read = self.next_read();
        self.asked.set(Asked { read, reuse });
    }

    pub fn next_read(&self) -> u64 {
        self.asked.peek().read + 1
    }

    /// Whether the read `since`, or a later one, has answered for `account`.
    pub fn answered(&self, since: u64, account: Option<Uuid>) -> bool {
        let held = self.held.read();
        held.answered >= since && held.account == account
    }

    pub fn lists_of(&self, account: Uuid) -> Option<FriendsLists> {
        self.held.read().lists.clone().filter(|l| l.account_id == Some(account))
    }

    /// The name the friend with this address chose, for a place that holds the address alone.
    pub fn name_of(&self, account: Uuid, email: &str) -> Option<String> {
        self.lists_of(account)?.friends.iter().find(|f| f.email == email)?.name.clone()
    }

    pub fn shared_projects(&self, account: Uuid) -> SharedByPerson {
        match self.people.read().as_ref() {
            Some((of, _)) if *of == account => self.shared.read().clone(),
            _ => SharedByPerson::default(),
        }
    }

    /// Requests received and friends whose code changed. A failed read keeps the last count.
    pub fn waiting(&self, account: Uuid) -> (usize, usize) {
        self.lists_of(account).map(|l| (l.incoming.len(), l.changed_count())).unwrap_or_default()
    }

    pub fn error(&self) -> Option<String> {
        self.held.read().error.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lists(account: Uuid) -> FriendsLists {
        FriendsLists { account_id: Some(account), ..Default::default() }
    }

    #[test]
    fn a_failed_read_keeps_the_last_lists_of_the_account() {
        let me = Uuid::new_v4();
        let mut held = Held::default();
        held.land(1, Some(me), Ok(Some(lists(me))));
        held.land(2, Some(me), Err("offline".into()));
        assert_eq!((held.lists.clone(), held.error.as_deref(), held.answered), (Some(lists(me)), Some("offline"), 2));

        held.land(3, Some(me), Ok(Some(lists(me))));
        assert_eq!(held.error, None);
    }

    #[test]
    fn a_failed_first_read_of_another_account_shows_nothing_of_the_one_before() {
        let (alice, bob) = (Uuid::new_v4(), Uuid::new_v4());
        let mut held = Held::default();
        held.land(1, Some(alice), Ok(Some(lists(alice))));
        held.land(2, Some(bob), Err("offline".into()));
        assert_eq!((held.lists, held.error.as_deref()), (None, Some("offline")));
    }

    #[test]
    fn signing_out_drops_the_lists_and_the_error() {
        let me = Uuid::new_v4();
        let mut held = Held::default();
        held.land(1, Some(me), Ok(Some(lists(me))));
        held.land(2, Some(me), Err("offline".into()));
        assert!(!held.keep_only(Some(me)));
        assert!(held.lists.is_some());
        assert!(held.keep_only(None));
        assert_eq!((held.lists, held.error), (None, None));
    }

    #[test]
    fn a_list_kept_from_another_page_is_not_an_answer_to_this_one() {
        use dioxus::dioxus_core::{ScopeId, VirtualDom};
        let me = Uuid::new_v4();
        let mut dom = VirtualDom::new(|| rsx! {});
        dom.rebuild_in_place();
        dom.in_scope(ScopeId::APP, || {
            let mut store = FriendsStore { held: Signal::new(Held::default()), people: Signal::new(None), shared: Memo::new(SharedByPerson::default), asked: Signal::new(Asked::default()) };
            store.ask(false);
            store.held.write().land(1, Some(me), Ok(Some(lists(me))));

            let since = store.next_read();
            store.ask(false);
            assert!(store.lists_of(me).is_some(), "shown at once");
            assert!(!store.answered(since, Some(me)));

            store.held.write().land(since, Some(me), Ok(Some(lists(me))));
            assert!(store.answered(since, Some(me)));
            assert!(!store.answered(since, Some(Uuid::new_v4())));
        });
    }
}
