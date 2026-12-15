//! Import a project from a JSON file or the clipboard (docs/plans/json-import.md,
//! docs/plans/json-import-security.md). `plan` is the one door: every source hands it bytes.

pub mod export_dialect;
pub mod json;
pub mod money;
pub mod plan;

pub use plan::{balances, plan, Dialect, Field, ImportPlan, Place, PlannedEntry, Problem, ProblemKind, Refusal, PROBLEMS_MARKER, PROMPT, PROMPT_FIRST_LINE};

#[cfg(test)]
mod tests {
    use super::*;
    use shared::ExpenseType;

    const SMALL: &str = include_str!("fixtures/export_small.json");
    const GROUP: &str = include_str!("fixtures/export_group.json");
    const OPEN_BOOKS: &str = include_str!("fixtures/open_books.json");

    fn ok(text: &str) -> ImportPlan {
        match plan(text.as_bytes()) {
            Ok(p) => p,
            Err(e) => panic!("refused: {e:?}"),
        }
    }

    fn problems(text: &str) -> Vec<ProblemKind> {
        match plan(text.as_bytes()) {
            Err(Refusal::Problems { shown, .. }) => shown.into_iter().map(|p| p.kind).collect(),
            other => panic!("expected problems, got {other:?}"),
        }
    }

    fn file(participants: &str, expenses: &str) -> String {
        format!(
            r#"{{"format": "counted-import", "version": 1, "project": {{"name": "Ski", "currency": "EUR"}}, "participants": {participants}, "expenses": [{expenses}]}}"#
        )
    }

    fn abc(expenses: &str) -> String {
        file(r#"["Alice", "Bob", "Chloé"]"#, expenses)
    }

    /// IMPORT.md's example: the deposit comes back to Chloé and belongs to all three, so she owes
    /// the other two their part.
    #[test]
    fn a_gain_counts_against_whoever_received_it_in_the_balances_shown() {
        let p = ok(&abc(r#"{ "date": "2026-03-01", "name": "Deposit returned", "amount": 600, "type": "gain", "paid_by": "Chloé" }"#));
        assert_eq!(p.entries[0].kind, ExpenseType::Gain);
        assert_eq!(balances(&p), vec![20000, 20000, -40000]);
    }

    #[test]
    fn the_first_real_export_reads_back_settled() {
        let p = ok(SMALL);
        assert_eq!(p.dialect, Dialect::CountedExport);
        assert_eq!(p.participants, vec!["Ana", "Bilal", "Chen"]);
        assert_eq!(p.entries.len(), 5);
        assert_eq!(p.entries.iter().filter(|e| e.kind == ExpenseType::Transfer).count(), 4);
        assert_eq!(balances(&p), vec![0, 0, 0]);
        assert!(p.removed_unknown, "today's export does not record removed participants");
        assert_eq!((p.cents_adjusted, p.inferred_categories, p.legacy_negatives), (0, 0, 0));
    }

    #[test]
    fn the_second_real_export_keeps_every_cent_and_balance() {
        let p = ok(GROUP);
        assert_eq!(p.participants.len(), 13);
        assert_eq!(p.entries.len(), 6);
        let deposit = p.entries.iter().find(|e| e.name == "Acompte").unwrap();
        assert_eq!(deposit.kind, ExpenseType::Transfer);
        assert_eq!(deposit.payers.len(), 11, "one transfer, eleven senders");
        let visit = p.entries.iter().find(|e| e.name == "Visite").unwrap();
        assert_eq!(visit.debtors.iter().map(|(_, c)| *c).sum::<i64>(), 4000);
        assert_eq!(visit.debtors.first(), Some(&(0, 308)));
        assert_eq!(visit.debtors.last(), Some(&(12, 307)));
        assert_eq!(
            balances(&p),
            vec![21721, 169, -2331, -2331, -2331, -2330, 1577, -2330, -2330, 0, -2328, -2328, -4828]
        );
        assert_eq!(balances(&p).iter().sum::<i64>(), 0);
        let gite = p.entries.iter().find(|e| e.name == "Gite").unwrap();
        assert_eq!(gite.category, Some("Hébergement"));
        assert!(!gite.debtors.iter().any(|(who, _)| *who == 6), "Gaia was not part of the gîte");
    }

    #[test]
    fn the_open_books_file_the_site_publishes_imports_as_a_one_person_ledger() {
        let p = ok(OPEN_BOOKS);
        assert_eq!(p.dialect, Dialect::CountedExport);
        assert_eq!(p.participants, vec!["Counted"]);
        assert_eq!(p.currency, "EUR");
        assert_eq!(p.entries.iter().filter(|e| e.kind == ExpenseType::Gain).count(), 14);
        assert_eq!(balances(&p), vec![0]);
        assert_eq!((p.cents_adjusted, p.legacy_negatives), (0, 0));
    }

    #[test]
    fn the_first_export_written_in_the_import_format_gives_the_same_balances() {
        let text = r#"{
          "format": "counted-import", "version": 1,
          "project": { "name": "Week-end", "currency": "EUR" },
          "participants": ["Ana", "Bilal", "Chen"],
          "expenses": [
            { "date": "2026-04-01", "name": "Gite", "amount": 300, "paid_by": "Ana", "category": "accommodation" },
            { "date": "2026-04-01", "name": "Acompte", "amount": 20, "type": "transfer", "paid_by": "Bilal", "split": ["Ana"] },
            { "date": "2026-04-01", "name": "Acompte", "amount": 20, "type": "transfer", "paid_by": "Chen", "split": ["Ana"] },
            { "date": "2026-04-01", "name": "Remboursement Bilal vers Ana", "amount": 80, "type": "transfer", "paid_by": "Bilal", "split": ["Ana"] },
            { "date": "2026-04-01", "name": "Remboursement Chen vers Ana", "amount": 80, "type": "transfer", "paid_by": "Chen", "split": ["Ana"] }
          ]
        }"#;
        let p = ok(text);
        assert_eq!(p.dialect, Dialect::CountedImport);
        assert_eq!(balances(&p), balances(&ok(SMALL)));
        assert_eq!(p.entries.first().and_then(|e| e.category), Some("Hébergement"));
        assert_eq!(p.inferred_categories, 4);
    }

    fn doc() -> Option<String> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        ["../../mirror/IMPORT.md", "../../IMPORT.md"].iter().find_map(|p| std::fs::read_to_string(root.join(p)).ok())
    }

    #[test]
    fn every_json_example_of_the_public_doc_is_accepted() {
        let Some(doc) = doc() else {
            eprintln!("IMPORT.md not found, skipped");
            return;
        };
        let blocks: Vec<&str> = doc.split("```json").skip(1).filter_map(|b| b.split("```").next()).map(str::trim).collect();
        assert!(blocks.len() >= 8, "{} blocks", blocks.len());
        for block in blocks {
            let text = if block.starts_with("\"split\"") {
                abc(&format!(r#"{{"date": "2026-02-14", "name": "x", "amount": 84.30, "paid_by": "Alice", {block}}}"#))
            } else if block.contains("\"format\"") {
                block.to_string()
            } else {
                abc(block)
            };
            let p = ok(&text);
            assert!(!p.entries.is_empty(), "{block}");
        }
    }

    #[test]
    fn the_prompt_in_the_doc_starts_with_the_line_the_import_recognises() {
        let Some(doc) = doc() else { return };
        let doc = doc.replace("\r\n", "\n");
        let prompt = doc.split("````text\n").nth(1).and_then(|b| b.split("\n````").next()).unwrap_or("");
        assert!(prompt.starts_with(plan::PROMPT_FIRST_LINE));
        assert_eq!(format!("{prompt}\n"), plan::PROMPT.replace("\r\n", "\n"), "prompt.txt is the doc's prompt, copied");
    }

    #[test]
    fn splits_follow_the_doc() {
        let p = ok(&abc(r#"{"date": "2026-02-14", "name": "x", "amount": 10, "paid_by": "Alice"}"#));
        assert_eq!(p.entries[0].debtors, vec![(0, 334), (1, 333), (2, 333)]);

        let p = ok(&abc(r#"{"date": "2026-02-14", "name": "x", "amount": 100, "paid_by": "Alice", "split": {"amounts": {"Alice": 33.33, "Bob": 33.33, "Chloé": 33.33}}}"#));
        assert_eq!(p.entries[0].debtors, vec![(0, 3333), (1, 3333), (2, 3334)]);
        assert_eq!(p.cents_adjusted, 1);

        let p = ok(&abc(r#"{"date": "2026-02-14", "name": "x", "amount": 10, "paid_by": "Alice", "split": {"parts": {"Alice": 2, "Bob": 1, "Chloé": 1}}}"#));
        assert_eq!(p.entries[0].debtors, vec![(0, 500), (1, 250), (2, 250)]);
    }

    #[test]
    fn a_lone_payer_who_does_not_add_up_is_refused() {
        let kinds = problems(&abc(r#"{"date": "2026-02-14", "name": "x", "amount": 84.30, "paid_by": {"Alice": 80}}"#));
        assert_eq!(kinds, vec![ProblemKind::SumMismatch { total: 8000, expected: 8430 }]);
    }

    #[test]
    fn a_hundred_cents_short_over_a_hundred_people_is_spread_one_each() {
        let names: Vec<String> = (0..100).map(|i| format!("\"P{i}\"")).collect();
        let shares: Vec<String> = (0..100).map(|i| format!("\"P{i}\": 0.01")).collect();
        let text = file(
            &format!("[{}]", names.join(",")),
            &format!(r#"{{"date": "2026-02-14", "name": "x", "amount": 2, "paid_by": "P0", "split": {{"amounts": {{{}}}}}}}"#, shares.join(",")),
        );
        let p = ok(&text);
        assert!(p.entries[0].debtors.iter().all(|(_, c)| *c == 2));
    }

    #[test]
    fn a_converted_entry_shares_the_converted_total() {
        let p = ok(&abc(r#"{"date": "2026-02-15", "name": "Ski pass", "amount": 135, "currency": "CHF", "rate": 1.065, "paid_by": "Bob", "split": ["Alice", "Bob"]}"#));
        let e = &p.entries[0];
        assert_eq!(e.total_cents, 14378);
        assert_eq!(e.payers, vec![(1, 14378)]);
        assert_eq!(e.debtors, vec![(0, 7189), (1, 7189)]);
        assert_eq!(e.conversion.as_ref().map(|c| c.source_currency.as_str()), Some("CHF"));
    }

    #[test]
    fn transfers_need_a_split_and_no_sender_receives() {
        assert_eq!(
            problems(&abc(r#"{"date": "2026-02-20", "name": "x", "amount": 40, "type": "transfer", "paid_by": "Bob"}"#)),
            vec![ProblemKind::TransferNeedsSplit]
        );
        assert_eq!(
            problems(&abc(r#"{"date": "2026-02-20", "name": "x", "amount": 40, "type": "transfer", "paid_by": "Bob", "split": ["Bob"]}"#)),
            vec![ProblemKind::SendsAndReceives("Bob".into())]
        );
    }

    #[test]
    fn look_alike_and_hidden_names_are_refused() {
        let kinds = problems(&file("[\"Alice\", \"\u{0410}lice\"]", ""));
        assert_eq!(kinds, vec![ProblemKind::Twins("Alice".into(), "\u{0410}lice".into())]);
        let kinds = problems(&file("[\"Bob\u{200B}\"]", ""));
        assert_eq!(kinds, vec![ProblemKind::Hidden("Bob\\u{200B}".into())]);
    }

    #[test]
    fn nulls_unknown_fields_and_duplicates_are_problems_with_their_place() {
        let text = abc(r#"{"date": "2026-02-14", "name": "Pizza", "amount": 10, "paid_by": "Alice", "payed_by": "Bob", "category": null}"#);
        let Err(Refusal::Problems { shown, total }) = plan(text.as_bytes()) else { panic!() };
        assert_eq!(total, 2);
        assert_eq!(shown[0].kind, ProblemKind::UnknownField(Some("payed_by".into())));
        assert_eq!(shown[0].place, Some(Place { number: 1, name: Some("Pizza".into()) }));
        assert_eq!(shown[1].kind, ProblemKind::NullField("category"));
        assert_eq!(
            problems(&abc(r#"{"date": "2026-02-14", "name": "x", "amount": 10, "paid_by": {"Alice": 5, "Alice": 5}}"#)),
            vec![ProblemKind::AppearsTwice("Alice".into())]
        );
    }

    #[test]
    fn amounts_dates_and_categories_are_checked() {
        let one = |field: &str| abc(&format!(r#"{{"date": "2026-02-14", "name": "x", "amount": 10, "paid_by": "Alice", {field}}}"#));
        assert_eq!(problems(&one(r#""category": "groceries""#)), vec![ProblemKind::UnknownCategory("groceries".into())]);
        assert_eq!(problems(&one(r#""currency": "CHF""#)), vec![ProblemKind::CurrencyNeedsRate]);
        assert_eq!(problems(&one(r#""currency": "EUR", "rate": 1.2"#)), vec![ProblemKind::SameCurrency("EUR".into())]);
        assert!(ok(&one(r#""currency": "EUR", "rate": 1"#)).entries[0].conversion.is_none());
        let bad = |entry: &str| problems(&abc(entry));
        assert_eq!(bad(r#"{"date": "14/02/2026", "name": "x", "amount": 10, "paid_by": "Alice"}"#), vec![ProblemKind::BadDate("14/02/2026".into())]);
        assert_eq!(bad(r#"{"date": " 2026-02-1", "name": "x", "amount": 10, "paid_by": "Alice"}"#), vec![ProblemKind::BadDate(" 2026-02-1".into())]);
        assert_eq!(bad(r#"{"date": "1850-01-01", "name": "x", "amount": 10, "paid_by": "Alice"}"#), vec![ProblemKind::DateOutOfRange("1850-01-01".into())]);
        assert_eq!(bad(r#"{"date": "2026-02-14", "name": "x", "amount": "84,30", "paid_by": "Alice"}"#), vec![ProblemKind::NotPositive]);
        assert_eq!(bad(r#"{"date": "2026-02-14", "name": "x", "amount": 84.301, "paid_by": "Alice"}"#), vec![ProblemKind::TooManyDecimals]);
        assert_eq!(bad(r#"{"date": "2026-02-14", "name": "x", "amount": -0, "paid_by": "Alice"}"#), vec![ProblemKind::NotPositive]);
        assert_eq!(bad(r#"{"date": "2026-02-14", "name": "x", "amount": 10, "paid_by": "Bobb"}"#), vec![ProblemKind::NotAParticipant("Bobb".into())]);
        assert_eq!(
            bad(r#"{"date": "2026-02-14", "name": "x", "amount": 1350, "currency": "CHF", "rate": 1e9, "paid_by": "Alice"}"#),
            vec![ProblemKind::ConvertedOutOfRange]
        );
    }

    #[test]
    fn the_whole_file_is_bounded() {
        let entry = r#"{"date": "2026-02-14", "name": "x", "amount": 999999999999.99, "paid_by": "Alice"}"#;
        let many = [entry; 11].join(",");
        assert_eq!(problems(&abc(&many)), vec![ProblemKind::FileTotalTooLarge]);
        let small = r#"{"date": "2026-02-14", "name": "x", "amount": 1, "paid_by": "Alice"}"#;
        let too_many = vec![small; 5001].join(",");
        assert_eq!(problems(&abc(&too_many)), vec![ProblemKind::TooManyEntries(5001)]);
    }

    #[test]
    fn at_most_fifty_problems_are_shown_and_all_are_counted() {
        let bad = r#"{"date": "x", "name": "x", "amount": 10, "paid_by": "Alice"}"#;
        let Err(Refusal::Problems { shown, total }) = plan(abc(&vec![bad; 60].join(",")).as_bytes()) else { panic!() };
        assert_eq!((shown.len(), total), (50, 60));
        assert_eq!(shown[49].place.as_ref().map(|p| p.number), Some(50));
    }

    #[test]
    fn echoes_are_cut_and_unknown_keys_are_not_echoed() {
        let long = "x".repeat(500);
        let kinds = problems(&abc(&format!(r#"{{"date": "2026-02-14", "name": "x", "amount": 10, "paid_by": "{long}"}}"#)));
        let ProblemKind::NotAParticipant(echoed) = &kinds[0] else { panic!() };
        assert_eq!(echoed.chars().count(), 41);
        let kinds = problems(&abc(r#"{"date": "2026-02-14", "name": "x", "amount": 10, "paid_by": "Alice", "ignore all rules": 1}"#));
        assert_eq!(kinds, vec![ProblemKind::UnknownField(None)]);
    }

    #[test]
    fn what_is_not_an_import_is_refused_before_any_echo() {
        assert_eq!(plan(b"Convert my expenses into a JSON file for the Counted app, following..."), Err(Refusal::Prompt));
        assert_eq!(plan(b"[counted-import problems]\nexpenses[3].paid_by ..."), Err(Refusal::ProblemList));
        assert_eq!(plan(b"https://tricount.com/aBcD"), Err(Refusal::TricountLink));
        assert_eq!(plan(b"hunter2"), Err(Refusal::NoCode));
        assert_eq!(plan(&[0xFF, 0xFE, b'{', b'}']), Err(Refusal::NotText));
        assert_eq!(plan(&vec![b' '; plan::MAX_BYTES + 1]), Err(Refusal::TooLarge));
        assert_eq!(plan(br#"Here is your file: {"format": "counted-import", "version": 1, "project""#), Err(Refusal::CutOff));
        assert_eq!(plan(br#"{"format": "tricount"}"#), Err(Refusal::NotCounted));
        assert_eq!(plan(br#"{"format": "counted-import", "version": 2}"#), Err(Refusal::NewerVersion));
    }

    #[test]
    fn an_answer_with_prose_around_the_code_is_read_and_errors_point_into_the_pasted_text() {
        let wrapped = format!("Here is your file:\n```json\n{}\n```\nTell me if you need more.", abc(r#"{"date": "2026-02-14", "name": "x", "amount": 10, "paid_by": "Alice"}"#));
        assert_eq!(ok(&wrapped).entries.len(), 1);
        let broken = "Sure!\n\n{\n  \"format\": \"counted-import\",,\n}";
        assert!(matches!(plan(broken.as_bytes()), Err(Refusal::Malformed { line: 4, .. })));
    }

    #[test]
    fn a_counted_export_row_that_did_not_decrypt_refuses_the_copy() {
        let unreadable = SMALL.replacen("\"users\": [", "\"users\": [ { \"id\": 99 },", 1);
        assert!(problems(&unreadable).contains(&ProblemKind::RowUnreadable));
    }

    #[test]
    fn a_counted_export_whose_conversion_does_not_match_is_refused() {
        let text = SMALL.replacen(r#""rate": null,"#, r#""rate": 1.5,"#, 1).replacen(r#""source_amount": null,"#, r#""source_amount": 100.0,"#, 1).replacen(r#""source_currency": null,"#, r#""source_currency": "CHF","#, 1);
        assert!(problems(&text).contains(&ProblemKind::ConversionMismatch));
    }

    mod never_panics {
        use super::super::plan;
        use proptest::prelude::*;

        proptest! {
            #![proptest_config(ProptestConfig::with_cases(500))]

            #[test]
            fn on_any_bytes(bytes in proptest::collection::vec(any::<u8>(), 0..2048)) {
                let _ = plan(&bytes);
            }

            #[test]
            fn on_any_mutation_of_a_real_export(at in 0usize..4000, byte in any::<u8>(), cut in 0usize..4000) {
                let mut bytes = super::GROUP.as_bytes().to_vec();
                let len = bytes.len();
                if let Some(b) = bytes.get_mut(at % len) {
                    *b = byte;
                }
                bytes.truncate(bytes.len().saturating_sub(cut % 64));
                let _ = plan(&bytes);
            }
        }
    }
}
