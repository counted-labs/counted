//! Security mails the server could not send, as the account's own answer lists them (backlog
//! 33.54). Dismissed on this device only: the mail is still tried until the sweep, so whoever holds
//! a session cannot silence it for the address.
use dioxus::prelude::*;
use shared::{Account, UndeliveredNotice};

use crate::auth::recovery_ui::format_moment;
use crate::common::{update_ls, LocalStorageState};
use crate::icons::{CloseIcon, ICON_INLINE};
use crate::tid;

pub fn not_dismissed(served: &[UndeliveredNotice], dismissed: &[UndeliveredNotice]) -> Vec<UndeliveredNotice> {
    served.iter().filter(|n| !dismissed.contains(n)).cloned().collect()
}

fn label_key(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "password_changed" => "undelivered-password-changed",
        "recovery_key_set" => "undelivered-recovery-key-set",
        "recovery_key_replacement" => "undelivered-recovery-key-replacement",
        "reset_requested" => "undelivered-reset-requested",
        "reset_cancelled" => "undelivered-reset-cancelled",
        "account_recovered" => "undelivered-account-recovered",
        "reset_undone" => "undelivered-reset-undone",
        "account_disabled" => "undelivered-account-disabled",
        _ => return None,
    })
}

fn line(n: &UndeliveredNotice) -> String {
    match label_key(&n.kind) {
        Some(key) => format!("{} · {}", tid!(key), format_moment(n.at)),
        None => format_moment(n.at),
    }
}

#[component]
pub fn UndeliveredNoticeBanner() -> Element {
    let auth = use_context::<Signal<Option<Account>>>();
    let ls_ctx = use_context::<Signal<LocalStorageState>>();
    let served = auth().map(|a| a.undelivered_notices).unwrap_or_default();
    let shown = not_dismissed(&served, &ls_ctx.read().dismissed_notices);
    if shown.is_empty() {
        return rsx! {};
    }

    rsx! {
        div { id: "undelivered-notice-banner", role: "alert", class: "alert alert-warning flex items-start gap-2",
            div { class: "flex flex-col gap-1 flex-1 min-w-0",
                p { class: "font-semibold", {tid!("undelivered-notice-title")} }
                for n in shown {
                    p { key: "{n.kind}-{n.at}", class: "text-sm",
                        {line(&n)}
                    }
                }
            }
            button {
                id: "undelivered-notice-dismiss",
                r#type: "button",
                class: "btn btn-ghost btn-circle btn-sm",
                aria_label: tid!("close"),
                onclick: move |_| {
                    let served = served.clone();
                    update_ls(ls_ctx, |s| s.dismissed_notices = served);
                },
                CloseIcon { size: ICON_INLINE }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::time::DateTime;

    fn notice(kind: &str, seconds: i64) -> UndeliveredNotice {
        UndeliveredNotice { kind: kind.into(), at: DateTime::from_unix_millis(seconds * 1000).unwrap() }
    }

    #[test]
    fn a_dismissed_notice_stays_hidden_and_a_later_one_shows() {
        let dismissed = vec![notice("password_changed", 100)];
        let served = vec![notice("password_changed", 100), notice("password_changed", 200), notice("reset_requested", 100)];
        assert_eq!(not_dismissed(&served, &dismissed), served[1..].to_vec());
        assert_eq!(not_dismissed(&served, &[]), served);
        assert!(not_dismissed(&served[..1], &dismissed).is_empty());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn every_kind_the_outbox_carries_has_a_line() {
        let known = crate::i18n::locale_ids(crate::i18n::FALLBACK);
        for kind in [
            "password_changed",
            "recovery_key_set",
            "recovery_key_replacement",
            "reset_requested",
            "reset_cancelled",
            "account_recovered",
            "reset_undone",
            "account_disabled",
        ] {
            assert!(label_key(kind).is_some_and(|key| known.contains(key)), "{kind}");
        }
        assert!(label_key("signed_in").is_none());
    }
}
