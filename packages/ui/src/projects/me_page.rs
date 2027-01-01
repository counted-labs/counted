//! `/me`, the door to the personal project when it cannot be opened straight away
//! (docs/plans/dock-places.md §3.2).

use api::account_projects::account_projects_controller::get_account_projects;
use dioxus::prelude::*;
use shared::Account;
use uuid::Uuid;

use crate::common::{
    apply_pull, error_message, haptic, key_of, read_from_ls, update_ls, use_switch_tab, AppHeader, AuthResolved, DockTab, Haptic, LocalStorageState,
    Mascot, MascotPose, MeAnswered, MeRetry,
};
use crate::expenses::helpers::my_spending::cached_ledgers;
use crate::expenses::project_states::ExpensesSkeleton;
use crate::friends::friends_service::my_private_key;
use crate::icons::WalletIcon;
use crate::preferences::{held_personal, personal_named, unname_personal, PersonalNamed};
use crate::projects::home_balances::home_currency;
use crate::projects::personal_cards::PersonalCreateSheet;
use crate::route::Route;
use crate::tid;

#[derive(Debug, Clone, Copy, PartialEq)]
enum MeState {
    Open(Uuid),
    Loading,
    Offline,
    SignedOut,
    SignIn,
    Pull(Uuid),
    PullFailed,
    Gone(Uuid),
    Nothing,
}

/// What the account's list said of the project it names, when this device still cannot open it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Pulled {
    Failed,
    Locked,
    Gone,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Session {
    named: PersonalNamed,
    fault: bool,
    pulled: Option<Pulled>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Facts {
    held: Option<Uuid>,
    online: bool,
    resolved: bool,
    answered: bool,
    session: Option<Session>,
}

/// I-1: `Nothing` and `Gone` are the only states that lead to a creation, and only an account that
/// was read gives them.
fn me_state(facts: Facts) -> MeState {
    if let Some(id) = facts.held {
        return MeState::Open(id);
    }
    let Some(session) = facts.session else {
        return match (facts.answered, facts.online && !facts.resolved) {
            (true, _) => MeState::SignedOut,
            (false, true) => MeState::Loading,
            (false, false) => MeState::Offline,
        };
    };
    match session.named {
        _ if session.fault => MeState::SignIn,
        PersonalNamed::Unreadable => MeState::SignIn,
        PersonalNamed::Nothing => MeState::Nothing,
        PersonalNamed::Project(id) => match session.pulled {
            None => MeState::Pull(id),
            Some(Pulled::Failed) => MeState::PullFailed,
            Some(Pulled::Locked) => MeState::SignIn,
            Some(Pulled::Gone) => MeState::Gone(id),
        },
    }
}

/// The personal project this device can open. With someone signed in it counts only for the account
/// that named it (backlog 37.144).
pub fn openable(state: &LocalStorageState, account: Option<&Account>) -> Option<Uuid> {
    state
        .personal_project
        .filter(|_| account.is_none_or(|a| state.personal_project_owner == Some(a.id)))
        .filter(|id| state.projects.iter().any(|p| p.project_id == *id && key_of(p).is_some()))
}

/// The account's answer, or the project it named before when that answer names none.
fn named(state: &LocalStorageState, account: &Account, key: Option<&[u8; 32]>) -> PersonalNamed {
    match personal_named(account, key) {
        PersonalNamed::Nothing => held_personal(state, account).map_or(PersonalNamed::Nothing, PersonalNamed::Project),
        other => other,
    }
}

/// Brings the account's projects here without forgetting, pushing or replacing anything: Projets
/// still runs the whole reconciliation.
async fn pull(account: &Account, key: Option<[u8; 32]>, id: Uuid, ls_ctx: Signal<LocalStorageState>) -> Pulled {
    let Ok(server) = get_account_projects().await else { return Pulled::Failed };
    let own_private_key = key.and_then(|ak| my_private_key(account, &ak, ls_ctx.peek().raw_wraps_ok(account.id)));
    update_ls(ls_ctx, |state| apply_pull(state, &server, key.as_ref(), account.id, own_private_key));
    if server.iter().any(|p| p.project_id == id) { Pulled::Locked } else { Pulled::Gone }
}

#[component]
pub fn MePage() -> Element {
    let nav = use_navigator();
    let switch = use_switch_tab();
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let mut auth_ctx = use_context::<Signal<Option<Account>>>();
    let account_key_ctx = use_context::<Signal<Option<[u8; 32]>>>();
    let is_online = use_context::<Signal<bool>>();
    let resolved = use_context::<Signal<AuthResolved>>();
    let answered = use_context::<Signal<MeAnswered>>();
    let mut me_retry = use_context::<Signal<MeRetry>>();

    let mut mounted = use_signal(|| false);
    use_effect(move || mounted.set(true));
    let mut pulled: Signal<Option<(Uuid, Uuid, Pulled)>> = use_signal(|| None);
    let mut pulling = use_signal(|| false);
    let mut waiting = use_signal(|| false);
    let mut restarting = use_signal(|| false);
    let mut restart_error: Signal<Option<String>> = use_signal(|| None);
    let mut show_create = use_signal(|| false);

    let state = use_memo(move || {
        if !mounted() {
            return MeState::Loading;
        }
        let ls = ls_ctx.read();
        let auth = auth_ctx.read();
        let session = auth.as_ref().map(|account| {
            let named = named(&ls, account, account_key_ctx().as_ref());
            Session {
                named,
                fault: ls.account_faults.contains_key(&account.id),
                pulled: pulled()
                    .filter(|(of, id, _)| *of == account.id && named == PersonalNamed::Project(*id))
                    .map(|(_, _, answer)| answer),
            }
        });
        me_state(Facts {
            held: openable(&ls, auth.as_ref()),
            online: is_online(),
            resolved: resolved().0,
            answered: answered().0,
            session,
        })
    });

    // The creation sheet still escrows the key after the project is held: leaving under it would
    // cut that short.
    use_effect(move || {
        if let (MeState::Open(_), false) = (state(), show_create()) {
            switch.call(DockTab::Personal);
        }
    });

    use_effect(move || {
        let (MeState::Pull(id), false) = (state(), pulling()) else { return };
        let Some(account) = auth_ctx.peek().clone() else { return };
        let key = *account_key_ctx.peek();
        pulling.set(true);
        spawn(async move {
            let answer = pull(&account, key, id, ls_ctx).await;
            pulled.set(Some((account.id, id, answer)));
            pulling.set(false);
        });
    });

    crate::common::use_reconnect(is_online, move || {
        if matches!(*pulled.peek(), Some((_, _, Pulled::Failed))) {
            pulled.set(None);
        }
    });

    let on_retry = move |_| {
        haptic(Haptic::Light);
        if *state.peek() == MeState::PullFailed {
            pulled.set(None);
            return;
        }
        me_retry.write().0 += 1;
        waiting.set(true);
        spawn(async move {
            crate::common::sleep(1_500).await;
            waiting.set(false);
        });
    };

    let mut on_restart = move |id: Uuid| {
        let (Some(account), Some(key)) = (auth_ctx.peek().clone(), *account_key_ctx.peek()) else { return };
        haptic(Haptic::Light);
        restarting.set(true);
        restart_error.set(None);
        spawn(async move {
            match pull(&account, Some(key), id, ls_ctx).await {
                Pulled::Gone => match unname_personal(account, key, id, ls_ctx).await {
                    Ok(written) => {
                        auth_ctx.set(Some(written));
                        show_create.set(true);
                    }
                    Err(e) => restart_error.set(Some(error_message(&e))),
                },
                Pulled::Failed => restart_error.set(Some(tid!("error-generic"))),
                Pulled::Locked => pulled.set(Some((account.id, id, Pulled::Locked))),
            }
            restarting.set(false);
        });
    };

    let sign_in_first = move |to: Route| {
        update_ls(ls_ctx, |state| state.personal_after_sign_in = true);
        nav.push(to);
    };

    let wallet = rsx! {
        span { class: "size-[5.25rem] rounded-[26px] bg-secondary text-secondary-content flex items-center justify-center [&>svg]:size-10", aria_hidden: "true",
            WalletIcon {}
        }
    };

    rsx! {
        div { class: "container app-container bg-base-100 overflow-auto p-4 pb-24 max-w-md w-full mx-auto flex flex-col gap-4",
            AppHeader { title: tid!("personal-default-name"), back_button_route: Route::ProjectsPage {}, back: false }
            match state() {
                MeState::Loading | MeState::Open(_) | MeState::Pull(_) => rsx! {
                    div { id: "me-loading", ExpensesSkeleton {} }
                },
                MeState::Offline | MeState::PullFailed => rsx! {
                    Wall {
                        id: "me-retry-wall",
                        art: rsx! { Mascot { pose: MascotPose::Offline } },
                        title: if state() == MeState::Offline || !is_online() { tid!("offline-banner") } else { tid!("error-generic") },
                        button {
                            id: "me-retry",
                            r#type: "button",
                            class: "btn btn-primary mt-2 w-full max-w-80",
                            disabled: waiting(),
                            onclick: on_retry,
                            if waiting() {
                                span { class: "loading loading-spinner loading-sm" }
                            }
                            {tid!("retry")}
                        }
                    }
                },
                MeState::SignedOut => rsx! {
                    Wall { id: "me-signed-out", art: wallet, title: tid!("personal-signedout-title"), line: tid!("personal-signedout-line"),
                        button {
                            id: "me-signup",
                            r#type: "button",
                            class: "btn btn-primary mt-2 w-full max-w-80",
                            onclick: move |_| sign_in_first(Route::RegisterPage {}),
                            {tid!("personal-create-signup")}
                        }
                        button {
                            id: "me-login",
                            r#type: "button",
                            class: "min-h-11 text-[0.9375rem] font-semibold text-primary",
                            onclick: move |_| sign_in_first(Route::LoginPage {}),
                            {tid!("personal-signedout-login")}
                        }
                    }
                },
                MeState::SignIn => rsx! {
                    Wall { id: "me-sign-in-again", art: rsx! { Mascot { pose: MascotPose::Locked } }, title: tid!("me-sign-in-title"), line: tid!("me-sign-in-line"),
                        Link { id: "me-sign-in", class: "btn btn-primary mt-2 w-full max-w-80", to: Route::LoginPage {}, {tid!("login-submit")} }
                    }
                },
                MeState::Gone(id) => rsx! {
                    Wall { id: "me-gone", art: rsx! { Mascot { pose: MascotPose::Empty } }, title: tid!("project-gone-title"),
                        if let Some(err) = restart_error() {
                            div { role: "alert", class: "alert alert-error text-sm", "{err}" }
                        }
                        button {
                            id: "me-restart",
                            r#type: "button",
                            class: "btn btn-primary mt-2 w-full max-w-80",
                            disabled: restarting(),
                            onclick: move |_| on_restart(id),
                            if restarting() {
                                span { class: "loading loading-spinner loading-sm" }
                            }
                            {tid!("me-restart")}
                        }
                    }
                },
                MeState::Nothing => rsx! {
                    Wall { id: "me-empty", art: wallet, title: tid!("personal-signedout-title"),
                        button {
                            id: "me-create",
                            r#type: "button",
                            class: "btn btn-primary mt-2 w-full max-w-80",
                            aria_haspopup: "dialog",
                            onclick: move |_| {
                                haptic(Haptic::Light);
                                show_create.set(true);
                            },
                            {tid!("create")}
                        }
                    }
                },
            }
        }
        if show_create() {
            PersonalCreateSheet {
                currency: home_currency(None, &cached_ledgers(&read_from_ls(), Uuid::nil())),
                on_close: move |_| show_create.set(false),
                on_created: move |_| {},
            }
        }
    }
}

/// A tab that has nothing to show yet, and the one thing to do about it.
#[component]
pub fn Wall(id: String, art: Element, title: String, #[props(default)] line: Option<String>, children: Element) -> Element {
    rsx! {
        div { id, class: "flex flex-col items-center text-center gap-3 px-5 pt-10",
            {art}
            h2 { class: "font-display font-bold text-[1.375rem] text-balance", "{title}" }
            if let Some(line) = line {
                p { class: "text-[0.9375rem] text-base-content/70", "{line}" }
            }
            {children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_fixtures::test_key;
    use crate::common::LocalStorageProject;
    use crate::crypto::key_to_fragment;

    const ID: Uuid = Uuid::from_u128(1);

    fn signed_out() -> Facts {
        Facts { held: None, online: true, resolved: true, answered: true, session: None }
    }

    fn signed_in(named: PersonalNamed, pulled: Option<Pulled>) -> Facts {
        Facts { session: Some(Session { named, fault: false, pulled }), ..signed_out() }
    }

    fn every_combination() -> Vec<Facts> {
        let bools = [false, true];
        let mut sessions = vec![None];
        for named in [PersonalNamed::Project(ID), PersonalNamed::Nothing, PersonalNamed::Unreadable] {
            for pulled in [None, Some(Pulled::Failed), Some(Pulled::Locked), Some(Pulled::Gone)] {
                sessions.extend(bools.map(|fault| Some(Session { named, fault, pulled })));
            }
        }
        let mut all = vec![];
        for held in [None, Some(ID)] {
            for online in bools {
                for resolved in bools {
                    for answered in bools {
                        all.extend(sessions.iter().map(|&session| Facts { held, online, resolved, answered, session }));
                    }
                }
            }
        }
        all
    }

    #[test]
    fn a_held_project_opens_whatever_else_is_known() {
        assert!(every_combination().into_iter().filter(|f| f.held.is_some()).all(|f| me_state(f) == MeState::Open(ID)));
    }

    #[test]
    fn before_the_account_answers_it_waits_or_offers_to_try_again() {
        let unknown = Facts { answered: false, resolved: false, ..signed_out() };
        assert_eq!(me_state(unknown), MeState::Loading);
        assert_eq!(me_state(Facts { online: false, ..unknown }), MeState::Offline);
        assert_eq!(me_state(Facts { resolved: true, ..unknown }), MeState::Offline, "asked, no answer");
    }

    #[test]
    fn each_answer_of_the_account_has_its_screen() {
        let named = PersonalNamed::Project(ID);
        assert_eq!(me_state(signed_out()), MeState::SignedOut);
        assert_eq!(me_state(signed_in(PersonalNamed::Unreadable, None)), MeState::SignIn);
        assert_eq!(me_state(signed_in(named, None)), MeState::Pull(ID));
        assert_eq!(me_state(signed_in(named, Some(Pulled::Failed))), MeState::PullFailed);
        assert_eq!(me_state(signed_in(named, Some(Pulled::Locked))), MeState::SignIn);
        assert_eq!(me_state(signed_in(named, Some(Pulled::Gone))), MeState::Gone(ID));
        assert_eq!(me_state(signed_in(PersonalNamed::Nothing, None)), MeState::Nothing);
        let mut faulted = signed_in(PersonalNamed::Nothing, None);
        faulted.session.as_mut().unwrap().fault = true;
        assert_eq!(me_state(faulted), MeState::SignIn);
    }

    /// I-1, over every combination.
    #[test]
    fn a_creation_is_offered_only_by_an_account_read_without_one() {
        for facts in every_combination() {
            let sound = facts.held.is_none() && facts.session.is_some_and(|s| !s.fault);
            match me_state(facts) {
                MeState::Nothing => assert!(sound && facts.session.unwrap().named == PersonalNamed::Nothing, "{facts:?}"),
                MeState::Gone(_) => assert!(sound && facts.session.unwrap().pulled == Some(Pulled::Gone), "{facts:?}"),
                _ => {}
            }
        }
    }

    fn account(id: u128) -> Account {
        Account {
            id: Uuid::from_u128(id),
            email: "a@b.c".to_string(),
            display_name: shared::EncryptedPair::default(),
            created_at: shared::time::Date::from_ymd_opt(2026, 1, 1).unwrap().and_hms_opt(0, 0, 0).unwrap(),
            email_verified: true,
            kdf_salt: vec![0; 16],
            kdf_version: 1,
            preferences: None,
            payment_methods: None,
            public_key: None,
            private_key: None,
            ..Default::default()
        }
    }

    #[test]
    fn a_project_another_account_named_opens_only_signed_out() {
        let (alice, bob) = (account(10), account(11));
        let held = LocalStorageProject { project_id: ID, encryption_key: Some(key_to_fragment(&test_key())), ..Default::default() };
        let state = LocalStorageState {
            projects: vec![held],
            personal_project: Some(ID),
            personal_project_owner: Some(alice.id),
            ..Default::default()
        };
        assert_eq!(openable(&state, Some(&alice)), Some(ID));
        assert_eq!(openable(&state, None), Some(ID));
        assert_eq!(openable(&state, Some(&bob)), None);
        let keyless = LocalStorageState { projects: vec![LocalStorageProject { project_id: ID, ..Default::default() }], ..state };
        assert_eq!(openable(&keyless, Some(&alice)), None);
    }

    /// An answer that names none does not make this device offer a second one.
    #[test]
    fn a_project_named_before_still_counts_when_the_answer_names_none() {
        let alice = account(10);
        let state = LocalStorageState {
            personal_project: Some(ID),
            personal_project_owner: Some(alice.id),
            ..Default::default()
        };
        assert_eq!(named(&state, &alice, Some(&[7; 32])), PersonalNamed::Project(ID));
        assert_eq!(named(&LocalStorageState::default(), &alice, Some(&[7; 32])), PersonalNamed::Nothing);
        assert_eq!(named(&state, &alice, None), PersonalNamed::Unreadable);
    }
}
