use dioxus::prelude::*;
use crate::tid;
use shared::Account as AccountData;

use crate::common::{Flash, LocalStorageState, NativeClipboardReader, SheetBar, SheetFooter, SHEET_TITLE};
use crate::projects::import_tricount::import_tricount;
use crate::route::Route;

#[derive(Props, Clone, PartialEq)]
pub struct ImportTricountModalProps {
    pub on_close: EventHandler<()>,
}

#[component]
pub fn ImportTricountModal(props: ImportTricountModalProps) -> Element {
    crate::common::use_modal_focus("import-tricount-modal");
    let mut tricount_key = use_signal(String::new);
    let mut error_msg: Signal<Option<String>> = use_signal(|| None);
    let mut loading = use_signal(|| false);
    // The creation a press left unknown, which the next press settles before anything else.
    let unsent: Signal<Option<uuid::Uuid>> = use_signal(|| None);

    // WebView only: a native paste (long-press → Coller) never reaches oninput there. On web
    // oninput already fires on paste, and this listener would need eval - CSP-blocked
    // (`common::web_dom`).
    #[cfg(not(target_arch = "wasm32"))]
    use_effect(move || {
        spawn(async move {
            let mut eval = document::eval(
                r#"(function(){var i=document.getElementById('tricount-link-input');if(!i)return;i.addEventListener('paste',function(e){var t=(e.clipboardData||window.clipboardData).getData('text/plain');if(t)dioxus.send(t);});})()"#,
            );
            while let Ok(val) = eval.recv::<serde_json::Value>().await {
                if let Some(text) = val.as_str() {
                    let text = text.trim().to_string();
                    if !text.is_empty() {
                        tricount_key.set(text);
                        error_msg.set(None);
                    }
                }
            }
        });
    });

    let clipboard_ctx = use_context::<Option<NativeClipboardReader>>();

    let nav = use_navigator();
    let auth_ctx = use_context::<Signal<Option<AccountData>>>();
    let account_key_ctx = use_context::<Signal<Option<[u8; 32]>>>();
    let ls_ctx = use_context::<Signal<LocalStorageState>>();

    let mut flash = use_context::<Signal<Option<Flash>>>();

    let on_submit = move |e: FormEvent| {
        e.prevent_default();
        let key_input = tricount_key().trim().to_string();
        if key_input.is_empty() {
            error_msg.set(Some(tid!("import-tricount-key-required")));
            return;
        }
        loading.set(true);
        error_msg.set(None);

        let is_auth = auth_ctx().is_some();
        let account_key = account_key_ctx();

        spawn(async move {
            match import_tricount(ls_ctx, unsent, key_input, is_auth, account_key).await {
                Ok((project_id, unfinished)) => {
                    if let Some(message) = unfinished {
                        flash.set(Some(Flash::err(message)));
                    }
                    props.on_close.call(());
                    nav.push(Route::ExpensesPage { project_id });
                }
                Err(message) => {
                    error_msg.set(Some(message));
                    loading.set(false);
                }
            }
        });
    };

    let on_close = props.on_close;

    rsx! {
        div {
            id: "import-tricount-modal",
            class: "modal modal-open modal-bottom sm:modal-middle",
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "import-tricount-modal-title",
            tabindex: "-1",
            div { class: "modal-box max-w-sm p-0 flex flex-col",
                SheetBar { close_id: "import-tricount-close", task: true, on_close,
                    h2 { id: "import-tricount-modal-title", class: SHEET_TITLE, {tid!("projects-import-tricount")} }
                }
                form { class: "flex flex-col flex-1 overflow-hidden", onsubmit: on_submit,
                    div { class: "flex-1 overflow-y-auto px-5 pt-1 pb-4 flex flex-col gap-4",
                        if let Some(err) = error_msg() {
                            div { role: "alert", class: "alert alert-error text-sm", "{err}" }
                        }
                        fieldset { class: "fieldset",
                            label { class: "fieldset-legend", r#for: "tricount-link-input", {tid!("import-tricount-link-label")} }
                            div { class: "join w-full",
                                input {
                                    id: "tricount-link-input",
                                    class: "input join-item flex-1 min-w-0",
                                    r#type: "text",
                                    inputmode: "url",
                                    autocapitalize: "off",
                                    autocorrect: "off",
                                    spellcheck: "false",
                                    placeholder: "https://tricount.com/AbCdEf123",
                                    value: "{tricount_key}",
                                    oninput: move |e| tricount_key.set(e.value()),
                                }
                                button {
                                    id: "paste-btn",
                                    r#type: "button",
                                    class: "btn btn-outline join-item shrink-0",
                                    onclick: move |_| {
                                        match &clipboard_ctx {
                                            Some(reader) => {
                                                if let crate::common::ClipboardRead::Text(text) = reader() {
                                                    let text = text.trim().to_string();
                                                    if !text.is_empty() {
                                                        tricount_key.set(text);
                                                        error_msg.set(None);
                                                    }
                                                }
                                            }
                                            None => {
                                                spawn(async move {
                                                    #[cfg(target_arch = "wasm32")]
                                                    let pasted = crate::common::web_dom::read_clipboard()
                                                        .await;
                                                    #[cfg(not(target_arch = "wasm32"))]
                                                    let pasted = document::eval(
                                                            crate::common::READ_CLIPBOARD_JS,
                                                        )
                                                        .await
                                                        .ok()
                                                        .and_then(|v| v.as_str().map(str::to_string));
                                                    if let Some(text) = pasted {
                                                        let text = text.trim().to_string();
                                                        if !text.is_empty() {
                                                            tricount_key.set(text);
                                                            error_msg.set(None);
                                                        }
                                                    }
                                                });
                                            }
                                        }
                                    },
                                    {tid!("paste")}
                                }
                            }
                        }
                    }
                    SheetFooter {
                        on_cancel: props.on_close,
                        button {
                            id: "import-tricount-submit",
                            r#type: "submit",
                            class: "btn btn-primary",
                            disabled: loading(),
                            if loading() { {tid!("importing")} } else { {tid!("import")} }
                        }
                    }
                }
            }
            div { class: "modal-backdrop", onclick: move |_| props.on_close.call(()) }
        }
    }
}
