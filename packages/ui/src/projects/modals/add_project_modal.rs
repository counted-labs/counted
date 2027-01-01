use api::account_projects::account_projects_controller::upsert_account_project;
use dioxus::fullstack::Json;
use dioxus::prelude::*;
use crate::tid;
use shared::{
    Account as AccountData, CreatableProject, ProjectDto, ProjectPayload, UpsertAccountProject, UserPayload,
};

use crate::entity_ids::{add_participants, decrypt_row, new_participants, DrawnIds};

use crate::common::creator_proof::new_creator_proof;
use crate::common::{
    add_project_fresh, emoji_choice_label, error_message, haptic, tile_class, tile_text, update_ls, CurrencyPicker, DiscardConfirm, EmojiGrid, Haptic, SheetBar, SheetFooter, SHEET_TITLE,
    upsert_project, InviteRetry, LocalStorageState,
};
use crate::crypto::{
    claim_token, claim_verifier, encrypt_padded_json, generate_key,
};
use crate::friends::friends_service::{invite_each, sender, Invitee};
use crate::participants::participants_service::{
    can_create, invite_count, same_name, taken_names, DraftParticipant,
};
use crate::participants::{use_friend_list, use_my_display_name, ParticipantsEditor};
use crate::route::Route;
use uuid::Uuid;

/// "Recreate the group" (D8): the same name and participants in a new group, so a new key and link.
#[derive(Clone, PartialEq, Debug)]
pub struct GroupPrefill {
    pub name: String,
    pub me: String,
    pub others: Vec<String>,
}

#[derive(Props, Clone, PartialEq)]
pub struct AddProjectModalProps {
    pub on_close: EventHandler<()>,
    #[props(default)]
    pub prefill: Option<GroupPrefill>,
}

#[component]
pub fn AddProjectModal(props: AddProjectModalProps) -> Element {
    crate::common::use_modal_focus("add-project-modal");
    let prefill = props.prefill.clone();
    let mut project_name = use_signal(|| prefill.as_ref().map(|p| p.name.clone()).unwrap_or_default());
    // Two steps (docs/plans/onboarding-ux.md, change 16): the project, then the people.
    let mut on_people = use_signal(|| false);
    let mut emoji: Signal<Option<String>> = use_signal(|| None);
    let mut emoji_open = use_signal(|| false);
    // The project's currency is fixed at creation - every amount in it is stored converted into
    // this one, and there is no migration that could re-price an existing ledger, so
    // `EditProjectModal` shows it read-only.
    let mut currency = use_signal(|| "EUR".to_string());
    // You are never a row: the creator is always the first participant of the batch.
    let account_name = use_my_display_name();
    let mut me_name = use_signal(|| {
        prefill.as_ref().map(|p| p.me.clone()).filter(|me| !me.is_empty()).or(account_name.clone()).unwrap_or_default()
    });
    let mut me_touched = use_signal(|| false);
    let drafts: Signal<Vec<DraftParticipant>> = use_signal(|| {
        let others = prefill.as_ref().map(|p| p.others.clone()).unwrap_or_default();
        others.into_iter().map(|name| DraftParticipant { name, friend: None }).collect()
    });
    let mut error_msg: Signal<Option<String>> = use_signal(|| None);
    let mut loading = use_signal(|| false);
    // Set once the project row exists, so a retry after a failed participants step finishes this
    // project instead of creating a second one.
    let mut created: Signal<Option<(ProjectDto, [u8; 32])>> = use_signal(|| None);
    // The creation a press left unknown, which the next press settles before anything else.
    let unsent: Signal<Option<Uuid>> = use_signal(|| None);
    let mut participant_ids = use_signal(DrawnIds::default);

    let friend_list = use_friend_list();
    let nav = use_navigator();
    let auth_ctx = use_context::<Signal<Option<AccountData>>>();
    let account_key_ctx = use_context::<Signal<Option<[u8; 32]>>>();
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let is_online = use_context::<Signal<bool>>();
    let mut invite_retry = use_context::<Signal<Option<InviteRetry>>>();
    // The server makes the creator admin; the demo seeds without an account.
    let creates_admin = auth_ctx.read().as_ref().is_some_and(|a| a.key_lifecycle) && !crate::common::persist::is_demo();

    // `me()` can land after the modal opened: fill the name then, unless it was already typed.
    use_effect(use_reactive!(|account_name| {
        if !me_touched() && me_name.peek().is_empty() {
            if let Some(name) = account_name {
                me_name.set(name);
            }
        }
    }));

    let on_submit = move |e: FormEvent| {
        e.prevent_default();

        if !is_online() {
            error_msg.set(Some(tid!("add-project-offline")));
            return;
        }

        let name_val = project_name().trim().to_string();
        if name_val.is_empty() {
            on_people.set(false);
            error_msg.set(Some(tid!("add-project-name-required")));
            return;
        }
        if !on_people() {
            error_msg.set(None);
            on_people.set(true);
            return;
        }
        let me_val = me_name().trim().to_string();
        let others = drafts();
        if !can_create(&me_val, &others) {
            return;
        }
        // Renaming yourself after adding someone can still produce a clash.
        if let Some(clash) = others.iter().find(|d| same_name(&d.name, &me_val)) {
            error_msg.set(Some(tid!("participants-duplicate", name: clash.name.clone())));
            return;
        }

        loading.set(true);
        error_msg.set(None);

        let emoji_val = emoji();
        let currency_val = currency();
        let account = auth_ctx();
        let account_key = account_key_ctx();
        let resumed = created();
        let key = generate_key();

        spawn(async move {
            // Step A - create project
            // Born with its verifier, so no one holding only the UUID can ever seed one.
            // The key is stored the moment the project exists (`add_project_fresh`): it used to
            // wait for the participants, and a failure there left a project nobody could decrypt.
            let (landed, key) = match resumed {
                Some(made) => made,
                None => {
                    let demo = crate::common::persist::is_demo();
                    let (creator_secret, creator_verifier) = new_creator_proof(account.is_none() && !demo);
                    let seal = |id, key: &[u8; 32]| {
                        Ok(CreatableProject {
                            id: Some(id),
                            payload: encrypt_padded_json(key, &new_project_payload(&name_val, &currency_val, emoji_val.as_deref()))?,
                            claim_verifier: Some(claim_verifier(key).to_vec()),
                            demo,
                            creator_verifier: creator_verifier.clone(), claim_secret_hash: None,
                        })
                    };
                    let made = match add_project_fresh(ls_ctx, Some(unsent), &key, creator_secret, seal).await {
                        Ok(made) => made,
                        Err(e) => {
                            error_msg.set(Some(e.message()));
                            loading.set(false);
                            return;
                        }
                    };
                    created.set(Some((made.project.clone(), made.key)));
                    (made.project, made.key)
                }
            };

            let project_id = landed.id;

            // Step B - create encrypted users, you first
            let names: Vec<String> =
                std::iter::once(me_val.clone()).chain(others.iter().map(|d| d.name.clone())).collect();
            let creatables = match new_participants(&key, project_id, &names, &mut participant_ids.write()) {
                Ok(v) => v,
                Err(e) => { error_msg.set(Some(e)); loading.set(false); return; }
            };

            let created_users = match add_participants(&key, creatables).await
            {
                Ok(u) => u,
                Err(e) => {
                    error_msg.set(Some(error_message(&e)));
                    loading.set(false);
                    return;
                }
            };

            // Step C - the returned order is not guaranteed, so ids are matched back by name; the
            // names were refused unless unique.
            let created_as = |name: &str| {
                created_users.iter().find(|u| {
                    decrypt_row::<UserPayload>(&key, &u.payload)
                        .map(|p| same_name(&p.name, name))
                        .unwrap_or(false)
                })
            };
            let user_id = created_as(&me_val).map(|u| u.id);

            // Step D - persist which participant this device is
            update_ls(ls_ctx, |state| upsert_project(state, project_id, user_id));

            // Step E - if authenticated, also save to DB, escrowing the key we just generated so
            // the account's other devices can open this project without the share link.
            if let Some(account) = account.as_ref() {
                // No claim label: these participants were created by this very request, so nobody
                // can be holding one, and `ensure_membership` attaches the label on the project
                // page this navigates to a line below.
                let (escrow, amk_epoch, amk_account) = crate::auth::account_key::escrow(&crate::common::read_from_ls(), account_key.as_ref(), project_id, &key);
                let escrowed = upsert_account_project(Json(UpsertAccountProject {
                    claim_tag: crate::common::claim_tags::landed_in_store(project_id, user_id, &landed),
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

                // Step F - invitations need the project and its participants to exist. The modal
                // closes whatever they return: what failed is offered again on the project page.
                let invitees: Vec<Invitee> = others
                    .iter()
                    .filter_map(|d| {
                        d.friend.clone().map(|friend| Invitee::of(friend, &key, created_as(&d.name)))
                    })
                    .collect();
                if !invitees.is_empty() {
                    let from = account_key.and_then(|ak| sender(account, &ak, &ls_ctx.peek()));
                    let unsent = invite_each(ls_ctx, project_id, &invitees, from, &key).await;
                    if !unsent.is_empty() {
                        invite_retry.set(Some(InviteRetry { project_id, unsent }));
                    }
                }
            }

            // Step G - close modal and navigate
            props.on_close.call(());
            nav.push(Route::ExpensesPage { project_id });
        });
    };

    let on_close = props.on_close;
    let typed = (project_name(), emoji(), currency(), me_touched(), drafts());
    let opened = use_hook(|| typed.clone());
    let dirty = typed != opened;
    let mut discarding = use_signal(|| false);
    let mut request_close = move || {
        if dirty {
            discarding.set(true);
        } else {
            on_close.call(());
        }
    };
    // Stable across renders: a closure built inline in a branch of the step `if` was freed by the
    // next render while the bar still held it, and the press panicked (ValueDroppedError).
    let go_back = use_callback(move |_: ()| on_people.set(false));
    let close_bar = use_callback(move |_: ()| request_close());
    let taken = taken_names(&me_name(), &[], &[]);
    let invites = invite_count(&drafts.read());
    let ready = can_create(&me_name(), &drafts.read());
    let named = !project_name().trim().is_empty();
    let (tile, tile_is_emoji) = tile_text(&project_name(), emoji().as_deref());
    let name_required = tid!("add-project-name-required");
    let name_error = error_msg().filter(|e| *e == name_required);

    rsx! {
        div {
            id: "add-project-modal",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            "data-sheet-dirty": if dirty { "true" },
            "data-step": if on_people() { "people" } else { "project" },
            aria_modal: "true",
            aria_labelledby: "add-project-modal-title",
            tabindex: "-1",
            div { class: "modal-box max-w-sm p-0 flex flex-col",
                if on_people() {
                    SheetBar {
                        close_id: "add-project-close",
                        task: true,
                        on_back: go_back,
                        h2 { id: "add-project-modal-title", class: SHEET_TITLE, {tid!("add-project-people-title")} }
                        StepDots { second: true }
                    }
                } else {
                    SheetBar {
                        close_id: "add-project-close",
                        task: true,
                        on_close: close_bar,
                        h2 { id: "add-project-modal-title", class: SHEET_TITLE, {tid!("add-project-title")} }
                        StepDots { second: false }
                    }
                }

                form { id: "add-project-fields", class: "flex flex-col flex-1 overflow-hidden", onsubmit: on_submit,
                div { class: "flex-1 overflow-y-auto px-5 pt-1 pb-4 flex flex-col gap-5",
                if let Some(err) = error_msg().filter(|e| *e != name_required) {
                    div { id: "add-project-error", role: "alert", class: "alert alert-error text-sm", "{err}" }
                }

                if !on_people() {
                    div { id: "add-project-step-project", class: "flex flex-col gap-4",
                        div { class: "flex items-end gap-3",
                            div { class: "flex flex-col items-center shrink-0",
                                span { class: "text-xs font-semibold text-base-content/70 block mb-1", {tid!("emoji-picker-label")} }
                                button {
                                    id: "add-project-emoji",
                                    r#type: "button",
                                    class: if emoji_open() { "size-11 flex items-center justify-center rounded-2xl ring-2 ring-primary" } else { "size-11 flex items-center justify-center rounded-2xl" },
                                    aria_label: format!("{}, {}", tid!("emoji-picker-label"), emoji_choice_label(&project_name(), emoji().as_deref())),
                                    aria_expanded: emoji_open(),
                                    aria_controls: "add-project-emoji-grid",
                                    onclick: move |_| {
                                        haptic(Haptic::Light);
                                        emoji_open.toggle();
                                    },
                                    span { class: "{tile_class(tile_is_emoji)} bg-base-200 text-base-content/70", aria_hidden: "true", "{tile}" }
                                }
                            }
                            div { class: "flex-1 min-w-0",
                                label { class: "text-xs font-semibold text-base-content/70 block mb-1.5", r#for: "add-project-name", {tid!("add-project-name-label")} }
                                input {
                                    id: "add-project-name",
                                    class: "input w-full",
                                    r#type: "text",
                                    enterkeyhint: "next",
                                    aria_required: "true",
                                    aria_invalid: if name_error.is_some() { "true" },
                                    aria_describedby: if name_error.is_some() { "add-project-name-error" } else { "" },
                                    placeholder: tid!("add-project-name-placeholder"),
                                    value: "{project_name}",
                                    oninput: move |e| project_name.set(e.value()),
                                }
                                if let Some(err) = name_error.clone() {
                                    p { id: "add-project-name-error", role: "alert", class: "text-xs text-error mt-1", "{err}" }
                                }
                            }
                        }
                        if emoji_open() {
                            EmojiGrid {
                                id: "add-project-emoji-grid",
                                selected: emoji(),
                                none_preview: Some(tile_text(&project_name(), None).0),
                                onpick: move |picked| {
                                    emoji.set(picked);
                                    emoji_open.set(false);
                                },
                            }
                        }
                        div { class: "flex flex-col gap-1.5",
                            label { class: "text-xs font-semibold text-base-content/70", r#for: "add-project-currency", {tid!("project-currency")} }
                            CurrencyPicker {
                                id: "add-project-currency",
                                value: currency(),
                                label: tid!("project-currency"),
                                button_class: "input w-full gap-1 font-medium cursor-pointer",
                                onchange: move |code| currency.set(code),
                            }
                            span { class: "text-xs text-base-content/70", {tid!("add-project-currency-fixed")} }
                        }
                    }
                } else {
                    div { id: "add-project-step-people", class: "flex flex-col gap-5",
                        div { class: "flex flex-col gap-1.5",
                            label { class: "text-xs font-semibold text-base-content/70", r#for: "add-project-me", {tid!("participants-you-badge")} }
                            label { class: "input w-full",
                                span { class: "w-7 h-7 rounded-full bg-secondary text-secondary-content flex items-center justify-center text-xs font-semibold flex-shrink-0", aria_hidden: "true",
                                    {crate::participants::participants_service::initial(&me_name())}
                                }
                                input {
                                    id: "add-project-me",
                                    r#type: "text",
                                    enterkeyhint: "next",
                                    aria_required: "true",
                                    autocapitalize: "words",
                                    autocomplete: "off",
                                    autocorrect: "off",
                                    spellcheck: "false",
                                    placeholder: tid!("add-project-me-placeholder"),
                                    value: "{me_name}",
                                    oninput: move |e| {
                                        me_touched.set(true);
                                        me_name.set(e.value());
                                    },
                                }
                                span { class: "badge badge-secondary badge-sm", {tid!("participants-you-badge")} }
                                if creates_admin {
                                    span { id: "add-project-admin-badge", class: "badge badge-primary badge-sm", {tid!("participants-admin-badge")} }
                                }
                            }
                        }

                        div { class: "flex flex-col gap-2",
                            div { class: "flex items-center justify-between",
                                h3 { class: "text-xs font-semibold text-base-content/70", {tid!("participants-with")} }
                                if !drafts.read().is_empty() {
                                    span { class: "badge badge-ghost badge-sm", "{drafts.read().len()}" }
                                }
                            }
                            ParticipantsEditor {
                                drafts,
                                taken,
                                friends: friend_list.friends.clone(),
                                signed_in: friend_list.signed_in,
                                id_prefix: "add-project",
                            }
                        }
                    }
                }

                } // end scrollable body
                    SheetFooter {
                        on_cancel: move |_| request_close(),
                        if on_people() {
                            button {
                                id: "add-project-submit",
                                r#type: "submit",
                                class: "btn btn-primary",
                                disabled: loading() || !ready,
                                if loading() {
                                    {tid!("creating")}
                                } else if invites > 0 {
                                    {tid!("add-project-create-invite", count: invites)}
                                } else {
                                    {tid!("create")}
                                }
                            }
                        } else {
                            button {
                                id: "add-project-next",
                                r#type: "submit",
                                class: "btn btn-primary",
                                disabled: !named,
                                {tid!("add-project-next")}
                            }
                        }
                    }
                }
            }

            div {
                class: "modal-backdrop",
                onclick: move |_| request_close(),
            }
        }
        if discarding() {
            DiscardConfirm {
                on_keep: move |_| discarding.set(false),
                on_discard: move |_| {
                    discarding.set(false);
                    on_close.call(());
                },
            }
        }
    }
}

/// Where the sheet is: two dots, the current one drawn long.
#[component]
fn StepDots(second: bool) -> Element {
    let dot = |on: bool| if on { "h-[7px] w-[18px] rounded-full bg-primary" } else { "size-[7px] rounded-full bg-base-300" };
    rsx! {
        span { class: "flex items-center gap-[5px] shrink-0 pe-1", aria_hidden: "true",
            span { class: dot(!second) }
            span { class: dot(second) }
        }
    }
}

fn new_project_payload(name: &str, currency: &str, emoji: Option<&str>) -> ProjectPayload {
    let mut payload = ProjectPayload::new_project(name.to_string(), currency.to_string(), None);
    payload.set_emoji(emoji);
    payload
}

#[cfg(test)]
mod steps {
    use super::*;
    use crate::common::test_dom::{click, form_input, listener_ids, texts};
    use dioxus::dioxus_core::VirtualDom;

    #[derive(Routable, Clone, PartialEq)]
    enum Host {
        #[route("/")]
        Sheet {},
    }

    #[component]
    fn Sheet() -> Element {
        rsx! { AddProjectModal { on_close: |_| {} } }
    }

    #[component]
    fn Harness() -> Element {
        crate::i18n::use_test_i18n();
        use_context_provider(|| Signal::new(None::<AccountData>));
        use_context_provider(|| Signal::new(None::<[u8; 32]>));
        use_context_provider(|| Signal::new(LocalStorageState::default()));
        use_context_provider(|| Signal::new(true));
        use_context_provider(|| Signal::new(None::<InviteRetry>));
        rsx! { Router::<Host> {} }
    }

    #[test]
    fn typing_on_the_second_step_and_going_back_render() {
        let mut dom = VirtualDom::new(Harness);
        let first = dom.rebuild_to_vec();
        let name = listener_ids(&first, "input")[0];
        dom.runtime().handle_event("input", form_input("Ski"), name);
        dom.render_immediate_to_vec();
        let form = listener_ids(&first, "submit")[0];
        dom.runtime().handle_event("submit", form_input(""), form);
        let second = dom.render_immediate_to_vec();
        assert!(texts(&second).iter().any(|t| t == "Participants"), "{:?}", texts(&second));
        let me = listener_ids(&second, "input")[0];
        dom.runtime().handle_event("input", form_input("Alice"), me);
        dom.render_immediate_to_vec();
        let back = listener_ids(&second, "click")[0];
        dom.runtime().handle_event("click", click(), back);
        let first_again = dom.render_immediate_to_vec();
        assert!(texts(&first_again).iter().any(|t| t == "New project"), "{:?}", texts(&first_again));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{decrypt_json, encrypt_json, generate_key};
    use shared::{ProjectPayload, User, UserPayload};
    use uuid::Uuid;

    fn make_creatable_project(
        key: &[u8; 32],
        name: &str,
        description: Option<&str>,
        currency: &str,
    ) -> Result<CreatableProject, String> {
        Ok(CreatableProject {
            id: Some(Uuid::new_v4()),
            payload: encrypt_json(key, &ProjectPayload {
                name: name.to_string(),
                currency: currency.to_string(),
                description: description.map(|d| d.to_string()),
                status: None,
                extra: Default::default(),
            })?,
            claim_verifier: Some(claim_verifier(key).to_vec()),
            demo: false,
            creator_verifier: None, claim_secret_hash: None,
        })
    }

    fn test_key() -> [u8; 32] {
        [0x42u8; 32]
    }

    fn make_user(key: &[u8; 32], id: i32, name: &str) -> User {
        User {
            id,
            payload: encrypt_json(key, &UserPayload { name: name.to_string(), removed: false, extra: Default::default() }).unwrap(),
            ..Default::default()
        }
    }

    #[test]
    fn a_new_project_is_born_with_the_picked_emoji_or_none() {
        let picked = new_project_payload("Ski", "EUR", Some("🎿"));
        assert_eq!(picked.emoji().as_deref(), Some("🎿"));
        assert_eq!(picked.description, None);
        assert_eq!(new_project_payload("Ski", "EUR", None).extra.get("emoji"), None);
        assert!(picked.gains_debit_receiver() && !picked.predates_gain_rule());
    }

    #[test]
    fn project_fields_roundtrip() {
        let key = test_key();
        let cp = make_creatable_project(&key, "Vacances", Some("Paris 2025"), "EUR").unwrap();
        let pp: ProjectPayload = decrypt_json(&key, &cp.payload).unwrap();
        assert_eq!(pp.name, "Vacances");
        assert_eq!(pp.currency, "EUR");
        assert_eq!(pp.description.unwrap(), "Paris 2025");
    }

    #[test]
    fn project_no_description_yields_none() {
        let key = test_key();
        let cp = make_creatable_project(&key, "Trip", None, "USD").unwrap();
        let pp: ProjectPayload = decrypt_json(&key, &cp.payload).unwrap();
        assert!(pp.description.is_none());
        assert_eq!(pp.name, "Trip");
    }

    #[test]
    fn project_wrong_key_fails() {
        let key = test_key();
        let cp = make_creatable_project(&key, "Secret", None, "EUR").unwrap();
        let mut bad = key;
        bad[0] ^= 0xFF;
        assert!(decrypt_json::<ProjectPayload>(&bad, &cp.payload).is_err());
    }

    #[test]
    fn project_currency_roundtrip() {
        let key = test_key();
        let cp = make_creatable_project(&key, "x", None, "GBP").unwrap();
        let pp: ProjectPayload = decrypt_json(&key, &cp.payload).unwrap();
        assert_eq!(pp.currency, "GBP");
    }

    #[test]
    fn user_name_roundtrip() {
        let key = test_key();
        let pid = Uuid::nil();
        let cu = crate::entity_ids::new_participant(&key, pid, "Alice".into()).unwrap();
        let up: UserPayload = decrypt_json(&key, &cu.payload).unwrap();
        assert_eq!(up.name, "Alice");
        assert_eq!(cu.project_id, pid);
    }

    #[test]
    fn user_wrong_key_fails() {
        let key = test_key();
        let cu = crate::entity_ids::new_participant(&key, Uuid::nil(), "Alice".into()).unwrap();
        let mut bad = key;
        bad[1] ^= 0xAB;
        assert!(decrypt_json::<UserPayload>(&bad, &cu.payload).is_err());
    }

    #[test]
    fn me_lookup_finds_correct_user() {
        let key = test_key();
        let users = [make_user(&key, 1, "Alice"),
            make_user(&key, 2, "Bob"),
            make_user(&key, 3, "Charlie")];
        let found = users.iter().find(|u| {
            decrypt_json::<UserPayload>(&key, &u.payload)
                .map(|p| p.name.to_lowercase() == "bob")
                .unwrap_or(false)
        });
        assert_eq!(found.unwrap().id, 2);
    }

    #[test]
    fn me_lookup_case_insensitive() {
        let key = test_key();
        let users = [make_user(&key, 7, "Jean-Pierre")];
        let found = users.iter().find(|u| {
            decrypt_json::<UserPayload>(&key, &u.payload)
                .map(|p| p.name.to_lowercase() == "jean-pierre")
                .unwrap_or(false)
        });
        assert_eq!(found.unwrap().id, 7);
    }

    #[test]
    fn me_lookup_no_match_returns_none() {
        let key = test_key();
        let users = [make_user(&key, 1, "Alice")];
        let found = users.iter().find(|u| {
            decrypt_json::<UserPayload>(&key, &u.payload)
                .map(|p| p.name.to_lowercase() == "unknown")
                .unwrap_or(false)
        });
        assert!(found.is_none());
    }

    #[test]
    fn generate_key_produces_unique_keys() {
        let k1 = generate_key();
        let k2 = generate_key();
        assert_ne!(k1, k2);
    }
}
