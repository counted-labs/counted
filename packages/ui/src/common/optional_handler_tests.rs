use dioxus::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

use crate::common::test_dom::{click, listener_ids};

#[component]
fn Press(#[props(default)] on_press: Option<EventHandler<()>>) -> Element {
    rsx! {
        if let Some(on_press) = on_press {
            button { onclick: move |_| on_press.call(()) }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Form {
    Inline,
    Callback,
    Made,
}

#[component]
fn Switch(form: Form) -> Element {
    let mut open = use_signal(|| false);
    let mut pressed = use_signal(|| 0);
    let mut renders = use_signal(|| 0);
    let stable = use_callback(move |_: ()| pressed += 1);
    rsx! {
        i { onclick: move |_| open.set(true) }
        u { onclick: move |_| renders += 1, "{renders}" }
        b { onclick: move |_| assert_eq!(pressed(), 1) }
        match (open(), form) {
            (false, _) => rsx! { Press {} },
            (true, Form::Inline) => rsx! { Press { on_press: move |_| pressed += 1 } },
            (true, Form::Callback) => rsx! { Press { on_press: stable } },
            (true, Form::Made) => rsx! { Press { on_press: true.then(|| EventHandler::new(move |_| pressed += 1)) } },
        }
    }
}

fn press_after_the_handler_appears(form: Form) {
    let mut dom = VirtualDom::new_with_props(Switch, SwitchProps { form });
    let first = dom.rebuild_to_vec();
    let [open, render, check] = listener_ids(&first, "click")[..] else { panic!("three buttons") };
    dom.runtime().handle_event("click", click(), open);
    let shown = dom.render_immediate_to_vec();
    let [press] = listener_ids(&shown, "click")[..] else { panic!("the handler's button") };
    dom.runtime().handle_event("click", click(), render);
    dom.render_immediate_to_vec();
    dom.runtime().handle_event("click", click(), press);
    dom.render_immediate_to_vec();
    dom.runtime().handle_event("click", click(), check);
}

/// Two branches that both start with the same component share one instance. Its optional handler goes
/// from none to an inline closure, which dies with that render's props: after the next render the press panics, and a
/// panic closes the app on a phone and freezes the web page.
#[test]
#[should_panic(expected = "Dropped")]
fn an_inline_handler_that_appears_on_a_shared_instance_is_freed() {
    press_after_the_handler_appears(Form::Inline);
}

#[test]
fn a_use_callback_or_a_made_handler_that_appears_can_be_pressed() {
    press_after_the_handler_appears(Form::Callback);
    press_after_the_handler_appears(Form::Made);
}

fn code_only(text: &str) -> String {
    text.lines().map(|l| if l.trim_start().starts_with("//") { "" } else { l }).collect::<Vec<_>>().join("\n")
}

fn block_at(text: &str, open: usize) -> Option<&str> {
    Some(&text[open + 1..super::list_keys_tests::closing_brace(text, open)?])
}

/// The component a branch starts with, and its body.
fn root(branch: &str) -> Option<(&str, &str)> {
    let mut branch = branch.trim_start();
    if let Some(inner) = branch.strip_prefix("rsx!") {
        branch = block_at(inner, inner.find('{')?)?.trim_start();
    }
    let brace = branch.find('{')?;
    let name = branch[..brace].trim().rsplit("::").next()?;
    let is_name = name.starts_with(|c: char| c.is_ascii_uppercase()) && name.chars().all(|c| c.is_alphanumeric());
    is_name.then_some((name, block_at(branch, brace)?))
}

/// `prop: move |..|` at the top level of a component's body.
fn inline_closures(body: &str, prop: &str) -> bool {
    let mut depth = 0;
    let mut at = 0;
    for (i, c) in body.char_indices() {
        match c {
            '{' | '(' => depth += 1,
            '}' | ')' => depth -= 1,
            _ => {}
        }
        if depth == 0 && i >= at && body[i..].starts_with(prop) && !body[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
            at = i + prop.len();
            if let Some(value) = body[at..].strip_prefix(':') {
                let value = value.trim_start();
                return value.starts_with("move |") || value.starts_with('|');
            }
        }
    }
    false
}

fn gives(body: &str, prop: &str) -> bool {
    body.match_indices(prop).any(|(i, _)| {
        !body[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_') && body[i + prop.len()..].trim_start().starts_with([':', ',', '}'])
    })
}

/// Each group is the bodies of one `if`/`else` chain, or of one `match`.
fn branches(text: &str) -> Vec<(usize, Vec<&str>)> {
    let mut groups = Vec::new();
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let start = offset;
        offset += line.len();
        let head = line.trim();
        if !head.ends_with('{') {
            continue;
        }
        let open = start + line.rfind('{').expect("ends with a brace");
        if head.starts_with("if ") || head.contains(" if ") {
            let (mut bodies, mut open) = (Vec::new(), open);
            while let Some(close) = super::list_keys_tests::closing_brace(text, open) {
                bodies.push(&text[open + 1..close]);
                let rest = &text[close + 1..];
                if !rest.trim_start().starts_with("else") {
                    break;
                }
                let line_end = rest.find('\n').unwrap_or(rest.len());
                let Some(next) = rest[..line_end].rfind('{') else { break };
                open = close + 1 + next;
            }
            groups.push((start, bodies));
        } else if head.starts_with("match ") || head.contains(" match ") {
            let Some(body) = block_at(text, open) else { continue };
            let mut bodies = Vec::new();
            let mut from = 0;
            while let Some(arrow) = body[from..].find("=> rsx! {") {
                let brace = from + arrow + "=> rsx! ".len();
                let Some(close) = super::list_keys_tests::closing_brace(body, brace) else { break };
                bodies.push(&body[brace + 1..close]);
                from = close;
            }
            groups.push((start, bodies));
        }
    }
    groups
}

/// The components' optional handlers, by component name.
fn optional_handlers(texts: &[(String, String)]) -> BTreeMap<String, BTreeSet<String>> {
    let mut found: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (_, text) in texts {
        let mut owner = String::new();
        for line in text.lines() {
            let words = line.trim_start().trim_start_matches("pub ").trim_start_matches("pub(crate) ").trim_start_matches("pub(super) ");
            for start in ["fn ", "struct "] {
                if let Some(rest) = words.strip_prefix(start) {
                    let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                    owner = name.strip_suffix("Props").unwrap_or(&name).to_string();
                }
            }
            for (i, _) in line.match_indices(": Option<EventHandler") {
                let prop: String = line[..i].chars().rev().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                found.entry(owner.clone()).or_default().insert(prop.chars().rev().collect());
            }
        }
    }
    found
}

fn freed_handlers(texts: &[(String, String)]) -> Vec<String> {
    let handlers = optional_handlers(texts);
    let mut bad = Vec::new();
    for (file, text) in texts {
        for (start, bodies) in branches(text) {
            let roots: Vec<_> = bodies.iter().filter_map(|b| root(b)).collect();
            for (name, body) in &roots {
                for prop in handlers.get(*name).into_iter().flatten() {
                    if inline_closures(body, prop) && roots.iter().any(|(other, b)| other == name && !gives(b, prop)) {
                        bad.push(format!("{file}:{} {name}.{prop}", text[..start].lines().count() + 1));
                    }
                }
            }
        }
    }
    bad
}

/// The fix is `use_callback`, passed by name.
#[test]
fn no_branch_gives_an_inline_handler_its_sibling_lacks() {
    let src = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    super::list_keys_tests::sources(&src, &mut files);
    let texts: Vec<(String, String)> = files
        .iter()
        .filter(|f| !f.ends_with("optional_handler_tests.rs"))
        .map(|f| {
            let shown = f.strip_prefix(&src).unwrap_or(f).display().to_string();
            (shown, code_only(&std::fs::read_to_string(f).expect("readable source")))
        })
        .collect();
    assert_eq!(freed_handlers(&texts), Vec::<String>::new());
}

#[test]
fn the_source_check_sees_the_pattern_in_an_if_and_in_a_match() {
    let bar = "fn Bar(\n    on_close: Option<EventHandler<()>>,\n)";
    let check = |body: &str| freed_handlers(&[("a.rs".into(), format!("{bar} {{}}\n{body}"))]).len();
    assert_eq!(check("if a {\n    Bar { \"x\" }\n} else {\n    Bar { on_close: move |_| b.set(1), \"x\" }\n}\n"), 1);
    assert_eq!(check("match a {\n    A => rsx! { Bar {} },\n    B => rsx! { Bar { on_close: move |_| b.set(1) } },\n}\n"), 1);
    assert_eq!(check("if a {\n    Bar { \"x\" }\n} else {\n    Bar { on_close: close, \"x\" }\n}\n"), 0);
    assert_eq!(check("if a {\n    Bar { on_close: move |_| c.set(1) }\n} else {\n    Bar { on_close: move |_| b.set(1) }\n}\n"), 0);
}
