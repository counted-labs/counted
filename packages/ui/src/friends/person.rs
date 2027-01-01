//! How someone is shown wherever they appear: the name they chose, always with their address whole
//! under it, or the address alone and what a shared project calls them (docs/plans/friend-names.md
//! §5.1). Nothing here depends on the size of the text: every rule holds by wrapping.

use dioxus::prelude::*;
use uuid::Uuid;

use super::friend_projects::SharedProject;
use crate::common::{account_color_class, email_initials, haptic, initials, text_rules::twin_key, Avatar, Haptic, SizeClass};
use crate::icons::{FolderIcon, ICON_INLINE};
use crate::tid;

const PROJECTS_SHOWN: usize = 4;

/// An address, never cut: it breaks before "@", then before its last dot, then anywhere.
#[component]
pub fn Address(email: String) -> Element {
    let at = email.rfind('@').unwrap_or(email.len());
    let (local, domain) = email.split_at(at);
    let (host, end) = domain.split_at(domain.rfind('.').unwrap_or(domain.len()));
    rsx! {
        bdi { class: "wrap-anywhere hyphens-none",
            "{local}"
            wbr {}
            "{host}"
            wbr {}
            "{end}"
        }
    }
}

/// `name` over the address, or the address over `clue`; then `note`, in `note_class`.
#[component]
pub fn PersonText(
    name: Option<String>,
    email: String,
    #[props(default)] clue: Option<String>,
    #[props(default)] note: Option<String>,
    #[props(default = "text-base-content/70")] note_class: &'static str,
) -> Element {
    let named = name.is_some();
    rsx! {
        span { class: "flex-1 basis-32 min-w-0 self-center flex flex-col",
            if let Some(name) = name {
                bdi { dir: "auto", class: "font-medium line-clamp-2 wrap-anywhere hyphens-none", "{name}" }
            }
            span { class: if named { "text-sm text-base-content/70" } else { "font-medium" }, Address { email } }
            if let Some(clue) = clue.filter(|_| !named) {
                span { dir: "auto", class: "text-sm text-base-content/70 line-clamp-3 wrap-anywhere hyphens-none", "{clue}" }
            }
            if let Some(note) = note {
                span { class: "text-sm wrap-anywhere {note_class}", "{note}" }
            }
        }
    }
}

pub fn person_initials(name: Option<&str>, email: &str) -> String {
    name.map(initials).unwrap_or_else(|| email_initials(email))
}

/// The avatar, with a folder and how many projects are shared at its foot when there are any.
#[component]
pub fn PersonAvatar(name: Option<String>, email: String, color: String, #[props(default)] shared: usize) -> Element {
    rsx! {
        span { class: if shared > 0 { "shrink-0 flex flex-col items-center -mb-2.5" } else { "shrink-0" },
            Avatar { initials: person_initials(name.as_deref(), &email), color_class: color, size: SizeClass::W10 }
            if shared > 0 {
                span {
                    role: "img",
                    aria_label: tid!("friends-shared-count", count: shared),
                    "data-shared-projects": "{shared}",
                    class: "relative -mt-2 flex items-center gap-0.5 rounded-full border border-base-300 bg-base-100 px-1.5 text-xs font-semibold text-secondary-content tabular-nums",
                    FolderIcon { size: ICON_INLINE }
                    "{shared}"
                }
            }
        }
    }
}

pub fn account_color(id: Uuid) -> String {
    account_color_class(id).to_string()
}

/// "Karim · Week-end à Lyon": never what they are called without where.
pub fn clue_text(shared: &SharedProject) -> String {
    format!("{} · {}", shared.participant, shared.project)
}

/// What a project calls someone, when it says more than their name does.
fn called(participant: &str, name: Option<&str>) -> bool {
    let Some(name) = name else { return true };
    let (participant, name) = (twin_key(participant), twin_key(name));
    participant != name && !name.split_whitespace().any(|word| word == participant)
}

/// The projects shared with someone, in their sheet: all of them up to four, else three, the total
/// and a row that opens the rest in place.
#[component]
pub fn SharedProjectsList(shared: Vec<SharedProject>, name: Option<String>) -> Element {
    let mut all = use_signal(|| false);
    if shared.is_empty() {
        return rsx! {};
    }
    let total = shared.len();
    let folded = total > PROJECTS_SHOWN && !all();
    let shown = if folded { PROJECTS_SHOWN - 1 } else { total };
    rsx! {
        section { id: "shared-projects", class: "flex flex-col gap-1.5",
            h3 { class: "flex justify-between gap-3 text-sm font-medium text-base-content/70",
                span { class: "min-w-0 wrap-anywhere", {tid!("friends-shared-projects")} }
                if total > PROJECTS_SHOWN {
                    span { class: "tabular-nums", "{total}" }
                }
            }
            div { class: "bg-base-200 rounded-box overflow-hidden divide-y divide-base-300",
                ul { class: "divide-y divide-base-300",
                    {shared.iter().take(shown).map(|s| rsx! {
                        li { key: "{s.id}", class: "flex flex-wrap items-baseline justify-between gap-x-3 px-4 py-2.5 min-h-11",
                            bdi { dir: "auto", class: "font-medium line-clamp-2 wrap-anywhere hyphens-none", "{s.project}" }
                            if called(&s.participant, name.as_deref()) {
                                bdi { dir: "auto", class: "text-sm text-base-content/70 wrap-anywhere hyphens-none", "{s.participant}" }
                            }
                        }
                    })}
                }
                if folded {
                    button {
                        id: "shared-projects-all",
                        r#type: "button",
                        class: "row-press w-full min-h-11 px-4 py-2.5 text-left font-medium text-secondary-content",
                        onclick: move |_| {
                            haptic(Haptic::Light);
                            all.set(true);
                        },
                        {tid!("friends-shared-all")}
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_participant_shows_only_when_it_says_more_than_the_name() {
        assert!(!called("Karim", Some("Karim Benali")));
        assert!(!called("karim benali", Some("Karim Benali")));
        assert!(called("Papa", Some("Karim Benali")));
        assert!(called("Kar", Some("Karim Benali")));
        assert!(called("Karim", None));
    }
}
