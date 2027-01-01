//! The creation of the account's personal project (design J2, plan D3): one button in a sheet.

use api::account_projects::account_projects_controller::upsert_account_project;
use api::auth::auth_controller::me;
use dioxus::fullstack::Json;
use dioxus::prelude::*;
use shared::{Account, CreatableProject, ProjectDto, ProjectPayload, UpsertAccountProject};
use uuid::Uuid;

use crate::entity_ids::{add_participants, new_participant_with};
use crate::common::{
    add_project_fresh, error_message, haptic, read_from_ls, update_ls, upsert_project,
    Haptic, LocalStorageState, SheetBar, SheetFooter, SHEET_TITLE,
};
use crate::crypto::{
    claim_token, claim_verifier, encrypt_padded_json, generate_key,
};
use crate::preferences::{personal_named, remember_personal_project, sync_personal_project, PersonalNamed};
use crate::icons::WalletIcon;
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

/// The personal project the account names now, read again right before creating one: another device
/// may have named it since this one last asked (backlog 37.143). An account that cannot be read
/// creates nothing.
async fn named_meanwhile(
    account_key: Option<[u8; 32]>,
    ls_ctx: Signal<LocalStorageState>,
    mut auth: Signal<Option<Account>>,
) -> Result<Option<Uuid>, String> {
    let fresh = me()
        .await
        .and_then(|a| a.ok_or_else(|| ServerFnError::new(shared::errors::UNAUTHENTICATED)))
        .map_err(|e| error_message(&e))?;
    match personal_named(&fresh, account_key.as_ref()) {
        PersonalNamed::Nothing => Ok(None),
        PersonalNamed::Project(id) => {
            sync_personal_project(&fresh, account_key.as_ref(), ls_ctx);
            auth.set(Some(fresh));
            Ok(Some(id))
        }
        PersonalNamed::Unreadable => {
            if account_key.is_some_and(|ak| crate::auth::account_key::epoch_of(&read_from_ls(), &ak) != Some(fresh.amk_epoch)) {
                *crate::auth::account_key::ACCOUNT_KEY_STALE.write() = true;
            }
            Err(error_message(&ServerFnError::new(shared::errors::ACCOUNT_KEY_CHANGED)))
        }
    }
}

/// What a press on "Créer Mes dépenses" ends with: the project this device made, or the one another
/// device named meanwhile, whose key may not be here yet.
enum Created {
    Made(Uuid),
    Named(Uuid),
}

/// The personal project just made, whose page opens on the add form (D3).
pub static FIRST_ENTRY: GlobalSignal<Option<Uuid>> = Signal::global(|| None);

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
) -> Result<Created, String> {
    if let Some(id) = named_meanwhile(account_key, ls_ctx, auth).await? {
        return Ok(Created::Named(id));
    }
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
    let account = auth.peek().clone();
    update_ls(ls_ctx, |state| {
        upsert_project(state, project_id, user_id);
        state.personal_project = Some(project_id);
        state.personal_project_owner = account.as_ref().map(|a| a.id);
    });
    // A failure here is retried at the next start (`name_held_personal`).
    if let (Some(account), Some(ak)) = (account, account_key) {
        if let Ok(written) = remember_personal_project(account, ak, project_id).await {
            sync_personal_project(&written, Some(&ak), ls_ctx);
            auth.set(Some(written));
        }
    }

    // Escrowed, so the account's other devices open it without a link. A failure here is retried by
    // the projects page's reconciliation, as for any project.
    let (escrow, amk_epoch, amk_account) = crate::auth::account_key::escrow(&read_from_ls(), account_key.as_ref(), project_id, &key);
    let escrowed = upsert_account_project(Json(UpsertAccountProject {
        claim_tag: crate::common::claim_tags::in_store(project_id, user_id, crate::common::claim_tags::own_claim_tag),
        project_id,
        user_id,
        key: escrow,
        claim_label: None,
        claim_token: Some(claim_token(&key).to_vec()),
        amk_epoch,
        amk_account,
    }))
    .await;
    crate::auth::account_key::note(&escrowed);
    Ok(Created::Made(project_id))
}

/// D3: one button, no field. "Mes dépenses" in `currency`, the account's display name as its one
/// participant; its page opens on the add form. Signed out, it says an account is needed and
/// offers both ways to get one.
#[component]
pub fn PersonalCreateSheet(currency: String, on_close: EventHandler<()>, on_created: EventHandler<Uuid>) -> Element {
    let auth_ctx = use_context::<Signal<Option<Account>>>();
    if auth_ctx.read().is_none() {
        return rsx! { PersonalSignedOutSheet { on_close } };
    }
    rsx! { PersonalCreateForm { currency, on_close, on_created } }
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
fn PersonalCreateForm(currency: String, on_close: EventHandler<()>, on_created: EventHandler<Uuid>) -> Element {
    crate::common::use_modal_focus("personal-create-sheet");
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let account_key_ctx = use_context::<Signal<Option<[u8; 32]>>>();
    let auth_ctx = use_context::<Signal<Option<Account>>>();
    let is_online = use_context::<Signal<bool>>();
    let display_name = use_my_display_name();
    let mut error_msg: Signal<Option<String>> = use_signal(|| None);
    let mut loading = use_signal(|| false);
    // The creation a press left unknown, which the next press settles before anything else.
    let unsent: Signal<Option<Uuid>> = use_signal(|| None);
    let created: Signal<Option<(Uuid, [u8; 32])>> = use_signal(|| None);
    let participant_eid = use_hook(Uuid::new_v4);

    let on_create = move |_| {
        if !is_online() {
            error_msg.set(Some(tid!("add-project-offline")));
            return;
        }
        haptic(Haptic::Light);
        let me = display_name.clone().unwrap_or_else(|| tid!("participants-you-badge"));
        let account_key = account_key_ctx();
        let currency = currency.clone();
        loading.set(true);
        error_msg.set(None);
        spawn(async move {
            match create_personal_project(tid!("personal-default-name"), currency, me, participant_eid, account_key, ls_ctx, auth_ctx, unsent, created).await {
                Ok(Created::Made(project_id)) => {
                    *FIRST_ENTRY.write() = Some(project_id);
                    on_close.call(());
                    on_created.call(project_id);
                }
                Ok(Created::Named(project_id)) => {
                    on_close.call(());
                    // Perso fetches the one another device created when this one does not hold it.
                    on_created.call(project_id);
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
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "personal-create-close", task: true, on_close,
                    h2 { id: "personal-create-title", class: SHEET_TITLE, {tid!("personal-default-name")} }
                }
                div { class: "flex flex-col items-center text-center gap-3 px-5 pt-6 pb-4",
                    span { class: "size-[5.25rem] rounded-[26px] bg-secondary text-secondary-content flex items-center justify-center [&>svg]:size-10", aria_hidden: "true",
                        WalletIcon {}
                    }
                    p { class: "mt-1.5 font-display font-bold text-[1.375rem] text-balance", {tid!("personal-signedout-title")} }
                    p { class: "text-[0.9375rem] text-base-content/70", {tid!("personal-start-line")} }
                    if let Some(err) = error_msg() {
                        div { role: "alert", class: "alert alert-error text-sm", "{err}" }
                    }
                }
                SheetFooter {
                    on_cancel: on_close,
                    button {
                        id: "personal-create-submit",
                        r#type: "button",
                        class: "btn btn-primary",
                        disabled: loading(),
                        onclick: on_create,
                        if loading() {
                            span { class: "loading loading-spinner loading-sm" }
                        }
                        {tid!("personal-start-action")}
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_fixtures::{make_project, test_key};
    use crate::crypto::{decrypt_json, encrypt_json, key_to_fragment};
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
