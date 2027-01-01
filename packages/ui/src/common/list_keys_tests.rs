use dioxus::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::common::test_dom::texts;

thread_local! {
    static MOUNTS: Cell<u32> = const { Cell::new(0) };
}

#[derive(Clone)]
struct Order(Rc<RefCell<Vec<u32>>>);

/// Never equal, so a re-render of the harness reaches the list.
impl PartialEq for Order {
    fn eq(&self, _: &Self) -> bool {
        false
    }
}

#[component]
fn Row(id: u32) -> Element {
    let first = use_hook(|| {
        MOUNTS.with(|m| m.set(m.get() + 1));
        id
    });
    rsx! { li { "{first}:{id}" } }
}

#[component]
fn KeyOnRoot(order: Order) -> Element {
    let ids = order.0.borrow().clone();
    rsx! {
        ul {
            for id in ids {
                Row { key: "{id}", id }
            }
        }
    }
}

#[component]
fn NoKey(order: Order) -> Element {
    let ids = order.0.borrow().clone();
    rsx! {
        ul {
            for id in ids {
                Row { id }
            }
        }
    }
}

#[component]
fn KeyInMap(order: Order) -> Element {
    let ids = order.0.borrow().clone();
    rsx! {
        ul {
            {ids.into_iter().map(|id| {
                let shown = id;
                rsx! { Row { key: "{shown}", id: shown } }
            })}
        }
    }
}

#[component]
fn KeyInBlock(order: Order) -> Element {
    let ids = order.0.borrow().clone();
    rsx! {
        ul {
            for id in ids {
                {
                    let shown = id;
                    rsx! { Row { key: "{shown}", id: shown } }
                }
            }
        }
    }
}

struct Outcome {
    remounts: u32,
    mismatched: Vec<String>,
}

fn reorder(app: fn(OrderProps) -> Element) -> Outcome {
    let order = Order(Rc::new(RefCell::new(vec![1, 2, 3])));
    let mut dom = VirtualDom::new_with_props(app, OrderProps { order: order.clone() });
    dom.rebuild_to_vec();
    MOUNTS.with(|m| m.set(0));
    *order.0.borrow_mut() = vec![3, 1, 2];
    dom.mark_dirty(ScopeId::APP);
    let edits = dom.render_immediate_to_vec();
    let mismatched = texts(&edits)
        .into_iter()
        .filter(|t| t.split_once(':').is_some_and(|(a, b)| a != b))
        .collect();
    Outcome { remounts: MOUNTS.with(|m| m.get()), mismatched }
}

#[derive(Props, Clone, PartialEq)]
struct OrderProps {
    order: Order,
}

/// A row that keeps state (an open sheet, a confirm) must stay with its item when a cached list is
/// replaced by a reordered live one. The key on the loop body's root does that: the rows move.
#[test]
fn a_key_on_the_loop_root_moves_rows_with_their_state() {
    let outcome = reorder(|p| rsx! { KeyOnRoot { order: p.order } });
    assert_eq!(outcome.remounts, 0);
    assert!(outcome.mismatched.is_empty(), "{:?}", outcome.mismatched);
}

/// Dioxus reads a loop's key only from an Element or Component root (`implicit_key`); inside a
/// `{ block }` it keys a one-item fragment, so every row after a change is rebuilt, its state lost.
#[test]
fn a_key_inside_a_block_body_rebuilds_every_row() {
    let outcome = reorder(|p| rsx! { KeyInBlock { order: p.order } });
    assert_eq!(outcome.remounts, 3);
}

/// Without a key a reorder patches rows in place: each row's state stays at its position and now
/// belongs to another item.
#[test]
fn without_a_key_row_state_follows_the_position_not_the_item() {
    let outcome = reorder(|p| rsx! { NoKey { order: p.order } });
    assert!(!outcome.mismatched.is_empty());
}

/// The fix for a row that needs locals first: an iterator whose `rsx!` has the keyed component at
/// its root.
#[test]
fn a_key_at_the_root_of_a_mapped_rsx_moves_rows() {
    let outcome = reorder(|p| rsx! { KeyInMap { order: p.order } });
    assert_eq!(outcome.remounts, 0);
    assert!(outcome.mismatched.is_empty(), "{:?}", outcome.mismatched);
}

pub(super) fn sources(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("readable src dir").flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

pub(super) fn closing_brace(text: &str, open: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let (mut depth, mut in_str, mut i) = (0i32, false, open);
    while i < bytes.len() {
        let c = bytes[i];
        if in_str {
            if c == b'\\' {
                i += 1;
            } else if c == b'"' {
                in_str = false;
            }
        } else if c == b'"' {
            in_str = true;
        } else if c == b'{' {
            depth += 1;
        } else if c == b'}' {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
        i += 1;
    }
    None
}

fn names_a_key(text: &str) -> bool {
    text.match_indices("key:").any(|(i, _)| i == 0 || !text.as_bytes()[i - 1].is_ascii_alphanumeric() && text.as_bytes()[i - 1] != b'_')
}

/// Every component a `for` loop renders carries a key on the loop body's root, and no loop keys a
/// row from inside a `{ block }` (the tests above show both failures; `.map(|x| rsx! { .. })` is the
/// form for a row that needs locals first).
#[test]
fn every_rsx_loop_keys_its_rows_on_the_root() {
    let src = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    let mut bad = Vec::new();
    for file in files.iter().filter(|f| !f.ends_with("list_keys_tests.rs")) {
        let text = std::fs::read_to_string(file).expect("readable source");
        if !text.contains("rsx!") {
            continue;
        }
        let mut offset = 0;
        for line in text.split_inclusive('\n') {
            let start = offset;
            offset += line.len();
            let head = line.trim();
            if !(head.starts_with("for ") && head.contains(" in ") && head.ends_with('{')) {
                continue;
            }
            let open = start + line.rfind('{').expect("ends with a brace");
            let Some(close) = closing_brace(&text, open) else { continue };
            let body = text[open + 1..close].trim();
            let line_no = text[..start].lines().count() + 1;
            let shown = format!("{}:{line_no}", file.strip_prefix(&src).unwrap_or(file).display());
            if body.starts_with('{') {
                if names_a_key(body) && body.contains("rsx!") {
                    bad.push(format!("{shown} keys a row inside a block"));
                }
            } else if body.starts_with(|c: char| c.is_ascii_uppercase()) {
                let Some(brace) = body.find('{') else { continue };
                let Some(end) = closing_brace(body, brace) else { continue };
                if body[..brace].trim().chars().all(|c| c.is_alphanumeric() || c == '_' || c == ':' || c == '<' || c == '>')
                    && !names_a_key(&body[..=end])
                {
                    bad.push(format!("{shown} renders a component without a key"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
