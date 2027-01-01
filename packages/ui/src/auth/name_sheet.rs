use api::auth::auth_controller::{me, update_display_name};
use dioxus::fullstack::Json;
use dioxus::prelude::*;
use shared::{Account, UpdateDisplayName};

use crate::common::{error_message, recent, SheetBar, SheetFooter, SHEET_TITLE};
use crate::friends::{shown_name::shown_name, FriendsStore};
use crate::tid;

/// The user's own name, given at sign-up. Saved, it is owed again to every friend, and the friends
/// read it asks for sends it.
#[component]
pub fn NameSheet(name: String, on_close: EventHandler<()>) -> Element {
    crate::common::use_modal_focus("name-sheet");
    let mut auth_ctx = use_context::<Signal<Option<Account>>>();
    let account_key = use_context::<Signal<Option<[u8; 32]>>>();
    let friends = use_context::<FriendsStore>();
    let before = name.clone();
    let mut typed = use_signal(move || name);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let same = typed().trim() == before.trim();
    let empty = typed().trim().is_empty();
    let hidden = !empty && shown_name(&typed()).is_none();

    let save = move |e: Event<FormData>| {
        e.prevent_default();
        if busy() || same || empty {
            return;
        }
        let (Some(key), Some(account)) = (account_key(), auth_ctx.peek().clone()) else {
            error.set(Some(tid!("friends-no-account-key")));
            return;
        };
        spawn(async move {
            busy.set(true);
            error.set(None);
            let name = typed.peek().trim().to_string();
            match rename(&account, &key, &name).await {
                Ok(display_name) => {
                    if let Some(a) = auth_ctx.write().as_mut().filter(|a| a.id == account.id) {
                        a.display_name = display_name;
                    }
                    recent::forget_all();
                    friends.ask(false);
                    on_close.call(());
                }
                Err(e) => {
                    error.set(Some(error_message(&e)));
                    if let Ok(Some(fresh)) = me().await {
                        let opens = crate::crypto::decrypt(&key, &fresh.display_name).is_ok();
                        if let Some(a) = auth_ctx.write().as_mut().filter(|a| opens && a.id == fresh.id) {
                            a.display_name = fresh.display_name;
                        }
                    }
                }
            }
            busy.set(false);
        });
    };

    rsx! {
        div {
            id: "name-sheet",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "name-sheet-title",
            tabindex: "-1",
            div { class: "modal-box max-w-md p-0 flex flex-col",
                SheetBar { close_id: "name-sheet-close", task: true, on_close,
                    h2 { id: "name-sheet-title", class: SHEET_TITLE, {tid!("settings-name-title")} }
                }
                form { class: "flex flex-col flex-1 min-h-0", onsubmit: save,
                    div { class: "flex-1 overflow-y-auto px-5 pt-1 pb-4 flex flex-col gap-2",
                        input {
                            id: "name-sheet-name",
                            class: "input w-full",
                            r#type: "text",
                            aria_labelledby: "name-sheet-title",
                            aria_describedby: "name-sheet-hint",
                            autocomplete: "name",
                            autocapitalize: "words",
                            autocorrect: "off",
                            spellcheck: "false",
                            enterkeyhint: "done",
                            autofocus: true,
                            required: true,
                            value: "{typed}",
                            oninput: move |e| typed.set(e.value()),
                        }
                        p {
                            id: "name-sheet-hint",
                            role: "status",
                            class: if hidden { "text-sm text-error wrap-anywhere" } else { "text-sm text-base-content/70 wrap-anywhere" },
                            if hidden { {tid!("name-not-shown")} } else { {tid!("name-shared-hint")} }
                        }
                        if let Some(err) = error() {
                            p { role: "alert", class: "text-sm text-error", "{err}" }
                        }
                    }
                    SheetFooter {
                        on_cancel: on_close,
                        button {
                            id: "name-sheet-save",
                            r#type: "submit",
                            class: "btn btn-primary",
                            disabled: busy() || same || empty || hidden,
                            {tid!("save")}
                        }
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| on_close.call(()) }
        }
    }
}

async fn rename(account: &Account, key: &[u8; 32], name: &str) -> Result<shared::EncryptedPair, ServerFnError> {
    let display_name = crate::crypto::encrypt_padded_json(key, &name.to_string()).map_err(ServerFnError::new)?;
    let (amk_epoch, amk_account) = crate::auth::account_key::amk_named_for(key)?;
    let sent = update_display_name(Json(UpdateDisplayName {
        display_name: display_name.clone(),
        expected_iv: account.display_name.iv.clone(),
        amk_epoch,
        amk_account,
    }))
    .await;
    crate::auth::account_key::note(&sent);
    sent.map(|_| display_name)
}
