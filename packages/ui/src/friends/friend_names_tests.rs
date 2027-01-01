use super::friend_names::{open_friend_name, open_request_name, seal_friend_name, seal_request_name};
use super::friend_pins::{self, FriendPins};
use super::friend_projects::{asked_projects, leading, shared_projects, Person, SharedProject};
use super::friends_service::{check_served, show_names, to_lists, FriendRow, OwnKeys};
use super::name_exchange::{due, prune};
use super::person::{clue_text, PersonAvatar, PersonText, SharedProjectsList};
use crate::common::test_dom::texts;
use crate::common::{LocalStorageProject, LocalStorageState};
use crate::crypto::{encrypt_padded_json, generate_key, key_to_fragment};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use dioxus::dioxus_core::VirtualDom;
use dioxus::prelude::*;
use shared::time::DateTime;
use shared::{Account, EncryptedPair, Friend, FriendsView, IncomingFriendRequest, OutgoingFriendRequest, ProjectPeople, ProjectPerson, RequestName};
use uuid::Uuid;

const NOW: i64 = 1_800_000_000_000;

struct Someone {
    account: Account,
    master: [u8; 32],
    own: OwnKeys,
}

fn someone(name: &str) -> Someone {
    let (master, x25519, kem_seed) = (generate_key(), generate_key(), crate::hybrid::generate_kem_seed());
    let own = OwnKeys { x25519, kem_seed, x25519_public: crate::crypto::public_key_of(&x25519), kem_public: crate::hybrid::kem_public_key(&kem_seed) };
    let account = Account {
        id: Uuid::new_v4(),
        email: format!("{}@x.io", name.to_lowercase()),
        display_name: encrypt_padded_json(&master, &name.to_string()).unwrap(),
        ..Default::default()
    };
    Someone { account, master, own }
}

fn label(of: &Someone, text: &str) -> EncryptedPair {
    encrypt_padded_json(&of.master, &text.to_string()).unwrap()
}

/// `them` as the server serves them to a friend.
fn served(them: &Someone) -> Friend {
    Friend {
        id: Uuid::new_v4(),
        account_id: them.account.id,
        email: them.account.email.clone(),
        public_key: Some(them.own.x25519_public.clone()),
        kem_public_key: Some(them.own.kem_public.clone()),
        owes_name: true,
        ..Default::default()
    }
}

fn view(friends: Vec<Friend>) -> FriendsView {
    FriendsView { friends, request_keys_left: Some(5), ..Default::default() }
}

/// One friends read of `me`'s device.
fn read(state: &mut LocalStorageState, me: &Someone, view: &mut FriendsView) -> Vec<Uuid> {
    let changed = check_served(state, Some((me.account.id, me.master)), view);
    prune(state, view);
    changed
}

fn named(state: &LocalStorageState, me: &Someone, view: &FriendsView, changed: &[Uuid]) -> Vec<Uuid> {
    let due = due(view, changed, &me.own, &me.account, &me.master, state, NOW).unwrap();
    assert!(due.friends.iter().all(|f| f.amk_account == Some(me.account.id)));
    due.friends.iter().flat_map(|f| f.names.iter().map(|n| n.id)).collect()
}

/// Only a friend the user asked, accepted, compared or invited is named: one the server made up is
/// pinned like any other, so the pin alone never counts.
#[test]
fn a_friend_the_server_made_up_never_gets_the_name() {
    let (me, karim, invented) = (someone("Ines"), someone("Karim"), someone("Karim"));
    let mut state = LocalStorageState::default();
    read(&mut state, &me, &mut view(vec![]));

    let (friend, fake) = (served(&karim), served(&invented));
    let mut list = view(vec![friend.clone(), fake.clone()]);
    let changed = read(&mut state, &me, &mut list);
    assert!(state.friend_keys.contains_key(&fake.account_id), "pinned");
    assert!(named(&state, &me, &list, &changed).is_empty(), "nobody was chosen yet");

    state.friends_vouched.insert(friend.id);
    let mut list = view(vec![friend.clone(), fake]);
    let changed = read(&mut state, &me, &mut list);
    assert_eq!(named(&state, &me, &list, &changed), vec![friend.id]);
    assert!(state.friends_vouched.is_empty(), "the friend record holds it now");
}

#[test]
fn a_label_the_user_wrote_counts_only_on_the_friend_it_names() {
    let (me, karim, invented) = (someone("Ines"), someone("Karim"), someone("Zoe"));
    let mut state = LocalStorageState::default();
    read(&mut state, &me, &mut view(vec![]));
    let with = |them: &Someone, label: EncryptedPair| Friend { label: Some(label), ..served(them) };
    let mut named_after = |friends: Vec<Friend>| {
        let mut list = view(friends);
        let changed = read(&mut state, &me, &mut list);
        named(&state, &me, &list, &changed)
    };

    let asked = with(&karim, label(&me, &karim.account.email.to_uppercase()));
    assert_eq!(named_after(vec![asked.clone()]), vec![asked.id]);
    assert!(named_after(vec![with(&invented, asked.label.clone().unwrap())]).is_empty(), "moved to another address");
    assert!(named_after(vec![with(&karim, label(&invented, &karim.account.email))]).is_empty(), "not under the account key");

    let from_project = with(&karim, label(&me, "Papa"));
    assert_eq!(named_after(vec![from_project.clone()]), vec![from_project.id]);
    let copied = with(&invented, from_project.label.clone().unwrap());
    assert!(named_after(vec![from_project, copied]).is_empty(), "one label on two rows says nothing of either");
}

/// Backlogs 2.7, 0.1048: a record the held key cannot open is written over as absent and has no mark
/// either. It names nobody, keeps who the user chose, and the friends of the record written over it
/// are not taken for those of an older version.
#[test]
fn a_record_that_does_not_open_names_nobody_and_keeps_who_was_chosen() {
    let (me, karim, invented) = (someone("Ines"), someone("Karim"), someone("Zoe"));
    let (friend, fake) = (served(&karim), served(&invented));
    let foreign = friend_pins::seal(&generate_key(), me.account.id, &FriendPins::default()).unwrap();
    for used_before in [false, true] {
        let mut state = LocalStorageState::default();
        if used_before {
            read(&mut state, &me, &mut view(vec![friend.clone(), fake.clone()]));
        }
        state.friends_vouched.insert(friend.id);
        let mut list = FriendsView { pins: Some(foreign.clone()), ..view(vec![friend.clone(), fake.clone()]) };
        let changed = read(&mut state, &me, &mut list);
        assert!(named(&state, &me, &list, &changed).is_empty(), "used before: {used_before}");
        assert!(state.friends_vouched.contains(&friend.id), "kept for a list whose record opens");

        let over = friend_pins::compose(&state, me.account.id, &FriendPins::default());
        let stored = friend_pins::seal(&me.master, me.account.id, &over).unwrap();
        let mut list = FriendsView { pins: Some(stored), ..view(vec![friend.clone(), fake.clone()]) };
        let changed = read(&mut state, &me, &mut list);
        assert_eq!(named(&state, &me, &list, &changed), vec![friend.id], "used before: {used_before}");
    }
}

/// D2: friends from before the mark are named on their own, those pinned after it are not, and
/// another device learns both from the record.
#[test]
fn friends_of_an_older_record_are_named_once_and_on_every_device() {
    let (me, old, invented) = (someone("Ines"), someone("Karim"), someone("Zoe"));
    let mut phone = LocalStorageState::default();
    let before = {
        let mut pins = FriendPins::default();
        let hash = |k: &[u8]| Some(friend_pins::key_hash(k));
        pins.friends.insert(old.account.id, friend_pins::FriendPin { gen: 1, x25519: hash(&old.own.x25519_public), kem: hash(&old.own.kem_public), ..Default::default() });
        friend_pins::seal(&me.master, me.account.id, &pins).unwrap()
    };
    let (friend, fake) = (served(&old), served(&invented));
    let mut list = FriendsView { pins: Some(before.clone()), ..view(vec![friend.clone(), fake.clone()]) };
    let changed = read(&mut phone, &me, &mut list);
    assert_eq!(named(&phone, &me, &list, &changed), vec![friend.id]);

    let remote = friend_pins::open(&me.master, me.account.id, Some(&before)).unwrap();
    let written = friend_pins::compose(&phone, me.account.id, &remote);
    assert!(written.marked);
    let stored = friend_pins::seal(&me.master, me.account.id, &written).unwrap();
    let mut laptop = LocalStorageState::default();
    let mut list = FriendsView { pins: Some(stored), ..view(vec![friend.clone(), fake]) };
    let changed = read(&mut laptop, &me, &mut list);
    assert_eq!(named(&laptop, &me, &list, &changed), vec![friend.id]);
}

#[test]
fn a_friend_whose_code_changed_waits_and_keeps_the_name_they_sent() {
    let (me, karim) = (someone("Ines"), someone("Karim"));
    let mut state = LocalStorageState::default();
    let friend = served(&karim);
    state.friends_vouched.insert(friend.id);
    read(&mut state, &me, &mut view(vec![friend.clone()]));

    let sealed = seal_friend_name(&karim.own, karim.account.id, &Friend { id: friend.id, ..served(&me) }, "Karim Benali").unwrap();
    let moved = Friend { public_key: Some(someone("X").own.x25519_public), name: Some(sealed.sealed), ..friend };
    let mut list = view(vec![moved]);
    let changed = read(&mut state, &me, &mut list);
    assert_eq!(changed, vec![karim.account.id]);
    assert!(named(&state, &me, &list, &changed).is_empty());
    let mut lists = to_lists(&list, &changed, Some(&me.master), None, true);
    show_names(&mut lists, &list, &me.own, me.account.id, &state);
    assert_eq!(lists.friends[0].name.as_deref(), Some("Karim Benali"));
}

#[test]
fn a_request_carries_the_name_until_the_friends_own_arrives_and_never_on_a_verified_friend() {
    let (me, karim) = (someone("Ines"), someone("Karim"));
    let friend = served(&karim);
    let key = super::friend_names::request_key(&me.own, me.account.id, Uuid::new_v4());
    let sealed = seal_request_name("Karim du Lycée", friend.id, &key).unwrap();
    let request_name = RequestName { key_id: sealed.key_id, sealed: sealed.sealed };
    let mut state = LocalStorageState::default();
    state.friend_keys.insert(friend.account_id, URL_SAFE_NO_PAD.encode(&karim.own.x25519_public));

    let shown = |friend: Friend, verified: bool| {
        let list = view(vec![friend]);
        let mut lists = to_lists(&list, &[], Some(&me.master), None, true);
        lists.friends[0].verified = verified;
        show_names(&mut lists, &list, &me.own, me.account.id, &state);
        lists.friends[0].name.clone()
    };
    let asked = Friend { request_name: Some(request_name), ..friend.clone() };
    assert_eq!(shown(asked.clone(), false).as_deref(), Some("Karim du Lycée"));
    assert_eq!(shown(asked.clone(), true), None, "unsigned, so anyone's word");
    let own = seal_friend_name(&karim.own, karim.account.id, &Friend { id: friend.id, ..served(&me) }, "Karim Benali").unwrap();
    assert_eq!(shown(Friend { name: Some(own.sealed), ..asked }, true).as_deref(), Some("Karim Benali"));
}

/// From a request sent to a name read, through what each device owes at its friends read.
#[test]
fn a_request_sent_is_named_and_one_without_a_name_gets_a_key_of_its_own() {
    let (ines, karim) = (someone("Ines"), someone("Karim"));
    let request = Uuid::new_v4();
    let incoming = IncomingFriendRequest { id: request, requester_email: karim.account.email.clone(), created_at: DateTime::default(), name: None, key_waiting: false };
    let received = FriendsView { incoming: vec![incoming.clone()], request_keys_left: Some(2), ..Default::default() };
    let state = LocalStorageState::default();
    let left = due(&received, &[], &ines.own, &ines.account, &ines.master, &state, NOW).unwrap().keys.unwrap();
    assert_eq!((left.stock.len(), left.bound.len(), left.bound[0].request_id), (3, 1, request));

    let sealed = seal_request_name("Karim", request, &left.bound[0].key).unwrap();
    let name = RequestName { key_id: sealed.key_id, sealed: sealed.sealed };
    assert_eq!(open_request_name(&ines.own, ines.account.id, request, &name).as_deref(), Some("Karim"));
    let keys_for = |incoming: IncomingFriendRequest| {
        let list = FriendsView { incoming: vec![incoming], request_keys_left: Some(5), ..Default::default() };
        due(&list, &[], &ines.own, &ines.account, &ines.master, &state, NOW).unwrap().keys
    };
    assert_eq!(keys_for(IncomingFriendRequest { name: Some(name.clone()), ..incoming.clone() }), None, "it opens");
    assert_eq!(keys_for(IncomingFriendRequest { key_waiting: true, ..incoming.clone() }), None, "one waits already");
    assert!(keys_for(IncomingFriendRequest { id: Uuid::new_v4(), name: Some(name), ..incoming }).is_some(), "a name moved to another request does not open");
}

#[test]
fn a_sent_request_is_named_once_an_hour_and_only_if_the_user_wrote_it() {
    let (me, other) = (someone("Ines"), someone("Karim"));
    let out = |label: EncryptedPair| OutgoingFriendRequest { id: Uuid::new_v4(), label, created_at: DateTime::default() };
    let (mine, forged) = (out(label(&me, "karim@x.io")), out(label(&other, "ines@x.io")));
    let list = FriendsView { outgoing: vec![mine.clone(), forged], request_keys_left: Some(5), ..Default::default() };
    let mut state = LocalStorageState::default();
    let asks = |state: &LocalStorageState, now| due(&list, &[], &me.own, &me.account, &me.master, state, now).unwrap().requests;
    assert_eq!(asks(&state, NOW), vec![mine.id]);
    state.names_asked.insert(mine.id, NOW);
    assert!(asks(&state, NOW + 3_599_999).is_empty());
    assert_eq!(asks(&state, NOW + 3_600_000), vec![mine.id]);
    assert_eq!(asks(&state, NOW - 1), vec![mine.id], "a clock set back never silences it");
    state.names_asked.insert(Uuid::new_v4(), NOW);
    prune(&mut state, &list);
    assert_eq!(state.names_asked.len(), 1);
}

#[test]
fn nothing_goes_to_a_server_that_knows_nothing_of_names() {
    let (me, karim) = (someone("Ines"), someone("Karim"));
    let list = FriendsView { request_keys_left: None, ..view(vec![Friend { label: Some(label(&me, "karim@x.io")), ..served(&karim) }]) };
    assert_eq!(due(&list, &[], &me.own, &me.account, &me.master, &LocalStorageState::default(), NOW), None);
}

#[test]
fn a_friend_name_is_read_by_that_friend_alone() {
    let (me, karim, zoe) = (someone("Ines"), someone("Karim"), someone("Zoe"));
    let friend = served(&karim);
    let sealed = seal_friend_name(&me.own, me.account.id, &friend, "Ines").unwrap();
    let received = Friend { id: friend.id, name: Some(sealed.sealed), ..served(&me) };
    let pin = URL_SAFE_NO_PAD.encode(&me.own.x25519_public);
    assert_eq!(open_friend_name(&karim.own, karim.account.id, &received, &pin).as_deref(), Some("Ines"));
    assert_eq!(open_friend_name(&zoe.own, zoe.account.id, &received, &pin), None);
}

fn project(account: Uuid, name: &str, day: i64, participants: &[(i32, &str, bool)]) -> LocalStorageProject {
    let key = generate_key();
    let dto = shared::ProjectDto {
        payload: crate::crypto::encrypt_json(&key, &serde_json::json!({ "name": name, "description": null, "currency": "EUR" })).unwrap(),
        created_at: DateTime::from_unix_millis(day * 86_400_000).unwrap(),
        ..blank_project()
    };
    let users = participants
        .iter()
        .map(|(id, name, removed)| shared::User {
            id: *id,
            payload: crate::crypto::encrypt_json(&key, &serde_json::json!({ "name": name, "removed": removed })).unwrap(),
            ..blank_user()
        })
        .collect();
    LocalStorageProject {
        project_id: dto.id,
        encryption_key: Some(key_to_fragment(&key)),
        cached_project: Some(dto),
        cached_users: Some(users),
        synced_account: Some(account),
        ..Default::default()
    }
}

fn blank_project() -> shared::ProjectDto {
    serde_json::from_value(serde_json::json!({ "id": Uuid::new_v4(), "payload": { "ct": "", "iv": "" }, "status": "ongoing", "createdAt": "2026-01-01T00:00:00" })).unwrap()
}

fn blank_user() -> shared::User {
    serde_json::from_value(serde_json::json!({ "id": 0, "payload": { "ct": "", "iv": "" }, "createdAt": null })).unwrap()
}

fn person(account: Uuid, user_id: i32) -> ProjectPerson {
    ProjectPerson { user_id: Some(user_id), claim_tag: None, account_id: Some(account), request_id: None }
}

#[test]
fn a_shared_project_names_someone_only_when_the_answer_and_the_roster_agree() {
    let (me, karim, zoe, asking) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let roster: &[(i32, &str, bool)] = &[(1, "Karim", false), (2, "Zoé", false), (3, "Parti", true), (4, "ok@x.io", false)];
    let entry = project(me, "Lyon", 1, roster);
    let id = entry.project_id;
    let found = |entry: LocalStorageProject, people: Vec<ProjectPerson>| {
        let state = LocalStorageState { projects: vec![entry], ..Default::default() };
        shared_projects(&state, me, &[ProjectPeople { project_id: id, people }])
    };
    let clue = |entry: &LocalStorageProject, people, who| found(entry.clone(), people).get(&who).and_then(|s| leading(s)).map(clue_text);

    let k = Person::Friend(karim);
    assert_eq!(clue(&entry, vec![person(karim, 1), person(zoe, 2)], k).as_deref(), Some("Karim · Lyon"));
    let request = ProjectPerson { account_id: None, request_id: Some(asking), ..person(karim, 1) };
    assert_eq!(clue(&entry, vec![request], Person::Asking(asking)).as_deref(), Some("Karim · Lyon"));

    assert_eq!(clue(&entry, vec![person(karim, 1), person(karim, 2)], k), None, "one account on two participants");
    assert_eq!(clue(&entry, vec![person(karim, 1), person(zoe, 1)], k), None, "one participant for two accounts");
    assert_eq!(clue(&entry, vec![person(karim, 3)], k), None, "removed");
    assert_eq!(clue(&entry, vec![person(karim, 9)], k), None, "unknown");
    assert_eq!(clue(&entry, vec![person(karim, 4)], k), None, "a name that passes for an address");
    assert_eq!(clue(&LocalStorageProject { key_rotated: true, ..entry.clone() }, vec![person(karim, 1)], k), None);
    assert_eq!(clue(&LocalStorageProject { fault_since: Some(1), ..entry.clone() }, vec![person(karim, 1)], k), None);
    assert_eq!(clue(&LocalStorageProject { synced_account: None, ..entry }, vec![person(karim, 1)], k), None, "not held with the account");
}

#[test]
fn the_oldest_shared_project_leads_and_only_the_accounts_projects_are_asked_about() {
    let (me, karim) = (Uuid::new_v4(), Uuid::new_v4());
    let projects = vec![project(me, "Corse", 20, &[(1, "Kaka", false)]), project(me, "Lyon", 10, &[(2, "Karim", false)]), project(Uuid::new_v4(), "Secret", 1, &[(3, "Karim", false)])];
    let answer: Vec<ProjectPeople> = projects.iter().zip(1..).map(|(p, n)| ProjectPeople { project_id: p.project_id, people: vec![person(karim, n)] }).collect();
    let mut state = LocalStorageState { projects, ..Default::default() };
    let shared = shared_projects(&state, me, &answer).remove(&Person::Friend(karim)).unwrap();
    assert_eq!(shared.iter().map(|s| s.project.as_str()).collect::<Vec<_>>(), vec!["Corse", "Lyon"]);
    assert_eq!(leading(&shared).map(clue_text).as_deref(), Some("Karim · Lyon"));

    state.projects[1].encryption_key = None;
    let asked = asked_projects(&state, me);
    assert_eq!(asked.ids, vec![state.projects[0].project_id], "neither without its key nor of another account");
    assert!(asked.tokens[0].is_some());
}

#[component]
fn Shown(name: Option<String>, shared: Vec<SharedProject>) -> Element {
    crate::i18n::use_test_i18n();
    rsx! {
        PersonAvatar { name: name.clone(), email: "karim.b@alias.com", color: "", shared: if name.is_some() { shared.len() } else { 0 } }
        PersonText { name: name.clone(), email: "karim.b@alias.com", clue: leading(&shared).map(clue_text) }
        hr {}
        SharedProjectsList { shared, name }
    }
}

fn shown(name: Option<&str>, n: u128) -> Vec<String> {
    let shared = (0..n)
        .map(|i| SharedProject { id: Uuid::from_u128(i), project: format!("P{i}"), participant: "Papa".into(), created_at: DateTime::from_unix_millis(i as i64).unwrap() })
        .collect();
    let mut dom = VirtualDom::new_with_props(Shown, ShownProps { name: name.map(str::to_string), shared });
    texts(&dom.rebuild_to_vec())
}

/// I-1 and I-2: the address whole under any name, and never what a project calls someone without it.
#[test]
fn the_address_always_shows_and_a_participants_name_never_stands_alone() {
    let address = ["karim.b", "@alias", ".com"];
    let has = |texts: &[String], t: &str| texts.iter().any(|x| x == t);
    let named = shown(Some("Karim Benali"), 1);
    assert!(address.iter().all(|part| has(&named, part)) && has(&named, "Karim Benali") && has(&named, "1"), "{named:?}");
    assert!(!has(&named, "Papa · P0"), "the clue is for a row without a name: {named:?}");
    let nameless = shown(None, 1);
    assert!(address.iter().all(|part| has(&nameless, part)) && has(&nameless, "Papa · P0"), "{nameless:?}");
    let alone = shown(None, 0);
    assert_eq!(alone.len(), 4, "initials and the address: {alone:?}");
}

#[test]
fn a_sheet_lists_four_projects_whole_and_folds_more_behind_a_total() {
    let list = |n| shown(Some("Karim Benali"), n).into_iter().filter(|t| t.starts_with('P') && t.len() == 2).count();
    assert_eq!((list(4), list(5), list(40)), (4, 3, 3));
    let forty = shown(Some("Karim Benali"), 40);
    assert!(forty.iter().any(|t| t == "Show all") && forty.iter().any(|t| t == "40"), "{forty:?}");
    assert!(!shown(Some("Karim Benali"), 4).iter().any(|t| t == "Show all"));
}

#[test]
fn a_row_is_titled_and_sorted_by_name_else_by_address() {
    let row = |name: Option<&str>, email: &str| FriendRow { name: name.map(str::to_string), ..super::friends_service::friend_row(&Friend { email: email.into(), ..Default::default() }, &[]) };
    assert_eq!(row(Some("Karim"), "k@x.io").named_address(), "Karim, k@x.io");
    assert_eq!(row(None, "k@x.io").named_address(), "k@x.io");
    assert_eq!(row(None, "k@x.io").shown(), "k@x.io");
}
