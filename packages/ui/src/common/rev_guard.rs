//! Every request that rewrites a row with a `rev` (SPEC 15.9.3) is sent from one place that names
//! it, tested there: the endpoint named anywhere else, by a call, an alias or a reference, could be
//! sent without `expected_rev`.

use std::path::{Path, PathBuf};

/// Each endpoint, and the only files allowed to name it. `queue_replay.rs` sends the entries 3.4.0
/// queued as they were stored (SPEC 15.9.5); `write_fresh_rows.rs` sends what `write_fresh` built
/// on the row it read.
const WRITERS: &[(&str, &[&str])] = &[
    ("update_project_by_id", &["common/project_write.rs", "common/queue_replay.rs", "common/write_fresh_rows.rs"]),
    ("edit_users", &["participants/participant_write.rs"]),
    ("edit_user", &[]),
    ("delete_user", &[]),
    ("edit_expense", &["common/queue_replay.rs", "common/write_fresh_rows.rs"]),
    ("delete_expense", &["common/queue_replay.rs", "common/write_fresh_rows.rs"]),
];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("readable src dir").flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// `name` as a whole identifier, whatever follows it, but on a line that is a comment or as the
/// whole of a string literal, as the queue's type tags `"edit_expense"` and `"delete_expense"` are:
/// neither can be a call, an alias or a reference.
fn names(text: &str, name: &str) -> bool {
    text.lines().filter(|line| !line.trim_start().starts_with("//")).any(|line| {
        line.match_indices(name).any(|(i, _)| {
            let before = line[..i].chars().next_back();
            let after = line[i + name.len()..].chars().next();
            let quoted = before == Some('"') && after == Some('"');
            !quoted && !before.is_some_and(is_ident) && !after.is_some_and(is_ident)
        })
    })
}

#[test]
fn every_rev_row_writer_goes_through_the_one_that_names_it() {
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    assert!(files.len() > 100, "the guard found {} files", files.len());
    let mut found = Vec::new();
    for file in files {
        let rel = file.strip_prefix(&src).unwrap().to_string_lossy().replace('\\', "/");
        if rel == "common/rev_guard.rs" {
            continue;
        }
        let text = std::fs::read_to_string(&file).expect("readable source");
        for (name, allowed) in WRITERS {
            if names(&text, name) {
                found.push((*name, rel.clone()));
                assert!(allowed.contains(&rel.as_str()), "{rel} names {name} outside the writers that send expected_rev");
            }
        }
    }
    for (name, allowed) in WRITERS {
        for file in *allowed {
            assert!(found.contains(&(*name, file.to_string())), "{file} no longer names {name}: update WRITERS");
        }
    }
}

/// The text of a file without its top-level test modules, wherever they sit: an inline one runs
/// from its `mod` line to the first `}` at the start of a line.
fn production(text: &str) -> String {
    let mut inside = false;
    text.lines()
        .filter(|line| {
            let opens = (line.starts_with("mod ") || line.starts_with("pub mod ")) && line.contains("tests");
            if opens && line.trim_end().ends_with('{') {
                inside = true;
                return false;
            }
            if inside {
                inside = !line.starts_with('}');
                return false;
            }
            !opens
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The queue's types up to 3.4.0 that a form no longer writes from 3.4.1, and the only files
/// whose code outside its tests may name them: the queue's own modules, which read, replay and
/// park them, and `queue_intent.rs`, which builds them under 3.4.0 only. `projects_page.rs` still
/// queues a status offline as an `edit_project` under both builds: the owner's rule that no status
/// is queued offline disagrees with the code, and is left to the owner (step B, open point).
const OLD_TYPES: &[&str] = &["EditExpense", "DeleteExpense", "EditProject", "UpdateProject"];
const READ_OLD_TYPES: &[&str] =
    &["common/offline_queue.rs", "common/queue_store.rs", "common/queue_send.rs", "common/queue_replay.rs", "common/queue_intent.rs", "projects/projects_page.rs"];

/// SPEC 15.9.5 R0: the one writer of the queue is `write_change_as`, which `write_ops` calls with
/// the build; nothing else writes an entry.
const STORE_WRITERS: &[&str] = &["write_change", "write_entries"];

#[test]
fn no_form_writes_a_type_up_to_3_4_0_but_through_queue_intent_and_every_entry_goes_through_r0() {
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    for file in files {
        let rel = file.strip_prefix(&src).unwrap().to_string_lossy().replace('\\', "/");
        if rel.ends_with("_tests.rs") || rel == "common/queue_model.rs" || rel == "common/rev_guard.rs" {
            continue;
        }
        let text = production(&std::fs::read_to_string(&file).expect("readable source"));
        for name in OLD_TYPES {
            assert!(!names(&text, name) || READ_OLD_TYPES.contains(&rel.as_str()), "{rel} names OpKind::{name} outside queue_intent");
        }
        for name in STORE_WRITERS {
            assert!(!names(&text, name) || rel == "common/queue_store.rs", "{rel} writes the queue through {name}, not write_change_as");
        }
    }
    let queue = production(&std::fs::read_to_string(src.join("common/offline_queue.rs")).unwrap());
    assert!(queue.contains("write_change_as(build, store, &raws)") && queue.contains("enqueue_as(BUILD, ops)"), "write_ops goes through R0 with the build");
}

/// Every form queues as the build production runs: outside the queue's own modules, code names
/// `BUILD`, never a build of its own choosing.
const NAME_A_BUILD: &[&str] = &[
    "common/offline_queue.rs",
    "common/queue_store.rs",
    "common/queue_send.rs",
    "common/queue_replay.rs",
    "common/queue_intent.rs",
    "common/project_write.rs",
    "common/write_fresh.rs",
    "common/write_fresh_rows.rs",
];

#[test]
fn no_form_names_a_build_but_through_build() {
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    for file in files {
        let rel = file.strip_prefix(&src).unwrap().to_string_lossy().replace('\\', "/");
        if rel.ends_with("_tests.rs") || rel == "common/queue_model.rs" || rel == "common/rev_guard.rs" || NAME_A_BUILD.contains(&rel.as_str()) {
            continue;
        }
        let text = production(&std::fs::read_to_string(&file).expect("readable source"));
        for name in ["V340", "V341", "V350"] {
            assert!(!names(&text, name), "{rel} names Build::{name}: a form passes BUILD");
        }
    }
}

#[test]
fn a_test_module_is_left_out_wherever_it_sits() {
    let text = "use a;\n#[cfg(test)]\nmod tests {\n    Build::V340\n}\nfn form() { BUILD }\nmod prepare_tests;\n";
    assert_eq!(production(text), "use a;\n#[cfg(test)]\nfn form() { BUILD }");
}

#[test]
fn a_name_counts_only_as_a_whole_identifier() {
    assert!(names("let w = edit_user;", "edit_user"));
    assert!(names("edit_users\n(x)", "edit_users"));
    assert!(!names("edit_users(x)", "edit_user"));
    assert!(!names("credit_user(x)", "edit_user"));
}

#[test]
fn a_comment_line_or_a_type_tag_is_no_name() {
    assert!(!names("Some(\"add_expense\" | \"edit_expense\" | \"delete_expense\") => x,", "edit_expense"));
    assert!(!names(r##"let old = r#"{"op":{"type":"delete_expense","id":3}}"#;"##, "delete_expense"));
    assert!(!names("    /// an `edit_expense` into a `write`", "edit_expense"));
    assert!(!names("  // edit_expense(x)", "edit_expense"));
    assert!(names("f(\"a\"); edit_expense(x); // \"edit_expense\"", "edit_expense"));
    assert!(names("use api::expenses::expenses_controller::{delete_expense as gone};", "delete_expense"));
    assert!(names("let x = 1; /* edit_expense */", "edit_expense"), "a block comment still counts");
    assert!(names("\"a\".then(edit_expense)", "edit_expense"));
}
