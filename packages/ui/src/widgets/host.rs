use dioxus::prelude::*;
use shared::Account;
use uuid::Uuid;

use super::{assign, available, pick_rows, placement, refresh, Inputs, WidgetSheet};
use crate::common::fx_cache::read_fx;
use crate::common::{haptic, local_today, Haptic, LocalStorageState};
use crate::expenses::helpers::my_spending::GroupLedger;
use crate::preferences::uncounted_projects;

/// Set by `counted://widget/<id>`: the widget whose project the picker chooses.
pub static WIDGET_PICK: GlobalSignal<Option<i32>> = Signal::global(|| None);

/// The projects page's half of the widgets: the store follows its ledgers, and the picker a widget
/// asked for opens over it. Renders nothing where the platform has no widgets.
#[component]
pub fn WidgetHost(ledgers: Signal<Vec<GroupLedger>>, synced: Signal<bool>) -> Element {
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let auth_ctx = use_context::<Signal<Option<Account>>>();
    let account_key_ctx = use_context::<Signal<Option<[u8; 32]>>>();
    let mut synced_at = use_signal(|| None::<i64>);

    let uncounted = move || -> crate::preferences::Uncounted {
        match (auth_ctx.read().as_ref(), account_key_ctx()) {
            (Some(a), Some(k)) => uncounted_projects(a, &k),
            _ => Default::default(),
        }
    };
    let with_inputs = move |at: Option<i64>, f: &mut dyn FnMut(&Inputs)| {
        let (state, ledgers, uncounted, fx) = (ls_ctx.read(), ledgers.read(), uncounted(), read_fx());
        f(&Inputs { state: &state, ledgers: &ledgers, uncounted: &uncounted, fx: fx.as_ref(), today: local_today(), lang: crate::i18n::current_lang(), synced_at: at });
    };

    use_effect(move || {
        let _ = ledgers.read();
        if synced() {
            synced_at.set(Some(shared::time::DateTime::now_utc().unix_secs()));
        }
    });
    use_effect(move || {
        if available() {
            with_inputs(synced_at(), &mut |inputs| refresh(inputs));
        }
    });

    let Some(widget) = WIDGET_PICK() else { return rsx! {} };
    if !available() {
        return rsx! {};
    }
    let mut rows = Vec::new();
    with_inputs(None, &mut |inputs| rows = pick_rows(inputs));
    let current = placement(widget);
    rsx! {
        WidgetSheet {
            rows,
            selected: current.map(|p| p.project_id),
            hide: current.is_some_and(|p| p.hide),
            on_close: move |_| *WIDGET_PICK.write() = None,
            on_save: move |(project_id, hide): (Uuid, bool)| {
                haptic(Haptic::Medium);
                with_inputs(synced_at(), &mut |inputs| assign(widget, project_id, hide, inputs));
                *WIDGET_PICK.write() = None;
            },
        }
    }
}
