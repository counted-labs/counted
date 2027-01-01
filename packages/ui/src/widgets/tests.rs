#[cfg(not(target_arch = "wasm32"))]
use super::view::{balance, list, Tone};
use super::*;

const DEC_26_14H: i64 = 1_798_290_000;
#[cfg(not(target_arch = "wasm32"))]
const PARIS: i32 = 3600;

#[cfg(not(target_arch = "wasm32"))]
fn plain(text: &str) -> String {
    text.replace(['\u{2068}', '\u{2069}'], "")
}

#[cfg(not(target_arch = "wasm32"))]
fn member(name: &str, balance: f64, me: bool) -> Member {
    Member { name: name.into(), balance, me }
}

#[cfg(not(target_arch = "wasm32"))]
fn group(id: u128, balance: Option<f64>, members: Vec<Member>) -> Snapshot {
    Snapshot {
        project_id: Uuid::from_u128(id),
        name: "Week-end Chamonix".into(),
        emoji: Some("⛰️".into()),
        currency: "EUR".into(),
        writable: true,
        kind: Kind::Group { balance, members, others: 0 },
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn personal(id: u128, month: u32, budget: Option<(f64, f64)>) -> Snapshot {
    Snapshot {
        project_id: Uuid::from_u128(id),
        name: "Mes dépenses".into(),
        emoji: None,
        currency: "EUR".into(),
        writable: true,
        kind: Kind::Personal(Some(Month { year: 2026, month, own: 612.1, groups: 248.3, budget, categories: Vec::new() })),
    }
}

fn store(placed: &[(i32, u128, bool)], projects: Vec<Snapshot>) -> WidgetStore {
    WidgetStore {
        lang: "fr".into(),
        synced_at: DEC_26_14H - 300,
        placed: placed.iter().map(|(w, p, hide)| (*w, Placement { project_id: Uuid::from_u128(*p), hide: *hide })).collect(),
        list: false,
        projects,
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_widget_the_app_never_wrote_asks_for_a_project_in_the_phone_language() {
    let view = balance(None, 7, "de", DEC_26_14H, PARIS);
    assert!(view.message);
    assert_eq!(view.open, "counted://widget/7");
    assert!(!view.text.is_empty());
    assert!(view.amount.is_empty());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_group_shows_my_balance_with_its_label_and_a_group_of_two_names_the_other() {
    let people = vec![member("Léa", -48.2, false), member("Moi", 48.2, true)];
    let s = store(&[(1, 10, false)], vec![group(10, Some(48.2), people)]);
    let view = balance(Some(&s), 1, "en", DEC_26_14H, PARIS);
    assert!(!view.message);
    assert_eq!((view.label.as_str(), view.tone), ("On vous doit", Tone::Pos));
    assert!(view.amount.contains("48,20"), "{}", view.amount);
    assert!(view.rows.is_empty() && view.chips.is_empty(), "two mirrored rows would say the balance twice");
    assert!(view.duo.as_deref().is_some_and(|d| d.contains("Léa") && d.contains("vous doit")), "{:?}", view.duo);
    assert_eq!(view.rows_description, view.duo.clone().unwrap());
    let owed = balance(Some(&store(&[(1, 10, false)], vec![group(10, Some(-5.0), vec![member("Léa", 5.0, false), member("Moi", -5.0, true)])])), 1, "en", DEC_26_14H, PARIS);
    assert!(owed.duo.as_deref().is_some_and(|d| d.contains("Vous devez à") && d.contains("Léa")), "{:?}", owed.duo);
    assert_eq!(view.open, format!("counted://projects/{}", Uuid::from_u128(10)));
    assert_eq!(view.add.as_deref(), Some(format!("counted://add/{}", Uuid::from_u128(10)).as_str()));

    let owe = balance(Some(&store(&[(1, 10, false)], vec![group(10, Some(-23.4), vec![])])), 1, "en", DEC_26_14H, PARIS);
    assert_eq!((owe.label.as_str(), owe.tone), ("Vous devez", Tone::Neg));
    assert!(owe.amount.contains("23,40") && !owe.amount.contains('-'), "{}", owe.amount);

    let settled = balance(Some(&store(&[(1, 10, false)], vec![group(10, Some(0.001), vec![])])), 1, "en", DEC_26_14H, PARIS);
    assert_eq!((settled.tone, settled.amount.as_str()), (Tone::Settled, ""));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn hidden_amounts_hide_every_figure_and_the_budget_bar() {
    let people = vec![member("Léa", -32.0, false), member("Tom", -16.2, false), member("Moi", 48.2, true)];
    let view = balance(Some(&store(&[(1, 10, true)], vec![group(10, Some(48.2), people)])), 1, "en", DEC_26_14H, PARIS);
    assert_eq!(view.amount, "•••");
    assert!(view.chips.is_empty() && view.rows.is_empty() && view.more.is_empty() && view.rows_description.is_empty());
    assert!(!view.description.contains("48"));

    let mut month = personal(20, 12, Some((1200.0, 860.4)));
    if let Kind::Personal(Some(m)) = &mut month.kind {
        m.categories = vec![Spend { category: "Hébergement".into(), name: Some("Logement".into()), amount: 420.0 }];
    }
    let mine = balance(Some(&store(&[(1, 20, true)], vec![month])), 1, "en", DEC_26_14H, PARIS);
    assert_eq!((mine.amount.as_str(), mine.bar, mine.foot.as_deref()), ("•••", None, None));
    assert!(mine.rows.is_empty() && mine.rows_description.is_empty());

    let unpicked = balance(Some(&store(&[(1, 10, true)], vec![group(10, None, vec![member("Léa", -3.0, false)])])), 1, "en", DEC_26_14H, PARIS);
    assert!(unpicked.message && unpicked.rows.is_empty() && !unpicked.description.contains("Léa"));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn hidden_amounts_say_neither_which_way_nor_with_whom() {
    let people = vec![member("Léa", 32.0, false), member("Moi", -32.0, true)];
    for b in [48.2, -23.4, 0.001] {
        let view = balance(Some(&store(&[(1, 10, true)], vec![group(10, Some(b), people.clone())])), 1, "en", DEC_26_14H, PARIS);
        assert!(view.hidden);
        assert_eq!((view.label.as_str(), view.tone, view.amount.as_str()), ("", Tone::Flat, "•••"), "{b}");
        assert!(view.chips.is_empty() && view.rows.is_empty() && view.duo.is_none(), "{b}");
        assert!(!view.description.contains("Léa") && !view.description.contains("devez") && !view.description.contains("doit"), "{}", view.description);
    }
    let shown = balance(Some(&store(&[(1, 10, false)], vec![group(10, Some(48.2), vec![])])), 1, "en", DEC_26_14H, PARIS);
    assert!(!shown.hidden);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_list_hides_a_project_its_balance_widget_hides() {
    let s = WidgetStore { list: true, ..store(&[(1, 10, true)], vec![group(10, Some(-3.0), vec![]), group(11, Some(5.0), vec![])]) };
    let view = list(Some(&s), "en", DEC_26_14H, PARIS);
    assert_eq!((view.rows[0].amount.as_str(), view.rows[0].label.as_str(), view.rows[0].hidden), ("•••", "", true));
    assert!(view.rows[1].amount.contains("5,00") && !view.rows[1].hidden, "{}", view.rows[1].amount);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_medium_widget_ranks_the_group_from_who_owes_most_and_says_who_pays_next() {
    let members = vec![member("Maximilian-Alexander", -30.2, false), member("Malik", -30.0, false), member("Clara", 12.0, false), member("Moi", 48.2, true)];
    let view = balance(Some(&store(&[(1, 10, false)], vec![group(10, Some(48.2), members)])), 1, "en", DEC_26_14H, PARIS);
    assert_eq!(view.rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["Maximilian-Alexander", "Malik", "Clara", "Vous"]);
    assert!(view.rows[0].amount.starts_with('\u{2212}') && view.rows[0].amount.contains("30,20"), "{}", view.rows[0].amount);
    assert!(view.rows[3].amount.starts_with('+') && view.rows[3].me && !view.rows[0].me);
    assert_eq!(view.rows.iter().map(|r| r.next.is_some()).collect::<Vec<_>>(), [true, false, false, false]);
    assert_eq!(view.rows[3].bar, 1.0);
    assert!((view.rows[0].bar + (30.2 / 48.2) as f32).abs() < 1e-4, "{}", view.rows[0].bar);
    assert_eq!(view.duo, None);
    assert_eq!(view.more[4], "", "the whole group drawn, nothing left to count");
    assert_eq!(plain(&view.more[2]), "+2 autres");
    assert!(view.rows_description.starts_with("Maximilian-Alexander") && view.rows_description.contains("paie"), "{}", view.rows_description);

    let me_first = vec![member("Moi", -23.4, true), member("Tom", -5.0, false), member("Léa", 28.4, false)];
    let owe = balance(Some(&store(&[(1, 10, false)], vec![group(10, Some(-23.4), me_first)])), 1, "en", DEC_26_14H, PARIS);
    assert!(owe.rows[0].me && owe.rows[0].next.is_some(), "it is my turn to pay");

    let settled = balance(Some(&store(&[(1, 10, false)], vec![group(10, Some(0.0), vec![member("Moi", 0.0, true), member("Léa", 4.0, false), member("Tom", -4.0, false)])])), 1, "en", DEC_26_14H, PARIS);
    assert!(settled.rows.is_empty(), "nothing for me to pay or get");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_group_i_have_not_joined_yet_shows_its_balances_and_no_add() {
    let view = balance(Some(&store(&[(1, 10, false)], vec![group(10, None, vec![member("Léa", -3.0, false), member("Tom", 3.0, false)])])), 1, "en", DEC_26_14H, PARIS);
    assert!(view.message);
    assert_eq!(view.rows.len(), 2);
    assert!(view.rows.iter().all(|r| !r.me));
    assert_eq!(view.add, None);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_big_group_keeps_me_and_the_three_who_owe_most_and_counts_the_rest() {
    let state = LocalStorageState::default();
    let ids = crate::ids::Directory::build();
    let mut data = crate::expenses::helpers::project_data::build(None, None, None);
    for (n, (name, balance)) in [("Moi", 60.0), ("Ana", -30.0), ("Ben", -20.0), ("Cyd", -10.0), ("Dan", -5.0), ("Eve", 3.0), ("Fay", 2.0)].into_iter().enumerate() {
        let id = ids.participant(n as i32 + 1);
        data.user_names.insert(id, name.into());
        data.summary.summary.insert(id, balance);
    }
    let ledgers = [GroupLedger { project_id: Uuid::from_u128(1), name: "Lisboa".into(), emoji: None, me: Some(ids.participant(1)), members: 7, data, rules: None }];
    let inputs = Inputs {
        state: &state,
        ledgers: &ledgers,
        uncounted: &crate::preferences::Uncounted::default(),
        fx: None,
        today: shared::time::Date::parse_ymd("2026-12-26").unwrap(),
        lang: "fr".into(),
        synced_at: Some(DEC_26_14H),
    };
    let written = build(Some(store(&[(7, 1, false)], vec![])), &Placed { balance: vec![7], list: false }, &inputs).unwrap();
    let Kind::Group { members, others, .. } = &written.projects[0].kind else { unreachable!() };
    assert_eq!(members.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(), ["Ana", "Ben", "Cyd", "Moi"]);
    assert_eq!(*others, 3, "the phone keeps no one it never draws");
    let view = balance(Some(&written), 7, "en", DEC_26_14H, PARIS);
    assert_eq!((plain(&view.more[4]), plain(&view.more[3])), ("+3 autres".to_string(), "+4 autres".to_string()));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_personal_medium_widget_shows_where_the_month_went() {
    let mut month = personal(20, 12, Some((1200.0, 860.4)));
    if let Kind::Personal(Some(m)) = &mut month.kind {
        m.categories = vec![Spend { category: "Hébergement".into(), name: Some("Logement".into()), amount: 420.0 }, Spend { category: "Nourriture".into(), name: None, amount: 236.1 }];
    }
    let view = balance(Some(&store(&[(1, 20, false)], vec![month])), 1, "en", DEC_26_14H, PARIS);
    assert_eq!(view.rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["Logement", "Nourriture"]);
    assert!((view.rows[0].bar - (420.0 / 860.4) as f32).abs() < 1e-4);
    assert!(view.rows.iter().all(|r| r.next.is_none() && !r.amount.starts_with('+')));
    assert!(view.foot.is_some(), "the budget keeps its line");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_personal_project_shows_its_month_never_a_balance() {
    let view = balance(Some(&store(&[(1, 20, false)], vec![personal(20, 12, Some((1200.0, 860.4)))])), 1, "en", DEC_26_14H, PARIS);
    assert!(view.personal);
    assert_eq!(view.title, "Décembre");
    assert_eq!(view.label, "Vous avez dépensé");
    assert!(view.amount.contains("860,40"), "{}", view.amount);
    assert_eq!(view.tone, Tone::Flat);
    assert!((view.bar.unwrap() - 0.717).abs() < 0.01);
    assert!(view.foot.as_deref().unwrap().contains("339,60"));
    assert_eq!(view.add.as_deref(), Some("counted://add"));

    let over = balance(Some(&store(&[(1, 20, false)], vec![personal(20, 12, Some((800.0, 884.5)))])), 1, "en", DEC_26_14H, PARIS);
    assert!(over.over);
    assert!(over.foot.as_deref().unwrap().contains("84,50"));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn last_months_total_is_not_shown_as_this_months() {
    let view = balance(Some(&store(&[(1, 20, false)], vec![personal(20, 11, None)])), 1, "en", DEC_26_14H, PARIS);
    assert!(view.message);
    assert_eq!(view.title, "Décembre");
    assert!(view.amount.is_empty());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_project_no_longer_written_shows_as_gone_and_asks_again() {
    let view = balance(Some(&store(&[(1, 10, false)], vec![])), 1, "en", DEC_26_14H, PARIS);
    assert!(view.message);
    assert_eq!(view.open, "counted://widget/1");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_sync_time_stays_true_however_long_the_widget_is_not_redrawn() {
    let s = store(&[(1, 10, false)], vec![group(10, Some(1.0), vec![])]);
    assert_eq!(balance(Some(&s), 1, "en", DEC_26_14H, PARIS).time.as_deref(), Some("13:55"));
    let later = balance(Some(&s), 1, "en", DEC_26_14H + 3 * 86_400, PARIS);
    assert_eq!(later.time.as_deref(), Some("26 Déc"));
    assert!(later.stale && !balance(Some(&s), 1, "en", DEC_26_14H, PARIS).stale);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_closed_project_offers_no_add_button() {
    let mut closed = group(10, Some(5.0), vec![]);
    closed.writable = false;
    assert_eq!(balance(Some(&store(&[(1, 10, false)], vec![closed])), 1, "en", DEC_26_14H, PARIS).add, None);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_list_shows_every_project_written_and_says_when_there_is_none() {
    let s = WidgetStore { list: true, ..store(&[], vec![personal(20, 12, None), group(10, Some(-3.0), vec![])]) };
    let view = list(Some(&s), "en", DEC_26_14H, PARIS);
    assert_eq!(view.rows.len(), 2);
    assert!(view.rows[0].personal);
    assert_eq!(view.empty, None);
    assert!(list(None, "fr", DEC_26_14H, PARIS).empty.is_some());
}

#[test]
fn no_widget_placed_leaves_nothing_on_disk_and_a_removed_one_is_forgotten() {
    let state = LocalStorageState::default();
    let inputs = Inputs {
        state: &state,
        ledgers: &[],
        uncounted: &crate::preferences::Uncounted::default(),
        fx: None,
        today: shared::time::Date::parse_ymd("2026-12-26").unwrap(),
        lang: "fr".into(),
        synced_at: Some(DEC_26_14H),
    };
    assert_eq!(build(Some(store(&[(1, 10, false)], vec![])), &Placed::default(), &inputs), None);
    let kept = build(Some(store(&[(1, 10, false), (2, 11, false)], vec![])), &Placed { balance: vec![2], list: false }, &inputs).unwrap();
    assert_eq!(kept.placed.keys().copied().collect::<Vec<_>>(), vec![2]);
    assert_eq!(kept.synced_at, DEC_26_14H);
    assert!(kept.projects.is_empty(), "a project this device no longer decrypts is not written");
}

#[test]
fn a_group_where_i_am_not_picked_yet_is_offered() {
    let state = LocalStorageState::default();
    let id = Uuid::from_u128(12);
    let ledgers = [GroupLedger { project_id: id, name: "Messenger reçu".into(), emoji: None, me: None, members: 2, data: crate::expenses::helpers::project_data::build(None, None, None), rules: None }];
    let inputs = Inputs {
        state: &state,
        ledgers: &ledgers,
        uncounted: &crate::preferences::Uncounted::default(),
        fx: None,
        today: shared::time::Date::parse_ymd("2026-12-26").unwrap(),
        lang: "fr".into(),
        synced_at: Some(DEC_26_14H),
    };
    assert_eq!(choices(&state, &ledgers), vec![id]);
    let rows = pick_rows(&inputs);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, "Messenger reçu");
}

#[test]
fn a_widget_draws_the_tile_the_home_list_draws() {
    let state = LocalStorageState::default();
    let ledger = |id: u128, name: &str, emoji: Option<&str>| GroupLedger {
        project_id: Uuid::from_u128(id),
        name: name.into(),
        emoji: emoji.map(Into::into),
        me: None,
        members: 2,
        data: crate::expenses::helpers::project_data::build(None, None, None),
        rules: None,
    };
    let ledgers = [ledger(1, "Week-end à Saint-Jean-de-Luz", None), ledger(2, "Lisboa", None), ledger(3, "Coloc", Some("🏠"))];
    let inputs = Inputs {
        state: &state,
        ledgers: &ledgers,
        uncounted: &crate::preferences::Uncounted::default(),
        fx: None,
        today: shared::time::Date::parse_ymd("2026-12-26").unwrap(),
        lang: "fr".into(),
        synced_at: Some(DEC_26_14H),
    };
    for l in &ledgers {
        let (text, is_emoji) = crate::common::tile_text(&l.name, l.emoji.as_deref());
        assert_eq!(snapshot(l.project_id, &inputs).unwrap().emoji, is_emoji.then_some(text), "{}", l.name);
    }
    let written = build(Some(store(&[(7, 1, false)], vec![])), &Placed { balance: vec![7], list: true }, &inputs).unwrap();
    assert_eq!(written.projects.len(), 3, "a list placed before the next sync shows every project at once");
    let written = build(Some(store(&[(7, 1, false)], vec![])), &Placed { balance: vec![7], list: false }, &inputs).unwrap();
    assert_eq!(written.projects.len(), 1, "without a list, only the placed project is kept on the phone");
}

#[test]
fn a_row_kept_only_for_the_list_keeps_no_one_else_s_name() {
    let state = LocalStorageState::default();
    let ids = crate::ids::Directory::build();
    let (me, lea) = (ids.participant(1), ids.participant(2));
    let ledger = |id: u128| {
        let mut data = crate::expenses::helpers::project_data::build(None, None, None);
        data.user_names.insert(lea, "Léa".into());
        data.summary.summary.insert(me, 32.0);
        data.summary.reimbursement_suggestions.push(shared::ReimbursementSuggestion { amount: 32.0, user_id_debtor: lea, user_id_payer: me });
        GroupLedger { project_id: Uuid::from_u128(id), name: "Lisboa".into(), emoji: None, me: Some(me), members: 2, data, rules: None }
    };
    let ledgers = [ledger(1), ledger(2)];
    let inputs = Inputs {
        state: &state,
        ledgers: &ledgers,
        uncounted: &crate::preferences::Uncounted::default(),
        fx: None,
        today: shared::time::Date::parse_ymd("2026-12-26").unwrap(),
        lang: "fr".into(),
        synced_at: Some(DEC_26_14H),
    };
    let written = build(Some(store(&[(7, 1, false)], vec![])), &Placed { balance: vec![7], list: true }, &inputs).unwrap();
    let top = |id: u128| match &written.projects.iter().find(|p| p.project_id == Uuid::from_u128(id)).unwrap().kind {
        Kind::Group { members, .. } => members.len(),
        Kind::Personal(_) => unreachable!(),
    };
    assert_eq!((top(1), top(2)), (1, 0), "the placed project keeps who owes, the list's other rows never draw it");
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn the_widget_process_opens_the_sealed_store_with_the_key_alone() {
    let dir = std::env::temp_dir().join(format!("counted-widgets-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let key = [7u8; 32];
    let s = store(&[(3, 10, false)], vec![group(10, Some(12.0), vec![])]);
    let sealed = crate::common::store_seal::seal(&key, STORE, &serde_json::to_vec(&s).unwrap()).unwrap();
    std::fs::write(dir.join(format!("{STORE}.json")), sealed).unwrap();
    let json = views_json(&dir, Some(&key), &[3], "en", DEC_26_14H, PARIS).unwrap();
    assert!(json.contains("12,00"), "{json}");
    let wrong = views_json(&dir, Some(&[8u8; 32]), &[3], "en", DEC_26_14H, PARIS).unwrap();
    assert!(!wrong.contains("12,00"), "another key opens nothing: {wrong}");
    std::fs::remove_dir_all(dir).unwrap();
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn android_labels_follow_the_ftl() {
    let res = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../mobile/android-res");
    let mut checked = 0;
    for entry in std::fs::read_dir(&res).unwrap() {
        let dir = entry.unwrap().path();
        let Ok(xml) = std::fs::read_to_string(dir.join("widget_strings.xml")) else { continue };
        let suffix = dir.file_name().unwrap().to_str().unwrap().trim_start_matches("values").trim_start_matches('-').to_string();
        let lang = match suffix.as_str() {
            "" => "en",
            "b+sr+Latn" => "sr",
            "nb" => "no",
            other => other,
        };
        for (name, key) in [("widget_label_balance", "widget-label-balance"), ("widget_label_list", "widget-label-list")] {
            let want = crate::i18n::translate_in(lang, key, None).unwrap().replace('\'', "\\'");
            assert!(xml.contains(&format!("<string name=\"{name}\">{want}</string>")), "{suffix}: {name} is not {want}");
        }
        checked += 1;
    }
    assert_eq!(checked, crate::i18n::SUPPORTED.len());
}
