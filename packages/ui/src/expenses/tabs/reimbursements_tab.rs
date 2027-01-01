use dioxus::prelude::*;
use crate::tid;
use shared::{PaymentMethod, ProjectStatus, ReimbursementSuggestion, User};

use crate::ids::{Directory, ParticipantId};

use crate::{
    common::{
        copy_text, haptic, initials, user_color_class, Avatar, Callout, Flash, Haptic,
        ProjectKey, SheetBar, Tone, SHEET_TITLE,
    },
    decrypted::{decrypt_user, DecryptedUser},
    icons::RightArrowIcon,
    payment_methods::{method_display_name, method_kind_name},
};

#[derive(PartialEq, Props, Clone)]
pub struct ReimbursementsTabProps {
    pub suggestions: Vec<ReimbursementSuggestion<ParticipantId>>,
    pub users: Vec<User>,
    pub directory: Directory,
    pub currency: String,
    pub project_status: ProjectStatus,
    pub read_only: bool,
    /// The participant this device is. `None` renders every row the same, with no way to pay.
    pub stored_user_id: Option<ParticipantId>,
    pub on_reimburse: EventHandler<ReimbursementSuggestion<ParticipantId>>,
}

#[component]
pub fn ReimbursementsTab(props: ReimbursementsTabProps) -> Element {
    let key_ctx = use_context::<ProjectKey>().0;

    if props.suggestions.is_empty() {
        return rsx! {
            div { class: "flex flex-col items-center gap-2 py-12 text-base-content/70",
                crate::common::SettledMascot {}
                span { class: "font-bold text-base-content", {tid!("reimbursements-empty-title")} }
                span { class: "text-sm text-center",
                    {tid!("reimbursements-empty-hint")}
                }
            }
        };
    }

    let is_mine = |s: &ReimbursementSuggestion<ParticipantId>| Some(s.user_id_debtor) == props.stored_user_id;
    let mine: Vec<ReimbursementSuggestion<ParticipantId>> =
        props.suggestions.iter().filter(|s| is_mine(s)).cloned().collect();
    let others: Vec<ReimbursementSuggestion<ParticipantId>> =
        props.suggestions.iter().filter(|s| !is_mine(s)).cloned().collect();
    let editable = !props.read_only && props.project_status != ProjectStatus::Archived;
    let key = key_ctx();

    let row = |suggestion: &ReimbursementSuggestion<ParticipantId>, highlighted: bool| {
        let find = |id: ParticipantId| props.users.iter().find(|u| props.directory.participant(u.id) == id);
        // "?" covers all three misses: unknown user, no key, undecryptable payload.
        let decrypted = |u: Option<&User>| -> Option<DecryptedUser> {
            u.zip(key).and_then(|(u, k)| decrypt_user(&k, &props.directory, u).ok())
        };
        let debtor = decrypted(find(suggestion.user_id_debtor));
        let payer = decrypted(find(suggestion.user_id_payer));
        let name_or_unknown = |u: &Option<DecryptedUser>| {
            u.as_ref().map(|d| d.name.clone()).unwrap_or_else(|| "?".to_string())
        };
        let debtor_name = name_or_unknown(&debtor);
        let payer_name = name_or_unknown(&payer);
        let debtor_initials = initials(&debtor_name);
        let payer_initials = initials(&payer_name);
        let debtor_color = debtor.as_ref().map(|u| user_color_class(u.id.legacy_row().unwrap_or_default())).unwrap_or("bg-neutral text-neutral-content");
        let payer_color = payer.as_ref().map(|u| user_color_class(u.id.legacy_row().unwrap_or_default())).unwrap_or("bg-neutral text-neutral-content");
        let amount = crate::common::amount(suggestion.amount, &props.currency);
        let record_label = format!(
            "{}, {}, {amount}",
            tid!("reimbursement-record"),
            tid!("reimbursement-owes", debtor: debtor_name.clone(), creditor: payer_name.clone())
        );
        let suggestion_clone = suggestion.clone();
        let payer_methods = payer.as_ref().map(|p| p.payment_methods.clone()).unwrap_or_default();
        // The claimant's own name, not the participant's: the methods are exactly as
        // trustworthy as the claim, and this is what lets the debtor notice a stranger
        // behind a friend's participant.
        let shared_by =
            payer.as_ref().and_then(|p| p.claim_name.clone()).unwrap_or_else(|| payer_name.clone());
        let card_class = if highlighted {
            "bg-primary/5 border border-primary/30 rounded-box shadow-soft p-4 flex flex-wrap items-center gap-3"
        } else {
            "bg-base-100 rounded-box shadow-soft p-4 flex flex-wrap items-center gap-3"
        };
        rsx! {
            li { key: "{suggestion.user_id_debtor:?}-{suggestion.user_id_payer:?}", class: "{card_class}",
                div { class: "flex items-center gap-1 shrink-0",
                    Avatar { initials: debtor_initials, color_class: debtor_color.to_string() }
                    RightArrowIcon {}
                    Avatar { initials: payer_initials, color_class: payer_color.to_string() }
                }

                div { class: "flex-1 min-w-0", flex_basis: "7rem",
                    p { class: "text-sm font-medium break-words", {tid!("reimbursement-owes", debtor: debtor_name.clone(), creditor: payer_name.clone())} }
                    p { class: "text-xs font-semibold text-base-content/70 uppercase tabular-nums", "{amount}" }
                }
                if editable && highlighted && !payer_methods.is_empty() {
                    PayButton {
                        id: format!("reimbursement-pay-{}-{}", suggestion.user_id_debtor.legacy_row().unwrap_or_default(), suggestion.user_id_payer.legacy_row().unwrap_or_default()),
                        creditor_name: payer_name.clone(),
                        shared_by,
                        amount: amount.clone(),
                        methods: payer_methods,
                    }
                }
                if editable {
                    button {
                        r#type: "button",
                        class: "btn btn-sm btn-primary",
                        title: tid!("reimbursement-add"),
                        aria_label: record_label.clone(),
                        onclick: move |_| props.on_reimburse.call(suggestion_clone.clone()),
                        {tid!("reimbursement-record")}
                    }
                }
            }
        }
    };

    rsx! {
        div { class: "flex flex-col gap-4",
            if !mine.is_empty() {
                section { class: "flex flex-col gap-2",
                    h2 { class: "text-xs font-semibold uppercase tracking-wide text-primary px-1",
                        {tid!("reimbursements-mine-title")}
                    }
                    ul { class: "flex flex-col gap-3",
                        {mine.iter().map(|suggestion| row(suggestion, true))}
                    }
                }
            }
            if !others.is_empty() {
                section { class: "flex flex-col gap-2",
                    if !mine.is_empty() {
                        h2 { class: "text-xs font-semibold uppercase tracking-wide text-base-content/60 px-1",
                            {tid!("reimbursements-others-title")}
                        }
                    }
                    ul { class: "flex flex-col gap-3",
                        {others.iter().map(|suggestion| row(suggestion, false))}
                    }
                }
            }
        }
    }
}

#[derive(PartialEq, Props, Clone)]
struct PayButtonProps {
    id: String,
    creditor_name: String,
    shared_by: String,
    amount: String,
    methods: Vec<PaymentMethod>,
}

/// Opens the creditor's shared payment methods in a modal, each with a copy button. Copy only:
/// no wallet exposes a link a third-party app may build (see docs/research/payment-handoff.md),
/// so the debtor pays in their own app and comes back to record the transfer. A modal rather
/// than a dropdown because the trigger sits mid-row on a phone, where an anchored menu has no
/// side to open on.
#[component]
fn PayButton(props: PayButtonProps) -> Element {
    let mut open = use_signal(|| false);

    rsx! {
        button {
            id: props.id.clone(),
            r#type: "button",
            class: "btn btn-sm btn-soft btn-primary",
            aria_label: tid!("reimbursement-pay-title", name: props.creditor_name.clone()),
            onclick: move |_| {
                haptic(Haptic::Light);
                open.set(true);
            },
            {tid!("reimbursement-pay-with")}
        }
        if open() {
            PayMethodsSheet { pay: props.clone(), on_close: move |_| open.set(false) }
        }
    }
}

#[component]
fn PayMethodsSheet(pay: PayButtonProps, on_close: EventHandler<()>) -> Element {
    crate::common::use_modal_focus("pay-methods-sheet");
    let mut flash = use_context::<Signal<Option<Flash>>>();

    rsx! {
            div {
                id: "pay-methods-sheet",
                class: "modal modal-open modal-bottom sm:modal-middle",
                role: "dialog",
                aria_modal: "true",
                aria_labelledby: "pay-methods-title",
                tabindex: "-1",
                div { class: "modal-box max-w-sm p-0 flex flex-col",
                    SheetBar { close_id: "pay-methods-close", on_close,
                        h2 { id: "pay-methods-title", class: SHEET_TITLE,
                            {tid!("reimbursement-pay-title", name: pay.creditor_name.clone())}
                        }
                    }
                    div { class: "flex-1 overflow-y-auto px-5 pt-1 pb-6 flex flex-col gap-3",
                        p { class: "text-2xl font-bold text-primary", "{pay.amount}" }
                        Callout { tone: Tone::Warning, title: tid!("reimbursement-pay-shared-by-title", name: pay.shared_by.clone()),
                            {tid!("reimbursement-pay-check-recipient")}
                        }
                        ul { class: "list bg-base-200 rounded-box",
                            for method in pay.methods.iter() {
                                {
                                    let value = method.value.clone();
                                    let name = method_display_name(method);
                                    let kind = method_kind_name(method);
                                    let label = method.label.clone().filter(|l| kind.is_some() && !l.trim().is_empty());
                                    rsx! {
                                        li { class: "list-row items-center",
                                            div { class: "list-col-grow min-w-0 flex flex-col gap-0.5",
                                                span { class: "text-xs font-semibold text-base-content/70",
                                                    {kind.unwrap_or_else(|| name.clone())}
                                                    if let Some(label) = label {
                                                        span { class: "font-normal", " · {label}" }
                                                    }
                                                }
                                                span { class: "font-mono text-sm break-all select-all", "{method.value}" }
                                            }
                                            button {
                                                r#type: "button",
                                                class: "btn btn-sm btn-ghost",
                                                aria_label: tid!("payment-method-copy", name: name.clone()),
                                                onclick: move |_| {
                                                    let value = value.clone();
                                                    spawn(async move {
                                                        if copy_text(&value).await {
                                                            flash.set(Some(Flash::ok(tid!("payment-method-copied"))));
                                                        } else {
                                                            flash.set(Some(Flash::err(tid!("payment-method-copy-failed"))));
                                                        }
                                                    });
                                                },
                                                {tid!("copy")}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
            }
    }
}
