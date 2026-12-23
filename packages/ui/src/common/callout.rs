use crate::icons::{CheckIcon, InfoIcon, ShieldIcon, ICON_HEADER};
use dioxus::prelude::*;

#[derive(PartialEq, Clone, Copy)]
pub enum Tone {
    Info,
    Success,
    Warning,
    Error,
}

impl Tone {
    fn class(self) -> &'static str {
        match self {
            Tone::Info => "alert alert-info",
            Tone::Success => "alert alert-success",
            Tone::Warning => "alert alert-warning",
            Tone::Error => "alert alert-error",
        }
    }
}

#[component]
pub fn Callout(tone: Tone, title: String, #[props(default = "note")] role: &'static str, children: Element) -> Element {
    rsx! {
        div { role, class: "{tone.class()} items-start",
            span { class: "shrink-0",
                match tone {
                    Tone::Success => rsx! { CheckIcon { size: ICON_HEADER } },
                    Tone::Warning => rsx! { ShieldIcon { size: ICON_HEADER } },
                    Tone::Info | Tone::Error => rsx! { InfoIcon { size: ICON_HEADER } },
                }
            }
            div { class: "flex flex-col gap-0.5",
                strong { class: "text-[0.9375rem] font-semibold leading-snug", "{title}" }
                span { class: "text-sm leading-normal", {children} }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_callout_tone_is_a_tile_pair_in_each_stylesheet() {
        for file in ["../web/tailwind.input.css", "../mobile/tailwind.input.css"] {
            let css = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/").to_string() + file).unwrap();
            for (tone, tile) in [("info", "blue"), ("success", "green"), ("warning", "amber"), ("error", "red")] {
                let rule = format!(".alert.alert-{tone}, .alert.alert-soft.alert-{tone} {{\n    background: var(--color-tile-{tile});\n    color: var(--color-tile-{tile}-content);");
                assert!(css.contains(&rule), "{file}: alert-{tone} is not the {tile} tile pair");
            }
        }
    }
}
