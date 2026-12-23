//! The account's personal project on the projects page (designs J1, J2, J3): the card offering to
//! create it, the sheet that does, and the card it becomes once it exists.

use api::account_projects::account_projects_controller::upsert_account_project;
use dioxus::fullstack::Json;
use dioxus::prelude::*;
use shared::{Account, CreatableProject, ProjectDto, ProjectPayload, UpsertAccountProject};
use uuid::Uuid;

use crate::entity_ids::{add_participants, new_participant_with};
use crate::common::{
    add_project_fresh, error_message, haptic, key_of, month_title, update_ls, upsert_project,
    CurrencyPicker, Haptic, LocalStorageState, SheetBar, SheetFooter, SHEET_TITLE,
};
use crate::crypto::{
    claim_token, claim_verifier, decrypt_json, encrypt_padded_json, generate_key, wrap_key, WrapUse,
};
use crate::common::fx_cache::read_fx;
use crate::expenses::budget_panel::money;
use crate::expenses::helpers::my_spending::{month_glance, GroupLedger};
use crate::preferences::uncounted_projects;
use crate::icons::{ChartIcon, LockIcon, UserIcon, WalletIcon};
use crate::participants::use_my_display_name;
use crate::route::Route;
use crate::tid;

/// Whether `p` is the account's personal project, whatever its status. One per account: an
/// archived one still counts, so the offer to create another never comes back. The account says
/// which, never the payload (audit 2026-10-19 M3).
pub fn is_personal_dto(p: &ProjectDto, state: &LocalStorageState) -> bool {
    state.personal_project == Some(p.id)
}

/// A press after a failed participant step finishes the project the earlier press created.
async fn project_then_participant(
    resumed: Option<(Uuid, [u8; 32])>,
    create: impl AsyncFnOnce() -> Result<(Uuid, [u8; 32]), String>,
    on_created: impl FnOnce(Uuid, [u8; 32]),
    add: impl AsyncFnOnce(Uuid, [u8; 32]) -> Result<Option<i32>, String>,
) -> Result<(Uuid, [u8; 32], Option<i32>), String> {
    let (project_id, key) = match resumed {
        Some(made) => made,
        None => {
            let made = create().await?;
            on_created(made.0, made.1);
            made
        }
    };
    let user_id = add(project_id, key).await?;
    Ok((project_id, key, user_id))
}

/// The project, its one participant and the escrowed key, in the order the shared-project modal
/// writes them - the key is stored the moment the project exists.
#[allow(clippy::too_many_arguments)]
async fn create_personal_project(
    name: String,
    currency: String,
    me: String,
    participant_eid: Uuid,
    account_key: Option<[u8; 32]>,
    ls_ctx: Signal<LocalStorageState>,
    mut auth: Signal<Option<Account>>,
    unsent: Signal<Option<Uuid>>,
    mut created: Signal<Option<(Uuid, [u8; 32])>>,
) -> Result<Uuid, String> {
    let mut payload = ProjectPayload::new_project(name, currency, None);
    payload.extra.insert("kind".into(), "personal".into());
    let demo = crate::common::persist::is_demo();
    let seal = |id, key: &[u8; 32]| {
        Ok(CreatableProject {
            id: Some(id),
            payload: encrypt_padded_json(key, &payload)?,
            claim_verifier: Some(claim_verifier(key).to_vec()),
            demo,
            creator_verifier: None, claim_secret_hash: None,
        })
    };
    let resumed = *created.peek();
    let (project_id, key, user_id) = project_then_participant(
        resumed,
        async || {
            let made = add_project_fresh(ls_ctx, Some(unsent), &generate_key(), None, seal).await.map_err(|e| e.message())?;
            Ok((made.project.id, made.key))
        },
        |id, key| created.set(Some((id, key))),
        async |project_id, key| {
            let users = add_participants(&key, vec![new_participant_with(&key, project_id, me, false, participant_eid)?])
                .await
                .map_err(|e| error_message(&e))?;
            Ok(users.first().map(|u| u.id))
        },
    )
    .await?;
    update_ls(ls_ctx, |state| {
        upsert_project(state, project_id, user_id);
        state.personal_project = Some(project_id);
    });
    let account = auth.peek().clone();
    if let (Some(account), Some(ak)) = (account, account_key) {
        if let Ok(written) = crate::preferences::remember_personal_project(account, ak, project_id).await {
            auth.set(Some(written));
        }
    }

    // Escrowed, so the account's other devices open it without a link. A failure here is retried by
    // the projects page's reconciliation, as for any project.
    let escrowed = upsert_account_project(Json(UpsertAccountProject {
        claim_tag: crate::common::claim_tags::in_store(project_id, user_id, crate::common::claim_tags::own_claim_tag),
        project_id,
        user_id,
        key: account_key.and_then(|ak| wrap_key(&ak, WrapUse::Escrow(project_id), &key)),
        claim_label: None,
        claim_token: Some(claim_token(&key).to_vec()),
        amk_epoch: crate::auth::account_key::held_amk_epoch(),
    }))
    .await;
    crate::auth::account_key::note(&escrowed);
    Ok(project_id)
}

/// J1: the last card of the list until the project exists. Signed out, its sheet asks for an
/// account first - the personal project is for accounts only.
#[component]
pub fn PersonalCreateCard(on_create: EventHandler<()>) -> Element {
    rsx! {
        div { id: "personal-create-card", class: "flex items-center gap-3 rounded-[20px] bg-base-100 shadow-soft px-4 py-3.5",
            span { class: "size-10 shrink-0 rounded-xl bg-primary/10 text-primary flex items-center justify-center",
                WalletIcon {}
            }
            span { class: "flex-1 min-w-0 font-semibold", {tid!("onboarding-track")} }
            button {
                id: "personal-create-btn",
                r#type: "button",
                class: "btn btn-sm btn-primary rounded-full",
                onclick: move |_| {
                    haptic(Haptic::Light);
                    on_create.call(());
                },
                {tid!("personal-create-action")}
            }
        }
    }
}

/// J2: name and currency, nothing else. The one participant is the account's display name.
/// Signed out, it says an account is needed and offers both ways to get one.
#[component]
pub fn PersonalCreateSheet(on_close: EventHandler<()>) -> Element {
    let auth_ctx = use_context::<Signal<Option<Account>>>();
    if auth_ctx.read().is_none() {
        return rsx! { PersonalSignedOutSheet { on_close } };
    }
    rsx! { PersonalCreateForm { on_close } }
}

#[component]
fn PersonalSignedOutSheet(on_close: EventHandler<()>) -> Element {
    crate::common::use_modal_focus("personal-create-sheet");
    let nav = use_navigator();
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let go = move |to: Route| {
        update_ls(ls_ctx, |state| state.personal_after_sign_in = true);
        on_close.call(());
        nav.push(to);
    };
    rsx! {
        div {
            id: "personal-create-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "personal-create-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "personal-create-close", on_close,
                    h2 { id: "personal-create-title", class: SHEET_TITLE, {tid!("personal-default-name")} }
                }
                div { class: "flex flex-col items-center text-center gap-3 px-5 pt-6 pb-4",
                    span { class: "size-[5.25rem] rounded-[26px] bg-secondary text-secondary-content flex items-center justify-center [&>svg]:size-10", aria_hidden: "true",
                        WalletIcon {}
                    }
                    p { class: "mt-1.5 font-display font-bold text-[1.375rem] text-balance", {tid!("personal-signedout-title")} }
                    p { class: "text-[0.9375rem] text-base-content/70", {tid!("personal-signedout-line")} }
                    button {
                        id: "personal-signin",
                        r#type: "button",
                        class: "mt-2 min-h-11 text-[0.9375rem] font-semibold text-primary",
                        onclick: move |_| go(Route::LoginPage {}),
                        {tid!("personal-signedout-login")}
                    }
                }
                SheetFooter {
                    on_cancel: on_close,
                    button {
                        id: "personal-create-signup",
                        r#type: "button",
                        class: "btn btn-primary",
                        onclick: move |_| go(Route::RegisterPage {}),
                        {tid!("personal-create-signup")}
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
        }
    }
}

#[component]
fn PersonalCreateForm(on_close: EventHandler<()>) -> Element {
    crate::common::use_modal_focus("personal-create-sheet");
    let nav = use_navigator();
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let account_key_ctx = use_context::<Signal<Option<[u8; 32]>>>();
    let auth_ctx = use_context::<Signal<Option<Account>>>();
    let is_online = use_context::<Signal<bool>>();
    let display_name = use_my_display_name();
    let mut name = use_signal(|| tid!("personal-default-name"));
    let mut currency = use_signal(|| "EUR".to_string());
    let mut error_msg: Signal<Option<String>> = use_signal(|| None);
    let mut loading = use_signal(|| false);
    // The creation a press left unknown, which the next press settles before anything else.
    let unsent: Signal<Option<Uuid>> = use_signal(|| None);
    let created: Signal<Option<(Uuid, [u8; 32])>> = use_signal(|| None);
    let participant_eid = use_hook(Uuid::new_v4);

    let on_submit = move |e: FormEvent| {
        e.prevent_default();
        if !is_online() {
            error_msg.set(Some(tid!("add-project-offline")));
            return;
        }
        let name_val = name().trim().to_string();
        if name_val.is_empty() {
            error_msg.set(Some(tid!("add-project-name-required")));
            return;
        }
        let me = display_name.clone().unwrap_or_else(|| tid!("participants-you-badge"));
        let account_key = account_key_ctx();
        let currency_val = currency();
        loading.set(true);
        error_msg.set(None);
        spawn(async move {
            match create_personal_project(name_val, currency_val, me, participant_eid, account_key, ls_ctx, auth_ctx, unsent, created).await {
                Ok(project_id) => {
                    on_close.call(());
                    nav.push(Route::ExpensesPage { project_id });
                }
                Err(e) => {
                    error_msg.set(Some(e));
                    loading.set(false);
                }
            }
        });
    };

    rsx! {
        div {
            id: "personal-create-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "personal-create-title",
            tabindex: "-1",
            form { class: "modal-box max-w-md p-0 flex flex-col", onsubmit: on_submit,
                SheetBar { close_id: "personal-create-close", task: true, on_close,
                    h2 { id: "personal-create-title", class: SHEET_TITLE, {tid!("personal-sheet-title")} }
                }
                div { class: "flex-1 overflow-y-auto flex flex-col gap-4 px-5 pt-1 pb-4",
                p { class: "text-sm text-base-content/70", {tid!("personal-sheet-intro")} }
                if let Some(err) = error_msg() {
                    div { role: "alert", class: "alert alert-error text-sm", "{err}" }
                }
                div { class: "flex flex-col gap-1.5",
                    label { class: "text-xs font-semibold text-base-content/70", r#for: "personal-name", {tid!("add-project-name-label")} }
                    input {
                        id: "personal-name",
                        class: "input w-full",
                        r#type: "text",
                        aria_required: "true",
                        value: "{name}",
                        oninput: move |e| name.set(e.value()),
                    }
                }
                div { class: "flex flex-col gap-1.5",
                    span { class: "text-xs font-semibold text-base-content/70", {tid!("project-currency")} }
                    CurrencyPicker {
                        id: "personal-currency",
                        value: currency(),
                        label: tid!("project-currency"),
                        button_class: "input w-full gap-1 font-medium cursor-pointer",
                        onchange: move |code| currency.set(code),
                    }
                }
                ul { class: "rounded-box bg-success/10 px-4 py-3.5 flex flex-col gap-2.5 text-sm",
                    li { class: "flex gap-2.5 items-start",
                        span { class: "text-success shrink-0 mt-0.5", UserIcon { size: 18 } }
                        span { {tid!("personal-sheet-point-alone")} }
                    }
                    li { class: "flex gap-2.5 items-start",
                        span { class: "text-success shrink-0 mt-0.5", LockIcon { size: 18 } }
                        span { {tid!("personal-sheet-point-encrypted")} }
                    }
                    li { class: "flex gap-2.5 items-start",
                        span { class: "text-success shrink-0 mt-0.5", ChartIcon { size: 18 } }
                        span { {tid!("personal-sheet-point-stats")} }
                    }
                }
                }
                SheetFooter {
                    on_cancel: on_close,
                    button {
                        id: "personal-create-submit",
                        r#type: "submit",
                        class: "btn btn-primary",
                        disabled: loading(),
                        if loading() {
                            span { class: "loading loading-spinner loading-sm" }
                        }
                        {tid!("personal-create-action")}
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
        }
    }
}

/// J3, P4: the personal project, pinned above the groups, with the month as Mes dépenses adds it
/// up. No budget bar: the ceilings are per category, and the budget panel shows each one.
#[component]
pub fn PersonalCard(project: ProjectDto, ledgers: Signal<Vec<GroupLedger>>) -> Element {
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let auth_ctx = use_context::<Signal<Option<Account>>>();
    let account_key_ctx = use_context::<Signal<Option<[u8; 32]>>>();
    let project_id = project.id;
    let today = crate::common::local_today();
    let name = ls_ctx
        .read()
        .projects
        .iter()
        .find(|p| p.project_id == project_id)
        .and_then(key_of)
        .and_then(|k| decrypt_json::<ProjectPayload>(&k, &project.payload).ok())
        .map(|p| (p.name, p.currency));
    let glance = use_memo(move || {
        let uncounted = match (auth_ctx.read().as_ref(), account_key_ctx()) {
            (Some(a), Some(k)) => uncounted_projects(a, &k),
            _ => Default::default(),
        };
        month_glance(&ls_ctx.read(), project_id, &ledgers.read(), &uncounted, read_fx().as_ref(), today)
    });
    let (name, currency) = name.unwrap_or_default();
    let month = month_title(today.month0() as usize);
    rsx! {
        Link {
            id: "personal-card",
            class: "card-clickable flex flex-col gap-2.5 p-4 rounded-[20px] bg-base-100 shadow-soft border border-primary/25",
            to: Route::ExpensesPage { project_id },
                div { class: "flex items-center gap-3",
                    span { class: "size-10 shrink-0 rounded-xl bg-primary/10 text-primary flex items-center justify-center",
                        WalletIcon {}
                    }
                    span { class: "flex-1 min-w-0 flex flex-col",
                        span { class: "flex items-center gap-2 min-w-0",
                            span { class: "font-semibold truncate", "{name}" }
                            span { class: "badge badge-sm badge-soft badge-success shrink-0 font-semibold", {tid!("personal-badge")} }
                        }
                        span { id: "personal-card-month", class: "text-xs text-base-content/70", "{month}" }
                    }
                    if let Some(g) = glance() {
                        span { id: "personal-card-spent", class: "font-bold tabular-nums", "{money(g.spent, &currency)}" }
                    }
                }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_fixtures::{make_project, test_key};
    use crate::crypto::{encrypt_json, key_to_fragment};
    use crate::common::LocalStorageProject;
    use std::future::Future;

    fn held(p: &ProjectDto, k: &[u8; 32], expenses: Option<Vec<shared::Expense>>) -> LocalStorageProject {
        LocalStorageProject {
            project_id: p.id,
            encryption_key: Some(key_to_fragment(k)),
            cached_expenses: expenses,
            ..Default::default()
        }
    }

    #[test]
    fn a_personal_project_is_recognised_whatever_its_status() {
        let k = test_key();
        let mut mine = make_project(&k, Uuid::new_v4(), "Mes dépenses", "EUR");
        let mut payload: ProjectPayload = decrypt_json(&k, &mine.payload).unwrap();
        payload.extra.insert("kind".into(), "personal".into());
        payload.status = Some(shared::ProjectStatus::Archived);
        mine.payload = encrypt_json(&k, &payload).unwrap();
        let trip = make_project(&k, Uuid::new_v4(), "Corsica", "EUR");
        let state = LocalStorageState {
            projects: vec![held(&mine, &k, None), held(&trip, &k, None)],
            personal_project: Some(mine.id),
            ..Default::default()
        };
        assert!(is_personal_dto(&mine, &state));
        assert!(!is_personal_dto(&trip, &state));
        assert!(!is_personal_dto(&mine, &LocalStorageState::default()), "no key, no way to tell");
    }

    #[test]
    fn a_press_after_a_failed_participant_step_finishes_the_same_project() {
        let projects = std::cell::RefCell::new(Vec::new());
        let adds = std::cell::RefCell::new(Vec::new());
        let mut created = None;
        let mut results = Vec::new();
        for _ in 0..2 {
            let resumed = created;
            let press = project_then_participant(
                resumed,
                async || {
                    let id = Uuid::new_v4();
                    projects.borrow_mut().push(id);
                    Ok((id, [7; 32]))
                },
                |id, key| created = Some((id, key)),
                async |id, _| {
                    adds.borrow_mut().push(id);
                    if adds.borrow().len() == 1 { Err("lost".to_string()) } else { Ok(Some(1)) }
                },
            );
            let poll = std::pin::pin!(press).poll(&mut std::task::Context::from_waker(std::task::Waker::noop()));
            let std::task::Poll::Ready(result) = poll else { panic!("the fakes answer at once") };
            results.push(result.map(|(id, _, user)| (id, user)));
        }
        let projects = projects.into_inner();
        assert_eq!(projects.len(), 1, "the second press created another project");
        assert_eq!(adds.into_inner(), vec![projects[0]; 2]);
        assert_eq!(results, vec![Err("lost".to_string()), Ok((projects[0], Some(1)))]);
    }
}
