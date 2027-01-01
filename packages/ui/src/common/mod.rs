/// Serializes every test that touches the process-global `COUNTED_DATA_DIR` / `HOME` env vars.
///
/// It must be shared across modules: `local_storage`, `offline_queue` and `expenses::helpers::export`
/// all resolve their paths from those same two vars, so a mutex private to each module lets their
/// tests run concurrently and clobber each other's value - which showed up as a test reading
/// another test's file after the var was cleared and the path fell back to `$HOME`.
#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn env_lock() -> EnvGuard {
    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    // A failing test panics while holding the guard, which poisons the mutex. Recover rather than
    // unwrap, or one genuine failure cascades into PoisonError for every other env-dependent test
    // and buries the actual cause.
    let lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    HOLDS_ENV_LOCK.set(true);
    EnvGuard { _lock: lock }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
thread_local! {
    static HOLDS_ENV_LOCK: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) struct EnvGuard {
    _lock: std::sync::MutexGuard<'static, ()>,
}

#[cfg(all(test, not(target_arch = "wasm32")))]
impl Drop for EnvGuard {
    fn drop(&mut self) {
        HOLDS_ENV_LOCK.set(false);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn holds_env_lock() -> bool {
    HOLDS_ENV_LOCK.get()
}

/// The loaded-and-successful value of a resource, cloned. `None` while pending or on error.
///
/// Reads through `Resource::read()` on purpose: the built-in `Resource::result()` branches on
/// `peek()`, which would not subscribe the caller to later updates.
pub fn resource_ok<T: Clone + 'static, E: 'static>(
    resource: &dioxus::prelude::Resource<Result<T, E>>,
) -> Option<T> {
    use dioxus::prelude::ReadableExt;
    resource.read().as_ref().and_then(|r| r.as_ref().ok()).cloned()
}

/// The resource's failure as (message to display, whether the server was unreachable).
/// The second flag is what lets callers fall back to cached data for a connectivity error
/// without doing the same for a genuine server error.
pub fn resource_err<T: 'static>(
    resource: &dioxus::prelude::Resource<Result<T, dioxus::prelude::ServerFnError>>,
) -> Option<(String, bool)> {
    use dioxus::prelude::ReadableExt;
    resource
        .read()
        .as_ref()
        .and_then(|r| r.as_ref().err().map(|e| (error_message(e), is_offline_error(e))))
}

mod amount;
pub use amount::{amount, amount_in, comma_language, number, plain_number, rate, round_amount, signed_amount, whole_amount};

mod avatar;
pub use avatar::{account_color_class, email_initials, user_color_class, Avatar, SizeClass};

mod date_format;
pub use date_format::{
    format_date, format_date_str, format_month_str, local_today, month_abbrev, month_name, month_title,
    today_iso, yesterday_iso,
};

mod project_tile;
pub use project_tile::{emoji_choice_label, project_initial, tile_class, tile_text, ProjectTile};

mod emoji_grid;
pub use emoji_grid::{EmojiGrid, EMOJI_CHOICES};

mod avatar_group;
pub use avatar_group::AvatarGroup;

mod mascot;
pub use mascot::{Mascot, MascotPose, MascotTrio, MASCOT_EMPTY, MASCOT_INLINE};

mod back_button_arrow;
pub use back_button_arrow::BackButtonArrow;

mod app_header;
pub use app_header::AppHeader;

mod page_title;
pub use page_title::PageTitle;

mod next_paint;
pub use next_paint::next_paint;

mod sleep;
pub use sleep::{sleep, within};

mod select_focused;
pub use select_focused::{a_field_has_focus, focus_field, select_focused_input};

mod toast;
pub use toast::ToastHost;


mod project_status_menu;
pub use project_status_menu::status_transitions;

mod speed_dial_fab;
pub use speed_dial_fab::{SpeedDialAction, SpeedDialFab};

mod callout;
pub use callout::*;

pub mod persist;
pub mod store_seal;
mod store_locked;
pub use store_locked::{StoreLocked, StoreMemory};

pub mod fx_cache;
pub use fx_cache::CachedFx;

pub mod account_sync;
pub mod claim_tags;
pub mod creator_proof;
pub use account_sync::{apply_pull, copy_missing, forget_left, left_elsewhere, to_push};

pub mod local_storage;
pub mod local_time;
pub use local_storage::{
    cached_project_row, clear_user_id, initials, is_mobile, key_of, mark_converted, mark_key_opened, mark_synced, project_key, read_from_ls, remove_project, remove_quarantined_ls,
    set_anon_member_id, set_cached_projects_list, set_project_cache, update_ls,
    update_ls_if_changed, upsert_project, upsert_project_key, use_device_cache, write_to_ls,
    ImportResume, LocalStorageProject, LocalStorageState, PendingCreation,
};

mod haptics;
pub use haptics::{haptic, set_haptics_player, use_error_haptic, Haptic, HapticsPlayer};

mod app_version;
pub use app_version::{app_version, set_app_version};
mod list_row;
pub use list_row::{ListFooter, ListRow, RowTile, LEAD_AND_TEXT};
mod local_change;
pub use local_change::{note_local_write, note_saved, saved_lately, SavedRow, SettledMascot, Ticked};
mod segment_thumb;
pub use segment_thumb::SegmentThumb;
mod session_flush;
pub use session_flush::{flush_session, set_session_flusher, SessionFlusher};

mod share_sheet;
pub use share_sheet::{
    can_share, open_external, set_native_file_sharer, share_message_outcome, ShareOutcome, set_native_opener, set_native_sharer, share_file,
    share_message, NativeFileSharer, NativeOpener, NativeSharer,
};

mod mail_link;
pub use mail_link::MailLink;

pub mod push;
pub use push::{native_push, read_push_token, set_native_push, NativePush};
#[cfg(not(target_arch = "wasm32"))]
pub use push::write_push_token;

mod push_sync;
pub use push_sync::{unregister_push, use_push_registration};

mod keyboard;
pub use keyboard::use_keyboard;

mod navigation_sync;
pub use navigation_sync::{back_armed, NavigationSync};

mod page_transition;
pub(crate) use page_transition::{mark_dock_hop, DockHop};
pub use page_transition::{nav_direction, route_depth, NavDirection, PageTransition};

mod overscroll;
pub use overscroll::use_overscroll;

mod sheet_drag;
pub use sheet_drag::use_sheet_drag;

mod pull_to_refresh;
pub use pull_to_refresh::{pending, PullToRefresh};

mod enter_next;
pub use enter_next::use_enter_advances_focus;

mod deep_link;
pub use deep_link::{take_invited_email, DeepLinkListener, NativeDeepLinkReader, QuickAdd, INVITED_EMAIL, QUICK_ADD};
#[cfg(any(target_os = "android", target_os = "ios"))]
pub use deep_link::{deep_link_listener_active, push_deep_link};

mod app_layout;
pub use app_layout::AppLayout;

mod bottom_dock;
pub use bottom_dock::{use_open_project, use_personal_tab, use_switch_tab, BottomDock, DockTab, COUNT_BUBBLE};

mod error_utils;
pub use error_utils::{
    answered, error_key, hold_retry_ms, is_certificate_error, is_pinned_hold, refused, CONFIRM_WAITS_MS, error_message, is_claim_proof_error, is_client_outdated_error,
    is_email_not_verified, is_id_taken_error, is_identity_taken_error, is_invitation_gone_error, is_offline_error, is_participant_gone_error, is_server_down,
    is_payment_methods_stale_error, is_preferences_stale_error, is_project_gone_error, is_project_stale_error, is_rate_limited, RATE_LIMIT_RETRY_MS, REQUEST_PACE_MS,
    is_recurring_stale_error, is_rev_required_error, is_stale_rev_error, is_format_newer_error, refusal_key, refusal_message,
};

mod membership;
pub mod member_rotation;
pub use membership::{
    adopt_page_key, adopt_project_key, answer_key_offer, key_answers, convert_legacy_claims, ensure_membership, identity_locked, key_offer_shown, leave_project_and_forget, write_claim, ClaimOutcome,
    LEAVE_CONFIRM_MESSAGE, LEAVE_CONFIRM_TITLE, LEAVE_UNSENT,
};

mod key_offer_sheet;
pub use key_offer_sheet::KeyOfferSheet;

mod confirm_modal;
pub use confirm_modal::{
    set_native_confirm, ConfirmDialog, ConfirmModal, ConfirmReply, ConfirmRequest, DialogAction, DiscardConfirm,
    NativeConfirm,
};

mod modal_focus;
pub use modal_focus::{use_escape_exit, use_modal_focus};

mod route_focus;
mod row_actions_sheet;
pub use row_actions_sheet::{RowActionsEntry, RowActionsSheet};
pub use route_focus::use_route_focus;

mod language_picker;
pub use language_picker::LanguagePicker;

mod theme;
pub use theme::{
    apply_theme, data_theme, set_native_theme, store_theme, stored_theme, theme_color, NativeTheme, Theme, BOOT_JS, BOOT_JS_INTEGRITY, BOOT_JS_SOURCE, NATIVE_FEEL_CSS,
};

mod theme_picker;
pub use theme_picker::ThemePicker;

mod currency_picker;
pub use currency_picker::CurrencyPicker;
mod sheet_bar;
mod sheet_footer;
pub use sheet_bar::{SheetBar, SHEET_TITLE};
pub use sheet_footer::SheetFooter;

pub mod offline_queue;
pub mod text_rules;
pub use offline_queue::{
    enqueue, enqueue_all, is_pending_expense, queued_edit_ids, queued_expense, queued_expenses, read_queue, Entry, OpKind, ProjectEdit,
    Queue, QueuedOp,
};
pub mod queue_store;
pub mod queue_intent;
#[cfg(test)]
mod queue_model;

mod queue_replay;
pub use queue_replay::{lists_choices, replay_queue, unsent, unsent_count, Landed, SyncFailure, REFUSED};
pub mod queue_send;
pub mod queue_choice;
pub mod use_choice;
mod choice_sheet;
pub use choice_sheet::ChoiceSheetHost;

mod project_write;
pub use project_write::{update_project_fresh, update_project_fresh_under, write_payload_keys};
pub mod write_fresh;
pub mod write_fresh_rows;

pub(crate) mod project_create;
pub use project_create::{add_project_fresh, resolve_pending, resolve_pending_settled, Unsent};

mod app_contexts;
pub use app_contexts::{
    drop_undos, ended_sessions, use_app_contexts, use_reconnect, AcceptedInvite, AuthResolved, MeAnswered, MeRetry, Flash, FlashKind, InviteRetry, ProjectKey, UpdateRequired,
};

mod skeletons;
pub use skeletons::{AccountCardSkeleton, ChartsSkeleton, ExpenseDetailSkeleton, GroupedListSkeleton, RuleListSkeleton};
mod splash;
pub use splash::{use_client_ready, SplashScreen};

mod update_required;
mod app_fault;
pub use in_app_browser::InAppBrowserNotice;
pub use app_fault::{AppFault, BootFault};
#[cfg(not(target_arch = "wasm32"))]
pub use app_fault::OldEngine;
pub use update_required::{UpdateRequiredScreen, STORE_URL};

pub mod project_token;
pub mod recent;
pub mod returned;
pub mod request_once;
pub mod save_answer;
#[cfg(target_arch = "wasm32")]
pub mod web_dom;

mod in_app_browser;
mod share_link;
pub use share_link::{
    copy_js, copy_text, current_origin, fragment_key, invited_email_from_fragment, parse_invite_link, parse_project_link, parse_share_link, parse_verify_email_link,
    scheme_link_for, share_link_for, share_note, APP_BASE_URL,
    APP_SCHEME, READ_CLIPBOARD_JS,
};

// Test-only guards over files no compiler checks: the hand-written stylesheets and the iOS
// plist. Not `mod` outside tests - they contain assertions, not runtime code.
#[cfg(all(test, not(target_arch = "wasm32")))]
mod stylesheet_guard;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod info_plist_guard;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod rev_guard;

#[cfg(test)]
mod list_keys_tests;

#[cfg(test)]
mod optional_handler_tests;

#[cfg(test)]
pub(crate) mod test_dom;

#[cfg(any(test, fuzzing))]
pub(crate) mod test_fixtures;

#[cfg(test)]
pub(crate) mod hostile;

#[derive(Debug, Clone, PartialEq)]
pub enum ClipboardRead {
    Text(String),
    /// Nothing, something that is not text, or a clip the system marks sensitive.
    Empty,
    Denied,
}

/// A reader copies at most this many characters: a longer clip comes back cut, still over the
/// import's 5 MB, so it is refused for its size without being copied whole.
pub const CLIPBOARD_MAX_CHARS: usize = 5 * 1024 * 1024 + 1;

pub type NativeClipboardReader = std::sync::Arc<dyn Fn() -> ClipboardRead + Send + Sync + 'static>;

mod scan;
pub use scan::{
    arm_pick_purge, capture_and_scan, capture_photo, purge_picked, scan_error_key, scanner_available, set_native_scan, NativeScan, ScanError,
    ScanFields, ScanSource,
};
#[cfg(not(target_arch = "wasm32"))]
pub use scan::off_thread;
