//! The JSON import from the projects list: the menu, the reading, the summary, the writing
//! (docs/plans/json-import.md §4).

use dioxus::prelude::*;
use shared::Account as AccountData;
use uuid::Uuid;

use crate::common::{copy_text, ClipboardRead, Flash, ImportResume, LocalStorageState, NativeClipboardReader};
use crate::projects::import_json::{ImportPlan, Problem, Refusal, PROMPT};
use crate::projects::import_source::{pick_json, plan_off_thread, read_clipboard, Read, Source};
use crate::projects::import_tricount::{fetch_plan, plan_digest};
use crate::projects::import_view::refusal_text;
use crate::projects::import_write::{create_from_plan, finish_import, new_resume, prime_cache, resume_import, source_digest, ImportFailure};
use crate::route::Route;
use crate::tid;

#[derive(Debug, Clone, PartialEq)]
pub enum Stage {
    Closed,
    Menu,
    Reading,
    Check { plan: ImportPlan, source: Source, error: Option<String> },
    Sending { plan: ImportPlan, sent: usize },
    Problems { shown: Vec<Problem>, total: usize, source: Source },
    Refused { message: String, source: Source, tricount: bool },
}

pub fn after_planning(planned: Result<ImportPlan, Refusal>, source: Source) -> Stage {
    match planned {
        Ok(plan) => Stage::Check { plan, source, error: None },
        Err(Refusal::Problems { shown, total }) => Stage::Problems { shown, total, source },
        Err(refusal) => Stage::Refused {
            message: refusal_text(&refusal).unwrap_or_default(),
            source,
            tricount: refusal == Refusal::TricountLink,
        },
    }
}

/// An unfinished import this device started, being resumed from the project page.
#[derive(Clone)]
struct Resuming {
    project_id: Uuid,
    key: [u8; 32],
    record: ImportResume,
    on_done: EventHandler<()>,
}

#[derive(Clone, Copy, PartialEq)]
pub struct JsonImport {
    pub stage: Signal<Stage>,
    pub clear_clipboard: Signal<bool>,
    digest: Signal<Option<String>>,
    resuming: Signal<Option<Resuming>>,
    unsent: Signal<Option<Uuid>>,
    native_clipboard: Signal<Option<NativeClipboardReader>>,
    online: Signal<bool>,
    flash: Signal<Option<Flash>>,
    auth: Signal<Option<AccountData>>,
    account_key: Signal<Option<[u8; 32]>>,
    ls_ctx: Signal<LocalStorageState>,
    /// The page's scope: a sheet that starts a task unmounts as the stage moves on, and would take
    /// the task with it.
    owner: ScopeId,
}

pub fn use_json_import() -> JsonImport {
    let native = use_context::<Option<NativeClipboardReader>>();
    JsonImport {
        stage: use_signal(|| Stage::Closed),
        clear_clipboard: use_signal(|| true),
        digest: use_signal(|| None),
        resuming: use_signal(|| None),
        unsent: use_signal(|| None),
        native_clipboard: use_signal(move || native),
        online: use_context::<Signal<bool>>(),
        flash: use_context::<Signal<Option<Flash>>>(),
        auth: use_context::<Signal<Option<AccountData>>>(),
        account_key: use_context::<Signal<Option<[u8; 32]>>>(),
        ls_ctx: use_context::<Signal<LocalStorageState>>(),
        owner: dioxus::core::current_scope_id(),
    }
}

impl JsonImport {
    fn run(self, task: impl std::future::Future<Output = ()> + 'static) {
        dioxus::core::Runtime::current().in_scope(self.owner, || spawn(task));
    }

    pub fn open(mut self) {
        self.stage.set(Stage::Menu);
    }

    pub fn close(mut self) {
        if !matches!(*self.stage.peek(), Stage::Sending { .. }) {
            self.stage.set(Stage::Closed);
            self.resuming.set(None);
        }
    }

    /// W2's "Resume": the source this device imported from, read again and checked to be the same.
    pub fn resume(mut self, project_id: Uuid, key: [u8; 32], record: ImportResume, on_done: EventHandler<()>) {
        if !(self.online)() {
            self.flash.set(Some(Flash::err(tid!("add-project-offline"))));
            return;
        }
        let source = if record.clipboard { Source::Clipboard } else { Source::File };
        let tricount = record.tricount.clone();
        self.resuming.set(Some(Resuming { project_id, key, record, on_done }));
        match tricount {
            Some(link) => self.fetch_again(link),
            None => self.again(source),
        }
    }

    /// A Tricount import's "Resume": the registry fetched again, and sent again only when it plans
    /// the rows of the first try.
    fn fetch_again(mut self, link: String) {
        self.stage.set(Stage::Reading);
        self.run(async move {
            let Some(r) = self.resuming.peek().clone() else { return };
            match fetch_plan(link).await {
                Ok(plan) if plan_digest(&plan) == r.record.digest => {
                    self.stage.set(Stage::Sending { plan: plan.clone(), sent: 0 });
                    self.finish_resume(r, plan).await;
                }
                planned => {
                    self.resuming.set(None);
                    self.stage.set(Stage::Closed);
                    self.flash.set(Some(Flash::err(planned.err().unwrap_or_else(|| tid!("import-resume-tricount-changed")))));
                }
            }
        });
    }

    fn sent_counter(self) -> impl FnMut(usize) {
        let mut stage = self.stage;
        move |n: usize| {
            stage.with_mut(|s| {
                if let Stage::Sending { sent, .. } = s {
                    *sent = n;
                }
            })
        }
    }

    pub fn pick_file(mut self) {
        self.stage.set(Stage::Reading);
        self.run(async move {
            let read = pick_json().await;
            self.read_into(read, Source::File).await;
        });
    }

    pub fn paste(mut self) {
        self.stage.set(Stage::Reading);
        self.run(async move {
            let native = self.native_clipboard.peek().clone();
            let read = read_clipboard(native).await;
            self.read_into(read, Source::Clipboard).await;
        });
    }

    async fn read_into(mut self, read: Read, source: Source) {
        let stage = match read {
            Read::Cancelled => {
                self.resuming.set(None);
                Stage::Closed
            }
            Read::Refused(message) => Stage::Refused { message, source, tricount: false },
            Read::Bytes(bytes) => {
                let digest = source_digest(&bytes);
                self.digest.set(Some(digest.clone()));
                let resuming = self.resuming.peek().clone();
                match resuming {
                    Some(r) if r.record.digest != digest => Stage::Refused { message: tid!("import-resume-wrong-file"), source, tricount: false },
                    Some(r) => match plan_off_thread(bytes).await {
                        Ok(plan) => {
                            self.stage.set(Stage::Sending { plan: plan.clone(), sent: 0 });
                            self.finish_resume(r, plan).await;
                            return;
                        }
                        Err(refusal) => after_planning(Err(refusal), source),
                    },
                    None => after_planning(plan_off_thread(bytes).await, source),
                }
            }
        };
        self.stage.set(stage);
    }

    async fn finish_resume(mut self, r: Resuming, plan: ImportPlan) {
        let result = resume_import(self.ls_ctx, r.project_id, r.key, &plan, &r.record, self.sent_counter()).await;
        if result.is_ok() {
            let (signed_in, account_key) = (self.auth.peek().is_some(), *self.account_key.peek());
            finish_import(r.project_id, r.key, signed_in, account_key).await;
        }
        self.resuming.set(None);
        self.stage.set(Stage::Closed);
        if let Err(message) = result {
            self.flash.set(Some(Flash::err(message)));
        }
        r.on_done.call(());
    }

    pub fn again(self, source: Source) {
        match source {
            Source::File => self.pick_file(),
            Source::Clipboard => self.paste(),
        }
    }

    pub fn copy_prompt(mut self) {
        self.run(async move {
            let copied = copy_text(PROMPT).await;
            self.flash.set(Some(if copied { Flash::ok(tid!("import-prompt-copied")) } else { Flash::err(tid!("error-generic")) }));
        });
    }

    pub fn copy_problems(mut self, text: String) {
        self.run(async move {
            let copied = copy_text(&text).await;
            self.flash.set(Some(if copied { Flash::ok(tid!("import-problems-copied")) } else { Flash::err(tid!("error-generic")) }));
        });
    }

    pub fn confirm(mut self, nav: dioxus::router::Navigator) {
        let (plan, source) = match &*self.stage.peek() {
            Stage::Check { plan, source, .. } => (plan.clone(), *source),
            _ => return,
        };
        if !(self.online)() {
            self.stage.with_mut(|s| {
                if let Stage::Check { error, .. } = s {
                    *error = Some(tid!("add-project-offline"));
                }
            });
            return;
        }
        let clear = source == Source::Clipboard && (self.clear_clipboard)();
        self.stage.set(Stage::Sending { plan: plan.clone(), sent: 0 });
        let digest = self.digest.peek().clone().unwrap_or_default();
        self.run(async move {
            let signed_in = self.auth.peek().is_some();
            let account_key = *self.account_key.peek();
            let record = new_resume(digest, source == Source::Clipboard);
            match create_from_plan(self.ls_ctx, self.unsent, &plan, record, signed_in, self.sent_counter()).await {
                Ok((key, project_id)) => {
                    finish_import(project_id, key, signed_in, account_key).await;
                    if clear && !self.clear_the_clipboard().await {
                        self.flash.set(Some(Flash::err(tid!("import-clipboard-not-cleared"))));
                    }
                    prime_cache(self.ls_ctx, project_id, key, plan.entries.len()).await;
                    self.stage.set(Stage::Closed);
                    nav.push(Route::ExpensesPage { project_id });
                }
                Err(ImportFailure::NotCreated(message)) => {
                    self.stage.set(Stage::Check { plan, source, error: Some(message) });
                }
                Err(ImportFailure::Unfinished { project_id, message }) => {
                    if let Some(key) = crate::common::project_key(project_id) {
                        prime_cache(self.ls_ctx, project_id, key, plan.entries.len()).await;
                    }
                    self.flash.set(Some(Flash::err(message)));
                    self.stage.set(Stage::Closed);
                    nav.push(Route::ExpensesPage { project_id });
                }
            }
        });
    }

    /// Only the imported text is cleared: whatever was copied since is left alone.
    async fn clear_the_clipboard(self) -> bool {
        let native = self.native_clipboard.peek().clone();
        let now = match native {
            Some(reader) => reader(),
            None => {
                #[cfg(target_arch = "wasm32")]
                {
                    crate::common::web_dom::read_clipboard_text().await
                }
                #[cfg(not(target_arch = "wasm32"))]
                {
                    ClipboardRead::Denied
                }
            }
        };
        match now {
            ClipboardRead::Text(text) if Some(source_digest(text.as_bytes())) == *self.digest.peek() => copy_text("").await,
            ClipboardRead::Text(_) | ClipboardRead::Empty => true,
            ClipboardRead::Denied => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn problems_get_their_own_stage() {
        let stage = after_planning(Err(Refusal::Problems { shown: vec![], total: 3 }), Source::File);
        assert_eq!(stage, Stage::Problems { shown: vec![], total: 3, source: Source::File });
    }

    #[test]
    fn a_real_export_reaches_the_summary() {
        let planned = crate::projects::import_json::plan(include_bytes!("import_json/fixtures/export_small.json"));
        assert!(matches!(after_planning(planned, Source::Clipboard), Stage::Check { source: Source::Clipboard, error: None, .. }));
    }
}
