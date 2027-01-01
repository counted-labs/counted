use dioxus::prelude::*;

use super::draw::{os_below, MIN_PEOPLE};
use super::link::{self, cap, Reveal, MAX_NAME, MAX_SHORT, MAX_TEXT, RULES};
use super::state::{self, Draft, Problem, Sent};
use super::{path_of, site_features, site_guides, site_home, PAGES};
use crate::common::{can_share, copy_text, format_date_str, haptic, share_message_outcome, Haptic, PageTitle, ShareOutcome, APP_BASE_URL};
use crate::icons::{CheckIcon, CloseIcon, CopyIcon, GiftIcon, InfoIcon, PlusIcon, RightArrowIcon, ShareIcon};
use crate::tid;

const LOGO: Asset = asset!("/assets/counted.png");

/// The mockups' avatar tints, picked by a person's place in the list so each keeps one colour.
const AVATAR_COLORS: [(&str, &str); 5] = [("#E3F2EC", "#1D6B52"), ("#E2EEF9", "#1F5F8F"), ("#FBEEDD", "#8A4B0C"), ("#ECE8F7", "#5B4A9B"), ("#DDF1E8", "#0B7A57")];

#[component]
fn Avatar(name: String, index: usize) -> Element {
    let (bg, fg) = AVATAR_COLORS[index % AVATAR_COLORS.len()];
    let initial: String = name.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
    rsx! {
        span { class: "grid place-items-center w-8 h-8 shrink-0 rounded-full text-sm font-semibold", aria_hidden: "true", style: "background:{bg};color:{fg}", "{initial}" }
    }
}

#[component]
pub fn SantaFr() -> Element {
    rsx! { SantaPage { lang: "fr" } }
}

#[component]
pub fn SantaEn() -> Element {
    rsx! { SantaPage { lang: "en" } }
}

#[component]
pub fn SantaDe() -> Element {
    rsx! { SantaPage { lang: "de" } }
}

#[component]
pub fn SantaNl() -> Element {
    rsx! { SantaPage { lang: "nl" } }
}

#[component]
pub fn SantaEs() -> Element {
    rsx! { SantaPage { lang: "es" } }
}

#[component]
pub fn SantaIt() -> Element {
    rsx! { SantaPage { lang: "it" } }
}

fn url_hash() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window().and_then(|w| w.location().hash().ok()).unwrap_or_default()
    }
    #[cfg(not(target_arch = "wasm32"))]
    String::new()
}

fn set_url_hash(hash: &str) {
    #[cfg(target_arch = "wasm32")]
    if let Some(location) = web_sys::window().map(|w| w.location()) {
        let _ = location.set_hash(hash);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = hash;
}

fn link_for(lang: &str, reveal: &Reveal) -> String {
    let origin = crate::common::current_origin().unwrap_or_else(|| APP_BASE_URL.to_string());
    format!("{origin}{}#{}", path_of(lang), link::encode(reveal))
}

fn problem_text(problem: Problem) -> String {
    match problem {
        Problem::NoName => tid!("santa-problem-name"),
        Problem::TooFew => tid!("santa-problem-few"),
        Problem::TooMany => tid!("santa-problem-many"),
        Problem::SameName => tid!("santa-problem-same"),
        Problem::NoDraw => tid!("santa-problem-no-draw"),
    }
}

fn rule_text(id: &str) -> String {
    match id {
        "main" => tid!("santa-rule-main"),
        "occasion" => tid!("santa-rule-occasion"),
        "devine" => tid!("santa-rule-devine"),
        "emballage" => tid!("santa-rule-emballage"),
        _ => tid!("santa-rule-mot"),
    }
}

fn receivers_text(names: &[String]) -> String {
    match names {
        [a, b] => tid!("santa-and", a: a.clone(), b: b.clone()),
        [a] => a.clone(),
        _ => String::new(),
    }
}

/// Every pair with its place in the draw (for the avatar colour), the viewer's own first.
fn own_first(reveal: &Reveal) -> Vec<(usize, String, Vec<String>)> {
    let mut all: Vec<_> = reveal.all.iter().cloned().enumerate().map(|(i, (g, r))| (i, g, r)).collect();
    all.sort_by_key(|(_, giver, _)| *giver != reveal.giver);
    all
}

/// What the page shows: the organiser's steps, or a person's result read from the URL fragment.
#[derive(Clone, PartialEq)]
enum View {
    Organiser,
    Result(Reveal),
    BadLink,
}

#[component]
fn SantaPage(lang: &'static str) -> Element {
    let mut view = use_signal(|| View::Organiser);
    use_context_provider(|| view);
    use_effect(move || {
        let hash = url_hash();
        let hash = hash.trim_start_matches('#');
        if !hash.is_empty() {
            view.set(link::decode(hash).map(View::Result).unwrap_or(View::BadLink));
        }
    });
    let canonical = format!("{APP_BASE_URL}{}", path_of(lang));

    rsx! {
        PageTitle { text: tid!("santa-title-tag") }
        document::Meta { name: "description", content: tid!("santa-meta-description") }
        document::Link { rel: "canonical", href: canonical }
        for (code, path) in PAGES {
            document::Link { rel: "alternate", hreflang: code.to_string(), href: format!("{APP_BASE_URL}{path}") }
        }
        div { id: "santa-page", class: "w-full bg-base-200 min-h-dvh pb-16",
            header { class: "max-w-5xl mx-auto flex items-center justify-between gap-4 px-5 py-4",
                a { href: site_home(lang), class: "flex items-center gap-2 font-display text-lg font-bold",
                    img { src: LOGO, alt: "", width: "28", height: "28", class: "rounded-lg" }
                    "Counted"
                }
                nav { class: "hidden lg:flex items-center gap-5 text-sm",
                    a { href: site_features(lang), class: "link link-hover opacity-70 hover:opacity-100", {tid!("santa-nav-features")} }
                    a { href: site_guides(lang), class: "link link-hover opacity-70 hover:opacity-100", {tid!("santa-nav-guides")} }
                    a { href: "/help", class: "link link-hover opacity-70 hover:opacity-100", {tid!("santa-nav-help")} }
                    a { href: "/projects", class: "btn btn-primary btn-sm", {tid!("santa-open-app")} }
                }
                a { href: "/projects", class: "lg:hidden link link-hover text-sm font-semibold text-primary", {tid!("santa-app-link")} }
            }
            match view() {
                View::Organiser => rsx! { Organiser { lang } },
                View::Result(reveal) => rsx! { ResultView { lang, reveal } },
                View::BadLink => rsx! {
                    div { id: "santa-bad-link", role: "alert", class: "max-w-md mx-auto px-4",
                        div { class: "alert alert-warning", {tid!("santa-bad-link")} }
                        a { href: path_of(lang), class: "btn btn-primary w-full mt-4", {tid!("santa-organise-mine")} }
                    }
                },
            }
        }
    }
}

#[component]
fn Organiser(lang: &'static str) -> Element {
    let mut draft = use_signal(Draft::default);
    let mut step = use_signal(|| 1u8);
    let mut live = use_signal(|| false);
    use_effect(move || {
        live.set(true);
        let saved = state::load(crate::common::local_today());
        if saved.result.is_some() {
            step.set(4);
        }
        draft.set(saved);
    });
    let save = move || {
        state::save(&draft.peek());
    };

    rsx! {
        div { id: "santa-organiser-view",
        div { class: "max-w-5xl mx-auto px-4 flex flex-col lg:flex-row lg:items-center gap-6 lg:gap-12 lg:pt-8",
            div { class: "text-center lg:text-left flex flex-col gap-3 items-center lg:items-start pt-2 lg:flex-1 min-w-0",
                h1 { class: "font-display text-3xl sm:text-5xl font-bold tracking-tight", {tid!("santa-h1")} }
                p { class: "lg:hidden text-base-content/70 sm:text-lg", {tid!("santa-subtitle")} }
                p { class: "hidden lg:block text-base-content/70 text-lg", {tid!("santa-intro")} }
                div { class: "lg:hidden flex flex-wrap justify-center gap-2",
                    span { class: "badge badge-soft badge-primary", {tid!("santa-chip-no-email")} }
                    span { class: "badge badge-soft badge-primary", {tid!("santa-chip-no-account")} }
                    span { class: "badge badge-soft badge-primary", {tid!("santa-chip-nothing-stored")} }
                }
                ul { class: "hidden lg:flex flex-col gap-2 mt-3",
                    for tick in [tid!("santa-tick-free"), tid!("santa-tick-pairs"), tid!("santa-tick-private")] {
                        li { class: "flex items-center gap-2",
                            span { class: "text-success", CheckIcon { size: 20 } }
                            "{tick}"
                        }
                    }
                }
            }
            div { class: "w-full max-w-md mx-auto lg:mx-0 lg:flex-1",
            div { id: "santa-card", class: "card bg-base-100 shadow-sm",
                fieldset { class: "card-body gap-4 min-w-0", disabled: !live(),
                    match step() {
                        1 => rsx! { EventStep { draft, on_next: move |_| { save(); step.set(2) } } },
                        2 => rsx! { PeopleStep { draft, on_back: move |_| step.set(1), on_next: move |_| { save(); step.set(3) } } },
                        3 => rsx! { DrawStep { draft, on_back: move |_| step.set(2), on_drawn: move |_| { save(); step.set(4) } } },
                        _ => rsx! { LinksStep { lang, draft, on_new: move |_| { state::forget(); draft.set(Draft::default()); step.set(1) } } },
                    }
                }
            }
            p { class: "text-center text-xs text-base-content/60 mt-4", {tid!("santa-local-note")} }
            }
        }
        HowAndFaq { lang }
        }
    }
}

#[component]
fn StepHead(label: String, at: u8) -> Element {
    rsx! {
        div { class: "flex items-center justify-between",
            p { class: "text-xs font-bold uppercase tracking-wide text-primary", "{label}" }
            span { class: "flex gap-1.5", aria_hidden: "true",
                for i in 1..=3u8 {
                    span { class: if i == at { "h-2 w-5 rounded-full bg-primary" } else { "h-2 w-2 rounded-full bg-base-300" } }
                }
            }
        }
    }
}

#[component]
fn EventStep(draft: Signal<Draft>, on_next: EventHandler<()>) -> Element {
    let mut error = use_signal(|| None::<String>);
    let event = draft.read().event.clone();
    rsx! {
        StepHead { label: tid!("santa-step-event"), at: 1 }
        label { class: "flex flex-col gap-1",
            span { class: "text-sm font-semibold", {tid!("santa-event-name")} }
            input {
                id: "santa-name",
                class: "input w-full",
                maxlength: MAX_NAME as i64,
                autocomplete: "off",
                "data-form-type": "other",
                "data-1p-ignore": "true",
                "data-lpignore": "true",
                "data-bwignore": "true",
                aria_required: "true",
                aria_invalid: if error().is_some() { "true" },
                aria_describedby: if error().is_some() { "santa-event-error" },
                placeholder: tid!("santa-event-name-placeholder"),
                value: event.name.clone(),
                oninput: move |e| draft.write().event.name = cap(&e.value(), MAX_NAME),
            }
        }
        div { class: "grid grid-cols-2 gap-3",
            label { class: "flex flex-col gap-1",
                span { class: "text-sm font-semibold", {tid!("santa-event-date")} }
                input {
                    id: "santa-date",
                    class: "input w-full",
                    r#type: "date",
                    autocomplete: "off",
                    "data-form-type": "other",
                    "data-1p-ignore": "true",
                    "data-lpignore": "true",
                    "data-bwignore": "true",
                    value: event.date.clone(),
                    oninput: move |e| draft.write().event.date = e.value(),
                }
            }
            label { class: "flex flex-col gap-1",
                span { class: "text-sm font-semibold", {tid!("santa-event-budget")} }
                input {
                    id: "santa-budget",
                    class: "input w-full",
                    maxlength: MAX_SHORT as i64,
                    autocomplete: "off",
                    "data-form-type": "other",
                    "data-1p-ignore": "true",
                    "data-lpignore": "true",
                    "data-bwignore": "true",
                    placeholder: tid!("santa-event-budget-placeholder"),
                    value: event.budget.clone(),
                    oninput: move |e| draft.write().event.budget = cap(&e.value(), MAX_SHORT),
                }
            }
        }
        div { class: "flex flex-col gap-2",
            span { id: "santa-rules-label", class: "text-sm font-semibold",
                {tid!("santa-rules")}
                " "
                span { class: "font-normal text-base-content/60", {tid!("santa-optional")} }
            }
            div { class: "flex flex-wrap gap-2", role: "group", aria_labelledby: "santa-rules-label",
                for id in RULES {
                    button {
                        r#type: "button",
                        id: "santa-rule-{id}",
                        aria_pressed: event.rules.iter().any(|r| r == id),
                        class: if event.rules.iter().any(|r| r == id) { "btn btn-sm rounded-full btn-primary btn-soft" } else { "btn btn-sm rounded-full btn-outline" },
                        onclick: move |_| {
                            haptic(Haptic::Light);
                            let mut d = draft.write();
                            if let Some(at) = d.event.rules.iter().position(|r| r == id) {
                                d.event.rules.remove(at);
                            } else {
                                d.event.rules.push(id.to_string());
                            }
                        },
                        if event.rules.iter().any(|r| r == id) {
                            CheckIcon { size: 14 }
                        }
                        {rule_text(id)}
                    }
                }
            }
            input {
                id: "santa-other",
                class: "input w-full",
                maxlength: MAX_TEXT as i64,
                autocomplete: "off",
                "data-form-type": "other",
                "data-1p-ignore": "true",
                "data-lpignore": "true",
                "data-bwignore": "true",
                aria_label: tid!("santa-rule-other"),
                placeholder: tid!("santa-rule-other"),
                value: event.other.clone(),
                oninput: move |e| draft.write().event.other = cap(&e.value(), MAX_TEXT),
            }
        }
        if let Some(text) = error() {
            p { id: "santa-event-error", role: "alert", class: "text-sm text-error", "{text}" }
        }
        button {
            id: "santa-next-1",
            r#type: "button",
            class: "btn btn-primary w-full",
            onclick: move |_| {
                if draft.read().event.name.trim().is_empty() {
                    error.set(Some(tid!("santa-problem-event")));
                } else {
                    on_next.call(());
                }
            },
            {tid!("santa-next")}
        }
    }
}

#[component]
fn PeopleStep(draft: Signal<Draft>, on_back: EventHandler<()>, on_next: EventHandler<()>) -> Element {
    let mut typed = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut pair_a = use_signal(String::new);
    let mut pair_b = use_signal(String::new);
    let mut adding_pair = use_signal(|| false);
    let d = draft.read().clone();
    let people = d.people();
    let mut add = move || {
        let name = typed.peek().clone();
        match draft.write().add_person(&name) {
            Ok(()) => {
                typed.set(String::new());
                error.set(None);
            }
            Err(p) => error.set(Some(problem_text(p))),
        }
    };

    rsx! {
        StepHead { label: tid!("santa-step-people"), at: 2 }
        label { class: "flex items-center justify-between gap-3 rounded-box bg-base-200 px-3 py-2 text-sm",
            span { {tid!("santa-organiser-in")} }
            input {
                id: "santa-organiser-in",
                r#type: "checkbox",
                class: "toggle toggle-primary",
                checked: d.organiser_in,
                onchange: move |e| {
                    haptic(Haptic::Toggle(e.checked()));
                    draft.write().organiser_in = e.checked();
                },
            }
        }
        if d.organiser_in {
            label { class: "flex flex-col gap-1",
                span { class: "text-sm font-semibold", {tid!("santa-organiser-name")} }
                input {
                    id: "santa-organiser",
                    class: "input w-full",
                    maxlength: MAX_NAME as i64,
                    autocomplete: "off",
                    "data-form-type": "other",
                    "data-1p-ignore": "true",
                    "data-lpignore": "true",
                    "data-bwignore": "true",
                    aria_required: "true",
                    value: d.organiser.clone(),
                    oninput: move |e| draft.write().organiser = cap(&e.value(), MAX_NAME),
                }
            }
        }
        ul { id: "santa-people", class: "flex flex-col divide-y divide-base-200",
            for (i , name) in people.iter().cloned().enumerate() {
                li { key: "{name}", class: "flex items-center gap-3 py-1.5 min-h-12",
                    Avatar { name: name.clone(), index: i }
                    span { class: "flex-1 min-w-0 truncate",
                        "{name}"
                        if d.organiser_in && i == 0 {
                            " "
                            {tid!("santa-me")}
                        }
                    }
                    if !(d.organiser_in && i == 0) {
                        button {
                            r#type: "button",
                            class: "btn btn-ghost btn-sm btn-square",
                            aria_label: tid!("santa-remove", name: name.clone()),
                            onclick: {
                                let name = name.clone();
                                move |_| draft.write().remove_person(&name)
                            },
                            CloseIcon { size: 16 }
                        }
                    }
                }
            }
        }
        div { class: "flex gap-2",
            input {
                id: "santa-add",
                class: "input flex-1",
                maxlength: MAX_NAME as i64,
                autocomplete: "off",
                "data-form-type": "other",
                "data-1p-ignore": "true",
                "data-lpignore": "true",
                "data-bwignore": "true",
                aria_label: tid!("santa-add-person"),
                placeholder: tid!("santa-add-person"),
                value: typed(),
                oninput: move |e| typed.set(e.value()),
                onkeydown: move |e| {
                    if e.key() == Key::Enter {
                        e.prevent_default();
                        add();
                    }
                },
            }
            button { id: "santa-add-button", r#type: "button", class: "btn btn-soft btn-primary", onclick: move |_| add(), {tid!("santa-add")} }
        }
        div { class: "flex flex-col gap-2",
            span { id: "santa-pairs-label", class: "text-sm font-semibold", {tid!("santa-pairs")} }
            p { id: "santa-pairs-hint", class: "text-xs text-base-content/60 -mt-1", {tid!("santa-pairs-hint")} }
            for (a, b) in d.avoid.clone() {
                div { class: "flex items-center gap-2 rounded-box bg-warning/15 px-3 py-1.5 text-sm",
                    span { class: "flex-1 min-w-0 truncate", {tid!("santa-pair", a: a.clone(), b: b.clone())} }
                    button {
                        r#type: "button",
                        class: "btn btn-ghost btn-xs btn-square",
                        aria_label: tid!("santa-pair-remove"),
                        onclick: {
                            let (a, b) = (a.clone(), b.clone());
                            move |_| draft.write().avoid.retain(|(x, y)| !(x == &a && y == &b))
                        },
                        CloseIcon { size: 14 }
                    }
                }
            }
            if people.len() >= 2 && !adding_pair() {
                button {
                    id: "santa-pair-start",
                    r#type: "button",
                    class: "btn btn-sm btn-soft btn-primary self-start",
                    onclick: move |_| adding_pair.set(true),
                    PlusIcon { size: 16 }
                    {tid!("santa-pair-start")}
                }
            }
            if people.len() >= 2 && adding_pair() {
                div { class: "flex gap-2", role: "group", aria_labelledby: "santa-pairs-label", aria_describedby: "santa-pairs-hint",
                    select {
                        id: "santa-pair-a",
                        class: "select select-sm flex-1",
                        aria_label: format!("{} 1", tid!("santa-pairs")),
                        onchange: move |e| pair_a.set(e.value()),
                        option { value: "", "-" }
                        for p in d.pair_options(&pair_b()) {
                            option { value: "{p}", selected: pair_a() == p, "{p}" }
                        }
                    }
                    select {
                        id: "santa-pair-b",
                        class: "select select-sm flex-1",
                        aria_label: format!("{} 2", tid!("santa-pairs")),
                        onchange: move |e| pair_b.set(e.value()),
                        option { value: "", "-" }
                        for p in d.pair_options(&pair_a()) {
                            option { value: "{p}", selected: pair_b() == p, "{p}" }
                        }
                    }
                    button {
                        id: "santa-pair-add",
                        r#type: "button",
                        class: "btn btn-sm btn-soft btn-primary",
                        disabled: pair_a().is_empty() || pair_b().is_empty() || pair_a() == pair_b(),
                        onclick: move |_| {
                            draft.write().add_pair(&pair_a.peek(), &pair_b.peek());
                            pair_a.set(String::new());
                            pair_b.set(String::new());
                            adding_pair.set(false);
                        },
                        {tid!("santa-pair-add")}
                    }
                }
            }
        }
        if let Some(text) = error() {
            p { role: "alert", class: "text-sm text-error", "{text}" }
        }
        button {
            id: "santa-next-2",
            r#type: "button",
            class: "btn btn-primary w-full",
            onclick: move |_| match draft.read().people_problem() {
                Some(p) => error.set(Some(problem_text(p))),
                None => on_next.call(()),
            },
            {tid!("santa-next")}
        }
        button { r#type: "button", class: "btn btn-ghost text-primary w-full", onclick: move |_| on_back.call(()), {tid!("santa-back")} }
        p { class: "text-center text-xs text-base-content/60", {tid!("santa-min-people", count: MIN_PEOPLE as i64)} }
    }
}

#[component]
fn DrawStep(draft: Signal<Draft>, on_back: EventHandler<()>, on_drawn: EventHandler<()>) -> Element {
    let mut error = use_signal(|| None::<String>);
    let d = draft.read().clone();
    let summary = [Some(d.event.name.clone()), (!d.event.date.is_empty()).then(|| format_date_str(&d.event.date)), (!d.event.budget.is_empty()).then(|| d.event.budget.clone())]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
    rsx! {
        StepHead { label: tid!("santa-step-draw"), at: 3 }
        fieldset { class: "flex flex-col gap-2",
            legend { class: "text-sm font-semibold mb-2", {tid!("santa-kind")} }
            for (revealed , label , id) in [(false, tid!("santa-kind-secret"), "santa-secret"), (true, tid!("santa-kind-revealed"), "santa-revealed")] {
                label { class: if d.revealed == revealed { "flex items-center gap-3 rounded-box border-2 border-primary bg-primary/5 p-3" } else { "flex items-center gap-3 rounded-box border-2 border-base-300 p-3" },
                    input {
                        id,
                        r#type: "radio",
                        name: "santa-kind",
                        class: "radio radio-primary radio-sm",
                        checked: d.revealed == revealed,
                        onchange: move |_| draft.write().revealed = revealed,
                    }
                    span { class: "font-semibold", "{label}" }
                }
            }
        }
        div { class: "flex flex-col gap-2",
            span { id: "santa-per-label", class: "text-sm font-semibold", {tid!("santa-per-person")} }
            div { class: "grid grid-cols-2 gap-1 rounded-box bg-base-200 p-1", role: "group", aria_labelledby: "santa-per-label",
                for (count , label) in [(1usize, tid!("santa-one-person")), (2, tid!("santa-two-people"))] {
                    button {
                        r#type: "button",
                        id: "santa-per-{count}",
                        aria_pressed: d.per_person == count,
                        class: if d.per_person == count { "btn border-0 bg-base-100 shadow-sm" } else { "btn btn-ghost text-base-content/60" },
                        onclick: move |_| draft.write().per_person = count,
                        "{label}"
                    }
                }
            }
        }
        div { class: "rounded-box bg-base-200 px-3 py-2 text-sm",
            p { class: "font-semibold", "{summary}" }
            p { class: "text-base-content/70", {tid!("santa-summary", count: d.people().len() as i64)} }
        }
        if let Some(text) = error() {
            p { role: "alert", class: "text-sm text-error", "{text}" }
        }
        button {
            id: "santa-draw",
            r#type: "button",
            class: "btn btn-primary btn-lg w-full",
            onclick: move |_| {
                haptic(Haptic::Medium);
                let drawn = draft.write().run_draw(crate::common::local_today(), os_below);
                match drawn {
                    Ok(()) => on_drawn.call(()),
                    Err(p) => error.set(Some(problem_text(p))),
                }
            },
            GiftIcon { size: 22 }
            {tid!("santa-draw")}
        }
        button { r#type: "button", class: "btn btn-ghost text-primary w-full", onclick: move |_| on_back.call(()), {tid!("santa-back")} }
    }
}

#[component]
fn LinksStep(lang: &'static str, draft: Signal<Draft>, on_new: EventHandler<()>) -> Element {
    let mut flash = use_signal(|| None::<String>);
    let mut confirm_redraw = use_signal(|| false);
    let mut sharable = use_signal(|| false);
    use_effect(move || sharable.set(can_share()));
    let mut view = use_context::<Signal<View>>();
    let d = draft.read().clone();
    let people = d.people();
    rsx! {
        div { class: "flex flex-col items-center gap-2 text-center",
            span { class: "grid place-items-center w-14 h-14 rounded-full bg-success/15 text-success", CheckIcon { size: 28 } }
            h2 { class: "font-display text-2xl font-bold", {tid!("santa-drawn")} }
            p { class: "text-sm text-base-content/70", {tid!("santa-drawn-text")} }
        }
        ul { id: "santa-links", class: "flex flex-col divide-y divide-base-200",
            for (i , name) in people.iter().cloned().enumerate() {
                li { key: "{i}", class: "flex items-center gap-2 py-2",
                    Avatar { name: name.clone(), index: i }
                    span { class: "flex-1 min-w-0",
                        span { class: "block truncate font-semibold",
                            "{name}"
                            if d.organiser_in && i == 0 {
                                " "
                                {tid!("santa-me")}
                            }
                        }
                        match d.sent.get(i).copied().unwrap_or_default() {
                            Sent::Shared => rsx! { span { class: "text-xs font-semibold text-success", {tid!("santa-sent")} } },
                            Sent::Copied => rsx! { span { class: "text-xs font-semibold text-success", {tid!("santa-copied-mark")} } },
                            Sent::Not => rsx! {},
                        }
                    }
                    if d.organiser_in && i == 0 {
                        button {
                            id: "santa-see-mine",
                            r#type: "button",
                            class: "btn btn-sm btn-primary",
                            onclick: move |_| {
                                if let Some(reveal) = draft.read().reveal_for(0) {
                                    set_url_hash(&link::encode(&reveal));
                                    view.set(View::Result(reveal));
                                }
                            },
                            {tid!("santa-see-mine")}
                        }
                    } else {
                        if sharable() {
                        button {
                            id: "santa-share-{i}",
                            r#type: "button",
                            class: "btn btn-sm btn-primary",
                            onclick: move |_| {
                                haptic(Haptic::Light);
                                let Some(reveal) = draft.read().reveal_for(i) else { return };
                                let url = link_for(lang, &reveal);
                                let text = format!("{}\n{url}", tid!("santa-share-message", name: reveal.giver.clone(), event: reveal.event.name.clone()));
                                spawn(async move {
                                    let done = match share_message_outcome(&text).await {
                                        ShareOutcome::Shared => Sent::Shared,
                                        ShareOutcome::Dismissed => return,
                                        ShareOutcome::Unavailable if copy_text(&url).await => {
                                            flash.set(Some(tid!("santa-copied")));
                                            Sent::Copied
                                        }
                                        ShareOutcome::Unavailable => return,
                                    };
                                    draft.write().mark(i, done);
                                    state::save(&draft.peek());
                                });
                            },
                            ShareIcon { size: 16 }
                            {tid!("santa-share")}
                        }
                        }
                        button {
                            id: "santa-copy-{i}",
                            r#type: "button",
                            class: if sharable() { "btn btn-sm btn-square btn-soft btn-primary" } else { "btn btn-sm btn-primary" },
                            aria_label: tid!("santa-copy", name: name.clone()),
                            onclick: move |_| {
                                let Some(reveal) = draft.read().reveal_for(i) else { return };
                                let url = link_for(lang, &reveal);
                                spawn(async move {
                                    if copy_text(&url).await {
                                        draft.write().mark(i, Sent::Copied);
                                        state::save(&draft.peek());
                                        flash.set(Some(tid!("santa-copied")));
                                    }
                                });
                            },
                            CopyIcon { size: if sharable() { 18 } else { 16 } }
                            if !sharable() {
                                {tid!("santa-copy-short")}
                            }
                        }
                    }
                }
            }
        }
        if let Some(text) = flash() {
            p { role: "status", class: "text-xs text-base-content/70 text-center", "{text}" }
        }
        div { class: "alert alert-info alert-soft text-sm items-start",
            InfoIcon { size: 18 }
            span { {tid!("santa-links-note")} }
        }
        if confirm_redraw() {
            p { role: "alert", class: "text-sm text-warning text-center", {tid!("santa-redraw-warning")} }
        }
        button {
            id: "santa-redraw",
            r#type: "button",
            class: "btn btn-ghost text-primary w-full",
            onclick: move |_| {
                if !confirm_redraw() {
                    confirm_redraw.set(true);
                    return;
                }
                if draft.write().run_draw(crate::common::local_today(), os_below).is_ok() {
                    state::save(&draft.peek());
                }
                confirm_redraw.set(false);
            },
            {tid!("santa-redraw")}
        }
        button { id: "santa-new", r#type: "button", class: "btn btn-ghost btn-sm w-full", onclick: move |_| on_new.call(()), {tid!("santa-new")} }
    }
}

#[component]
fn ResultView(lang: &'static str, reveal: Reveal) -> Element {
    let event = reveal.event.clone();
    rsx! {
        div { id: "santa-result", class: "max-w-md mx-auto px-4 flex flex-col gap-4",
            div { class: "relative overflow-hidden rounded-3xl bg-gradient-to-br from-primary to-accent text-primary-content p-7 text-center flex flex-col gap-1",
                span { class: "absolute -right-16 -top-20 w-44 h-44 rounded-full bg-white/10", aria_hidden: "true" }
                p { class: "relative text-sm opacity-90", {tid!("santa-you-give", name: reveal.giver.clone())} }
                p { id: "santa-receiver", class: "relative font-display text-4xl font-bold break-words", {receivers_text(&reveal.receivers)} }
            }
            div { class: "card bg-base-100 shadow-sm",
                div { class: "card-body gap-2",
                    p { class: "font-display text-lg font-bold break-words", "{event.name}" }
                    if !event.date.is_empty() {
                        p { class: "flex justify-between text-sm",
                            span { class: "text-base-content/70", {tid!("santa-event-date")} }
                            b { {format_date_str(&event.date)} }
                        }
                    }
                    if !event.budget.is_empty() {
                        p { class: "flex justify-between text-sm",
                            span { class: "text-base-content/70", {tid!("santa-event-budget")} }
                            b { "{event.budget}" }
                        }
                    }
                    if !event.rules.is_empty() || !event.other.is_empty() {
                        div { class: "flex flex-wrap gap-2 border-t border-base-200 pt-2",
                            for id in event.rules.clone() {
                                span { class: "badge badge-soft badge-primary", {rule_text(&id)} }
                            }
                            if !event.other.is_empty() {
                                span { class: "badge badge-soft badge-primary break-all h-auto", "{event.other}" }
                            }
                        }
                    }
                }
            }
            if reveal.all.is_empty() {
                p { class: "text-center text-xs text-base-content/60", {tid!("santa-keep-secret")} }
            } else {
                div { id: "santa-all", class: "card bg-base-100 shadow-sm",
                    div { class: "card-body gap-0 py-3",
                        p { class: "text-sm font-semibold pb-1", {tid!("santa-all-pairs")} }
                        for (i , giver , receivers) in own_first(&reveal) {
                            p { class: if giver == reveal.giver { "flex items-center gap-2 py-2.5 border-t border-base-200 font-bold" } else { "flex items-center gap-2 py-2.5 border-t border-base-200" },
                                Avatar { name: giver.clone(), index: i }
                                span { class: "min-w-0 truncate",
                                    "{giver}"
                                    if giver == reveal.giver {
                                        " "
                                        {tid!("santa-you")}
                                    }
                                }
                                span { class: "shrink-0 text-base-content/60", RightArrowIcon { size: 18 } }
                                span { class: "min-w-0 break-words", {receivers_text(&receivers)} }
                            }
                        }
                    }
                }
            }
            div { class: "flex items-center gap-3 rounded-box border border-dashed border-primary/40 p-4",
                div { class: "flex-1 text-sm",
                    b { {tid!("santa-cta-title")} }
                    br {}
                    span { class: "text-base-content/70", {tid!("santa-cta-text")} }
                }
                a { href: site_home(lang), class: "btn btn-sm btn-soft btn-primary", {tid!("santa-cta")} }
            }
            a { href: path_of(lang), class: "link link-primary text-sm text-center font-semibold", {tid!("santa-organise-mine")} }
        }
    }
}

#[component]
fn HowAndFaq(lang: &'static str) -> Element {
    let faq = [
        (tid!("santa-faq-email-q"), tid!("santa-faq-email-a")),
        (tid!("santa-faq-organiser-q"), tid!("santa-faq-organiser-a")),
        (tid!("santa-faq-seen-q"), tid!("santa-faq-seen-a")),
        (tid!("santa-faq-lost-q"), tid!("santa-faq-lost-a")),
    ];
    rsx! {
        section { class: "bg-base-100 mt-14 py-14",
            div { class: "max-w-5xl mx-auto px-4 flex flex-col gap-8",
                h2 { class: "font-display text-2xl sm:text-3xl font-bold", {tid!("santa-how")} }
                div { class: "grid sm:grid-cols-3 gap-6",
                    for (n , title , text) in [(1, tid!("santa-how-1-title"), tid!("santa-how-1")), (2, tid!("santa-how-2-title"), tid!("santa-how-2")), (3, tid!("santa-how-3-title"), tid!("santa-how-3"))] {
                        div { class: "flex flex-col gap-1",
                            span { class: "grid place-items-center w-10 h-10 mb-2 rounded-full bg-primary/10 text-primary font-bold", "{n}" }
                            h3 { class: "font-display font-bold text-lg", "{title}" }
                            p { class: "text-base-content/70", "{text}" }
                        }
                    }
                }
            }
        }
        section { class: "max-w-5xl mx-auto px-4 pt-14 flex flex-col gap-3",
            h2 { class: "font-display text-2xl sm:text-3xl font-bold mb-5", {tid!("santa-faq")} }
            for (q , a) in faq {
                details { class: "rounded-box bg-base-100 shadow-sm px-5 py-4",
                    summary { class: "font-semibold cursor-pointer", "{q}" }
                    p { class: "mt-2 text-base-content/70", "{a}" }
                }
            }
            div { class: "flex flex-wrap items-center justify-between gap-6 rounded-3xl p-8 mt-14 bg-gradient-to-br from-primary to-accent text-primary-content",
                div { class: "flex flex-col gap-1",
                    p { class: "font-display text-2xl font-bold", {tid!("santa-banner-title")} }
                    p { class: "opacity-90", {tid!("santa-banner-text")} }
                }
                a { href: site_home(lang), class: "btn border-0 bg-base-100 text-primary", {tid!("santa-banner-cta")} }
            }
        }
    }
}
