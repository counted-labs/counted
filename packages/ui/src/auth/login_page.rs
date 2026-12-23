use api::auth::auth_controller::resend_verification;
use dioxus::fullstack::Json;
use dioxus::prelude::*;
use crate::tid;
use shared::{Account, ResendVerificationPayload};

use crate::{
    auth::credentials::{remember_account_key, sign_in},
    common::{error_key, error_message, is_email_not_verified, next_paint, AppHeader, LocalStorageState},
    i18n::current_lang,
    preferences::sync_personal_project,
    route::Route,
};

#[component]
pub fn LoginPage() -> Element {
    let demo = crate::demo::use_demo_mode();
    rsx! {
        if demo {
            crate::demo::DemoSignInBlocked {}
        } else {
            LoginForm {}
        }
    }
}

#[component]
fn LoginForm() -> Element {
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut error_msg: Signal<Option<String>> = use_signal(|| None);
    let mut rejected = use_signal(|| false);
    let mut loading = use_signal(|| false);
    let mut unverified = use_signal(|| false);
    let mut resend_loading = use_signal(|| false);
    let mut resend_done = use_signal(|| false);
    let mut undoable = use_signal(|| false);
    let mut undoing = use_signal(|| false);
    let mut undo_held = use_signal(|| false);
    let mut securing_recovery: Signal<Option<bool>> = use_signal(|| None);
    let mut flash = use_context::<Signal<Option<crate::common::Flash>>>();

    let nav = use_navigator();
    let mut auth_ctx = use_context::<Signal<Option<Account>>>();
    let mut account_enc_key_ctx = use_context::<Signal<Option<[u8; 32]>>>();
    let mut ls_ctx = use_context::<Signal<LocalStorageState>>();

    let on_submit = move |e: FormEvent| {
        e.prevent_default();
        let email_val = email();
        let password_val = password();
        let lang = current_lang();

        async move {
            loading.set(true);
            error_msg.set(None);
            rejected.set(false);
            unverified.set(false);
            undoable.set(false);
            securing_recovery.set(None);
            resend_done.set(false);
            // Two Argon2id derivations run before the request now; without a paint in between
            // the spinner never shows.
            next_paint().await;

            match sign_in(email_val, &password_val, lang).await {
                Ok((account, account_key)) => {
                    ls_ctx.set(remember_account_key(&account, &account_key));
                    let account = sync_personal_project(account, account_key, ls_ctx).await;

                    account_enc_key_ctx.set(Some(account_key));
                    auth_ctx.set(Some(account));
                    nav.push("/");
                }
                Err(e) => {
                    // Matched on the error, not on the rendered text: that text is translated, so
                    // a `contains(EMAIL_NOT_VERIFIED)` would only ever match in English.
                    if is_email_not_verified(&e) {
                        unverified.set(true);
                        error_msg.set(None);
                    } else if error_key(&e) == "login-reset-undoable" {
                        undoable.set(true);
                        error_msg.set(None);
                    } else {
                        rejected.set(error_key(&e) == "error-invalid-credentials");
                        securing_recovery.set(crate::auth::account_key::securing_has_recovery_key(&e));
                        error_msg.set(Some(error_message(&e)));
                    }
                    loading.set(false);
                }
            }
        }
    };

    // Docs/plans/key-lifecycle.md §6.3: the password a recent reset replaced brings the account back.
    let on_undo = move |_| {
        let (email_val, password_val) = (email(), password());
        spawn(async move {
            undoing.set(true);
            next_paint().await;
            match crate::auth::recovery_flow::undo_reset(email_val, &password_val, move || undo_held.set(true)).await {
                Ok((account, account_key)) => {
                    ls_ctx.set(remember_account_key(&account, &account_key));
                    account_enc_key_ctx.set(Some(account_key));
                    auth_ctx.set(Some(account));
                    flash.set(Some(crate::common::Flash::ok(tid!("reset-undone"))));
                    nav.push("/");
                }
                Err(e) => {
                    undoable.set(false);
                    error_msg.set(Some(error_message(&e)));
                }
            }
            undoing.set(false);
            undo_held.set(false);
        });
    };

    let on_resend = move |_| {
        let email_val = email();
        async move {
            resend_loading.set(true);
            resend_done.set(false);
            match resend_verification(Json(ResendVerificationPayload { email: email_val, lang: crate::i18n::try_current_lang() })).await {
                Ok(()) => resend_done.set(true),
                Err(e) => error_msg.set(Some(error_message(&e))),
            }
            resend_loading.set(false);
        }
    };

    rsx! {
        div { class: "container app-container bg-base-100 p-4 max-w-md w-full mx-auto flex flex-col gap-5 overflow-auto pb-24",
            AppHeader { title: tid!("login-title"), back_button_route: Route::ProjectsPage {} }

            if let Some(err) = error_msg() {
                div { id: "login-error", role: "alert", class: "alert alert-error flex flex-col items-start gap-2",
                    span { "{err}" }
                    if let Some(recovery) = securing_recovery() {
                        span { id: "login-securing-finish", class: "text-sm", {tid!("login-securing-finish")} }
                        Link { id: "login-securing-way-out", class: "btn btn-sm", to: Route::ForgotPasswordPage {},
                            if recovery {
                                {tid!("login-securing-recovery")}
                            } else {
                                {tid!("login-securing-reset")}
                            }
                        }
                    }
                }
            }

            // An unverified address now fails like a wrong password (audit 2026-10-19 M6), so a
            // refused login offers the link again too.
            if unverified() || rejected() {
                div { role: "alert", class: "alert alert-warning flex flex-col items-start gap-2",
                    if unverified() {
                        p { {tid!("login-unverified")} }
                    } else {
                        p { {tid!("login-maybe-unverified")} }
                    }
                    if resend_done() {
                        p { class: "text-sm font-medium", {tid!("login-resend-sent")} }
                    } else {
                        button {
                            class: "btn btn-sm btn-outline",
                            r#type: "button",
                            disabled: resend_loading(),
                            onclick: on_resend,
                            if resend_loading() {
                                span { class: "loading loading-spinner loading-sm", role: "status", aria_label: tid!("loading") }
                                {tid!("login-resending")}
                            } else {
                                {tid!("login-resend")}
                            }
                        }
                    }
                }
            }

            if undoable() {
                div { id: "login-undoable", role: "alert", class: "alert alert-warning flex flex-col items-start gap-2",
                    p { {tid!("login-reset-undoable")} }
                    if undo_held() {
                        p { id: "login-undo-pending", role: "status", class: "flex items-center gap-2 text-sm",
                            crate::icons::ClockIcon {}
                            {tid!("expense-pending")}
                        }
                    }
                    button {
                        id: "login-undo-reset",
                        class: "btn btn-sm btn-outline",
                        r#type: "button",
                        disabled: undoing(),
                        onclick: on_undo,
                        {tid!("login-undo-reset")}
                    }
                }
            }

            form { class: "flex flex-col gap-4", onsubmit: on_submit,
                fieldset { class: "fieldset",
                    label { class: "fieldset-legend", r#for: "login-email", {tid!("field-email")} }
                    input {
                        id: "login-email",
                        class: "input w-full",
                        r#type: "email",
                        enterkeyhint: "next",
                        required: true,
                        placeholder: tid!("field-email-placeholder"),
                        autocomplete: "email",
                        aria_invalid: if rejected() { "true" },
                        aria_describedby: if error_msg().is_some() { "login-error" },
                        value: "{email}",
                        oninput: move |e| email.set(e.value()),
                    }

                    label { class: "fieldset-legend", r#for: "login-password", {tid!("field-password")} }
                    input {
                        id: "login-password",
                        class: "input w-full",
                        r#type: "password",
                        required: true,
                        placeholder: tid!("login-password-placeholder"),
                        autocomplete: "current-password",
                        aria_invalid: if rejected() { "true" },
                        aria_describedby: if error_msg().is_some() { "login-error" },
                        value: "{password}",
                        oninput: move |e| password.set(e.value()),
                    }
                    Link { id: "login-forgot", class: "link link-primary text-sm mt-1", to: Route::ForgotPasswordPage {}, {tid!("login-forgot")} }
                }
                button {
                    id: "login-submit",
                    class: "btn btn-primary w-full",
                    r#type: "submit",
                    disabled: loading(),
                    if loading() {
                        span { class: "loading loading-spinner loading-sm", role: "status", aria_label: tid!("loading") }
                        {tid!("login-submitting")}
                    } else {
                        {tid!("login-submit")}
                    }
                }
            }

            div { class: "divider" }
            p { class: "text-center text-sm",
                {tid!("login-no-account")}
                " "
                Link {
                    class: "link link-primary",
                    to: Route::RegisterPage {},
                    {tid!("register-submit")}
                }
            }
        }
    }
}
