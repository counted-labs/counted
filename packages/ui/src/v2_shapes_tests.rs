use super::*;
use crate::v2_json::{MAX_AMOUNT_CENTS, MAX_JSON_INT};
use crate::v2_pair::{open_slot, seal_slot, Field, Keys, Opened, Pick, Slot, Under};
use proptest::prelude::*;
use shared::composite_sig::SigningKey;

const PROJECT_ID: Uuid = Uuid::from_u128(1);
const EXPENSE_ID: Uuid = Uuid::from_u128(0xa);
const ALICE: Uuid = Uuid::from_u128(0xb);
const BOB: Uuid = Uuid::from_u128(0xd);
const ACCOUNT_C: Uuid = Uuid::from_u128(0xc);
const INSTALL: Uuid = Uuid::from_u128(0xf);
const RULE_SEED: Uuid = Uuid::from_u128(0x10);
const RULE_ID: Uuid = Uuid::from_u128(0x11);
const EPOCH_1_KEY: [u8; 32] = [0x08; 32];
const MASTER_KEY: [u8; 32] = [0x07; 32];
const RECOVERY_KEY: [u8; 32] = [0x1a; 32];
const RND: [u8; 32] = [0x13; 32];
const AT: u64 = 1_796_688_000;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn day(text: &str) -> Date {
    Date::parse_ymd(text).unwrap()
}

fn padded(json: &str) -> Vec<u8> {
    shared::pad_json(json.to_string()).into_bytes()
}

fn none(_: u16) -> bool {
    false
}

fn trip() -> Project {
    Project {
        name: "Trip".into(),
        description: None,
        name_ext: vec![],
        currency: "EUR".into(),
        status: Status::Ongoing,
        emoji: None,
        personal: false,
        budgets: None,
        budgets_custom: vec![],
        categories: vec![],
        gains_debit_receiver: None,
        default_shares: vec![(ALICE, 2)],
        removed: vec![],
        importing: false,
        rotated_from: vec![],
        claim_tag_secret: Some([0x1c; 32]),
        ext: vec![],
    }
}

fn share(pid: Uuid, amount: i64) -> Share {
    Share { pid, amount, ext: vec![] }
}

fn dinner() -> Expense {
    Expense {
        money: Money {
            amount: 1250,
            expense_type: ExpenseType::Expense,
            payers: vec![share(ALICE, 1250)],
            debtors: vec![share(ALICE, 1250)],
            source_currency: None,
            source_amount: None,
            rate: None,
            estimate: false,
            ext: vec![],
        },
        name: "Dinner".into(),
        date: day("2026-12-08"),
        description: None,
        category: None,
        author: Some(ALICE),
        recurring: None,
        at: AT,
        ext: vec![],
    }
}

fn rent() -> Rule {
    Rule {
        template: Template {
            name: "Rent".into(),
            expense_type: ExpenseType::Expense,
            category: None,
            amount: 1600,
            payers: Side { exact: true, entries: vec![share(ALICE, 1600)], ext: vec![] },
            debtors: Side { exact: false, entries: vec![share(ALICE, 0), share(BOB, 0)], ext: vec![] },
            source_currency: Some("USD".into()),
            source_amount: Some(1479),
            rate: Some(1.0815),
            rate_ack: None,
            variable: false,
            ext: vec![],
        },
        schedule: Schedule {
            freq: Freq::Monthly,
            interval: 1,
            anchor: day("2026-12-08"),
            ends: Ends::Never,
            next: 0,
            ext: vec![],
            rule_ext: vec![],
            ends_ext: vec![],
        },
        paused: false,
        seed: RULE_SEED,
        author: Some(ALICE),
        ext: vec![],
    }
}

fn renamed() -> History {
    History {
        summary: "Dinner".into(),
        actor: Some(ALICE),
        action: Some((Action::Updated(vec!["name".into()]), Target { row: Described::Expense(EXPENSE_ID), rev: Some(2), ext: vec![] })),
        at: AT,
        ext: vec![],
    }
}

fn identity_key() -> SigningKey {
    SigningKey::from_seed(&[0x12; 32])
}

fn rpk_0() -> Vec<u8> {
    shared::recovery_sign::rpk(&RECOVERY_KEY, ACCOUNT_C, 0)
}

fn c_p() -> [u8; 32] {
    shared::recovery_sign::commitment(PROJECT_ID, &rpk_0())
}

fn carol_pcert() -> Vec<u8> {
    let project_identity = SigningKey::from_seed(&project_identity_seed(&MASTER_KEY, PROJECT_ID)).verifying_key().to_bytes();
    pcert(PROJECT_ID, ACCOUNT_C, &project_identity, &identity_key().verifying_key().to_bytes(), &[]).unwrap()
}

fn carol_sealed() -> RosterSealed {
    let pcert = carol_pcert();
    let pcert_sig = identity_key().sign_for_vectors(b"project-identity", &pcert, RND).unwrap().to_bytes();
    RosterSealed { salt: [0x1d; 32], name: "Carol".into(), pcert: Some((pcert, pcert_sig)), rpk: Some((rpk_0(), 0)), ext: vec![] }
}

fn carol_entry(c_p: &[u8; 32]) -> Entry<'_> {
    Entry { project: PROJECT_ID, account_member: true, c_p: Some(c_p) }
}

fn carol_verifier_hash() -> [u8; 32] {
    let derived = crate::auth::recovery_key::derive(&RECOVERY_KEY, ACCOUNT_C);
    verifier_hash(&crate::auth::recovery_key::verifier(&derived.auth))
}

fn carol_record() -> RecoveryRecord {
    let mut record = RecoveryRecord {
        current: Some(Current { generation: 0, rpk: rpk_0(), verifier_hash: carol_verifier_hash() }),
        pending: None,
        replaced_identity_keys: vec![],
        replaced_rpks: vec![],
        signature: vec![],
        ext: vec![],
    };
    record.signature = identity_key().sign_for_vectors(RECOVERY_STATE_CONTEXT, &recovery_state(ACCOUNT_C, &record).unwrap(), RND).unwrap().to_bytes();
    record
}

fn list_key() -> SigningKey {
    SigningKey::from_seed(&[0x1e; 32])
}

fn install_entry() -> DeviceEntry {
    let mut entry = DeviceEntry {
        id: INSTALL,
        key: list_key().verifying_key().to_bytes(),
        label: "Test".into(),
        added: day("2026-12-08"),
        certs: vec![[0x1f; 32]],
        signature: vec![],
        ext: vec![],
    };
    entry.signature = list_key().sign_for_vectors(DEVICE_LIST_CONTEXT, &device_entry_message(ACCOUNT_C, &entry).unwrap(), RND).unwrap().to_bytes();
    entry
}

fn unpadded(written: &str) -> &str {
    written.trim_end_matches(' ')
}

const PROJECT_JSON: &str = r#"{"name":{"name":"Trip"},"currency":"EUR","status":"ongoing","defaultShares":{"00000000-0000-0000-0000-00000000000b":2},"claimTagSecret":"HBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBw"}"#;
const EXPENSE_JSON: &str = r#"{"money":{"amount":1250,"expenseType":"expense","payers":[{"pid":"00000000-0000-0000-0000-00000000000b","amount":1250}],"debtors":[{"pid":"00000000-0000-0000-0000-00000000000b","amount":1250}]},"name":"Dinner","date":"2026-12-08","author":"00000000-0000-0000-0000-00000000000b","at":1796688000}"#;
const RULE_JSON: &str = r#"{"template":{"name":"Rent","expenseType":"expense","amount":1600,"payers":{"exact":true,"entries":[{"pid":"00000000-0000-0000-0000-00000000000b","amount":1600}]},"debtors":{"exact":false,"entries":[{"pid":"00000000-0000-0000-0000-00000000000b","amount":0},{"pid":"00000000-0000-0000-0000-00000000000d","amount":0}]},"sourceCurrency":"USD","sourceAmount":1479,"rate":"1.0815","variable":false},"schedule":{"rule":{"freq":"monthly","interval":1,"anchor":"2026-12-08","ends":{"kind":"never"}},"next":0},"paused":false,"seed":"00000000-0000-0000-0000-000000000010","author":"00000000-0000-0000-0000-00000000000b"}"#;
const HISTORY_JSON: &str = r#"{"summary":"Dinner","actor":"00000000-0000-0000-0000-00000000000b","action":"updated","target":{"slot":"expense","eid":"00000000-0000-0000-0000-00000000000a","rev":2},"changed":["name"],"at":1796688000}"#;

#[test]
fn the_row_payloads_match_their_known_answers() {
    let written = write_project(&trip()).unwrap();
    assert_eq!((unpadded(&written), written.len()), (PROJECT_JSON, 256));
    assert_eq!(read_project(written.as_bytes()), Ok(trip()));

    let written = write_expense(&Row::Live(dinner())).unwrap();
    assert_eq!((unpadded(&written), written.len()), (EXPENSE_JSON, 512));
    assert_eq!(read_expense(written.as_bytes()), Ok(Row::Live(dinner())));

    let written = write_rule(&Row::Live(rent())).unwrap();
    assert_eq!((unpadded(&written), written.len()), (RULE_JSON, 1024));
    assert_eq!(read_rule(written.as_bytes()), Ok(Row::Live(rent())));

    let written = write_history(&renamed()).unwrap();
    assert_eq!((unpadded(&written), written.len()), (HISTORY_JSON, 256));
    assert_eq!(read_history(written.as_bytes()), Ok(renamed()));

    for written in [write_expense(&Row::Deleted(vec![])).unwrap(), write_rule(&Row::Deleted(vec![])).unwrap()] {
        assert_eq!(written.as_bytes(), padded(TOMBSTONE_JSON));
    }
    assert_eq!(read_expense(&padded(TOMBSTONE_JSON)), Ok(Row::Deleted(vec![])));
    assert_eq!(read_rule(&padded(TOMBSTONE_JSON)), Ok(Row::Deleted(vec![])));
    let alice = Participant { name: "Alice".into(), ext: vec![] };
    assert_eq!(write_participant(&alice).unwrap().as_bytes(), padded(r#"{"name":"Alice"}"#));
}

#[test]
fn the_account_payloads_match_their_known_answers() {
    let c_p = c_p();
    let pcert = carol_pcert();
    assert_eq!((pcert.len(), sha256(&pcert).as_str()), (4056, "b029988cdf772f585e5c2a9d634a6e10e638a3dc0b4ec32d21048aefd943235e"));
    assert_eq!(hex(&c_p), "400d42b097ac029d9baae356cb3d65b3b245f5b7316e740a067816808a898a2a");
    let sealed = carol_sealed();
    assert_eq!(sha256(&sealed.pcert.as_ref().unwrap().1), "5ea89a24f64be76309aa01535784d5e7ae4f53d1a21f9c498465504638f53d88");
    let written = write_roster_sealed(&sealed, carol_entry(&c_p)).unwrap();
    assert_eq!(
        (unpadded(&written).len(), written.len(), hex(&sealed_hash(written.as_bytes())).as_str()),
        (12670, 16384, "1904c0f4402f266c9fc014daf49a8de89e87f7b27499b51e1c75a414941ebf3d")
    );
    assert_eq!(read_roster_sealed(written.as_bytes(), carol_entry(&c_p)), Ok(sealed));

    let identity = identity_key().verifying_key();
    let record = carol_record();
    assert_eq!(hex(&carol_verifier_hash()), "139e51b81797b13fc0e8bac45a6c46bb9d76697951de0095a6ea6fa8dec645ef");
    let state = recovery_state(ACCOUNT_C, &record).unwrap();
    assert_eq!(hex(&state[..57]), "00000019636f756e7465642f76322f7265636f766572792d7374617465000000100000000000000000000000000000000c000007e400000000");
    assert_eq!((state.len(), sha256(&state).as_str()), (2089, "adf371a00618f6789743944da7d5ff8332acf5942036d71447c9993bc82dc946"));
    assert_eq!(sha256(&record.signature), "5af84baf596f50e438947936377751859eddafd76e4b443d045e8c4e4c67e10e");
    let written = write_recovery_record(&record, ACCOUNT_C, &identity).unwrap();
    assert_eq!(
        (unpadded(&written).len(), written.len(), sha256(written.as_bytes()).as_str()),
        (7301, 8192, "e39ded059e0f6dc8e381976b2cf2db283fa0350dd25750d53e11c3cb3be25a1f")
    );
    assert_eq!(read_recovery_record(written.as_bytes(), ACCOUNT_C, &identity), Ok(record));

    let entry = install_entry();
    let message = device_entry_message(ACCOUNT_C, &entry).unwrap();
    assert_eq!((message.len(), sha256(&message).as_str()), (2122, "119088425c4fbd44eda3e6cb9a2508e72cd3e62e4cfcfb275d4d87e82809129e"));
    assert_eq!(sha256(&entry.signature), "348d3de2e44de7b43b46a99df7952d40eca9bce3b32fc645e191a0eadd1a5992");
    let list = DeviceList { devices: vec![entry.clone()], ext: vec![] };
    let written = write_device_list(&list).unwrap();
    assert_eq!(
        (unpadded(&written).len(), written.len(), sha256(written.as_bytes()).as_str()),
        (7319, 8192, "279ae84e468c8f620188c183dc5f42288c0e734ec28ac4118a291dce503de3ac")
    );
    assert_eq!(read_device_list(written.as_bytes()), Ok(list));
    assert!(device_entry_counts(ACCOUNT_C, &entry));
}

fn epoch_1(epoch: u32) -> Pick {
    if epoch == 1 {
        Pick::Key(EPOCH_1_KEY)
    } else {
        Pick::Unreadable
    }
}

/// Seals `plaintext` as a v2 pair in `slot` and opens it again: what the slot's reader gets.
fn sealed_and_opened(slot: &Slot, under_project_key: bool, plaintext: &[u8]) -> Vec<u8> {
    let (under, keys) = match under_project_key {
        true => (Under::Project { project: PROJECT_ID, epoch: 1, key: &EPOCH_1_KEY }, Keys::Project { project: PROJECT_ID, pick: &epoch_1 }),
        false => (Under::Other(&MASTER_KEY), Keys::Other(&MASTER_KEY)),
    };
    match open_slot(slot, &keys, true, &seal_slot(slot, under, plaintext).unwrap()) {
        Ok(Opened::V2(plaintext)) => plaintext,
        other => panic!("{other:?}"),
    }
}

fn through_a_pair(slot: &str, json: &str) -> Vec<u8> {
    let ids = [Field::Id(EXPENSE_ID)];
    let copy_ids = [Field::Id(ALICE), Field::Id(ACCOUNT_C)];
    let (ids, rev): (&[Field], Option<u64>) = match slot {
        "project" => (&[], Some(1)),
        "history" => (&ids, None),
        "payment-copy" => (&copy_ids, Some(1)),
        _ => (&ids, Some(1)),
    };
    sealed_and_opened(&Slot { name: slot, ids, rev }, true, &padded(json))
}

fn malformed(kind: Malformed) -> Refused {
    Refused::Malformed(kind)
}

#[test]
fn payloads_refused_each_by_the_reader() {
    let expense_with = |from: &str, to: &str| EXPENSE_JSON.replacen(from, to, 1);
    let at = r#""at":1796688000"#;
    let refused_expenses = [
        (expense_with(at, &format!(r#"{at},"eid":"00000000-0000-0000-0000-00000000000a""#)), Malformed::UnknownKey),
        (expense_with(at, &format!(r#"{at},"slot":"expense""#)), Malformed::UnknownKey),
        (expense_with(at, &format!(r#"{at},"kep":1"#)), Malformed::UnknownKey),
        (
            expense_with(
                r#""payers":[{"pid":"00000000-0000-0000-0000-00000000000b","amount":1250}]"#,
                r#""payers":[{"pid":"00000000-0000-0000-0000-00000000000b","amount":625},{"pid":"00000000-0000-0000-0000-00000000000b","amount":625}]"#,
            ),
            Malformed::Order,
        ),
        (
            expense_with(
                r#""debtors":[{"pid":"00000000-0000-0000-0000-00000000000b","amount":1250}]"#,
                r#""debtors":[{"pid":"00000000-0000-0000-0000-00000000000d","amount":625},{"pid":"00000000-0000-0000-0000-00000000000b","amount":625}]"#,
            ),
            Malformed::Order,
        ),
        (expense_with(r#""author":"00000000-0000-0000-0000-00000000000b""#, r#""author":null"#), Malformed::Type),
        (expense_with(r#""name":"Dinner","date":"2026-12-08""#, r#""date":"2026-12-08","name":"Dinner""#), Malformed::KeyOrder),
        (expense_with(r#""amount":1250,"expenseType""#, r#""amount":12.5,"expenseType""#), Malformed::Number),
        (expense_with("]},", r#"],"rate":"1.08150"},"#), Malformed::Form),
        (expense_with("]},", r#"],"rate":1.0815},"#), Malformed::Number),
        (expense_with(at, r#""at":-1"#), Malformed::Range),
    ];
    for (json, expected) in &refused_expenses {
        assert_eq!(read_expense(&through_a_pair("expense", json)), Err(malformed(*expected)), "{json}");
    }

    for key in [r#""eid":"00000000-0000-0000-0000-00000000000a""#, r#""slot":"participant""#, r#""kep":1"#] {
        let json = format!(r#"{{"name":"Alice",{key}}}"#);
        assert_eq!(read_participant(&through_a_pair("participant", &json)), Err(malformed(Malformed::UnknownKey)), "{json}");
        let json = PROJECT_JSON.replacen(r#""currency""#, &format!(r#"{key},"currency""#), 1);
        assert_eq!(read_project(&through_a_pair("project", &json)), Err(malformed(Malformed::UnknownKey)), "{json}");
        let json = HISTORY_JSON.replacen(r#""at""#, &format!(r#"{key},"at""#), 1);
        assert_eq!(read_history(&through_a_pair("history", &json)), Err(malformed(Malformed::UnknownKey)), "{json}");
        let json = RULE_JSON.replacen(r#""paused""#, &format!(r#"{key},"paused""#), 1);
        assert_eq!(read_rule(&through_a_pair("rule", &json)), Err(malformed(Malformed::UnknownKey)), "{json}");
    }
    let rule_with = |from: &str, to: &str| RULE_JSON.replacen(from, to, 1);
    for (json, expected) in [
        (rule_with(r#""rate":"1.0815""#, r#""rate":"1.08150""#), Malformed::Form),
        (rule_with(r#""rate":"1.0815""#, r#""rate":1.0815"#), Malformed::Number),
        (rule_with(r#""sourceAmount":1479"#, r#""sourceAmount":null"#), Malformed::Type),
        (rule_with(r#""amount":0},{"pid":"00000000-0000-0000-0000-00000000000d""#, r#""amount":0},{"pid":"00000000-0000-0000-0000-00000000000b""#), Malformed::Order),
    ] {
        assert_eq!(read_rule(&through_a_pair("rule", &json)), Err(malformed(expected)), "{json}");
    }
}

#[test]
fn an_expense_type_is_one_of_three_values_and_a_new_kind_rides_on_a_flags_2_entry() {
    for kind in ["expense", "transfer", "gain"] {
        let expense = EXPENSE_JSON.replacen(r#""expenseType":"expense""#, &format!(r#""expenseType":"{kind}""#), 1);
        assert!(read_expense(&through_a_pair("expense", &expense)).is_ok(), "{expense}");
        let rule = RULE_JSON.replacen(r#""expenseType":"expense""#, &format!(r#""expenseType":"{kind}""#), 1);
        assert!(read_rule(&through_a_pair("rule", &rule)).is_ok(), "{rule}");
    }
    for kind in ["Expense", "EXPENSE", "refund", ""] {
        let expense = EXPENSE_JSON.replacen(r#""expenseType":"expense""#, &format!(r#""expenseType":"{kind}""#), 1);
        assert_eq!(read_expense(&through_a_pair("expense", &expense)), Err(malformed(Malformed::Form)), "{expense}");
        let rule = RULE_JSON.replacen(r#""expenseType":"expense""#, &format!(r#""expenseType":"{kind}""#), 1);
        assert_eq!(read_rule(&through_a_pair("rule", &rule)), Err(malformed(Malformed::Form)), "{rule}");
    }
    let newer_kind = EXPENSE_JSON.replacen("]},", r#"],"ext":[{"type":7,"flags":2,"value":"AQ"}]},"#, 1);
    let Ok(Row::Live(expense)) = read_expense(&through_a_pair("expense", &newer_kind)) else { panic!("{newer_kind}") };
    assert!(!expense.counts_in_balances(none));
    assert!(expense.counts_in_balances(|ty| ty == 7));
    let refund = newer_kind.replacen(r#""expenseType":"expense""#, r#""expenseType":"refund""#, 1);
    assert_eq!(read_expense(&through_a_pair("expense", &refund)), Err(malformed(Malformed::Form)), "{refund}");
}

#[test]
fn an_extension_inside_money_with_flags_2_hides_the_group_from_balances() {
    let json = EXPENSE_JSON.replacen("]},", r#"],"ext":[{"type":1,"flags":2,"value":""}]},"#, 1);
    let Ok(Row::Live(expense)) = read_expense(&through_a_pair("expense", &json)) else { panic!() };
    assert_eq!(expense.money_effect(none), Effect { read_only: false, hidden: true });
    assert!(!expense.counts_in_balances(none));
    assert!(expense.counts_in_balances(|ty| ty == 1));
    assert_eq!(write_expense(&Row::Live(expense)).unwrap().as_bytes(), padded(&json));

    let mut in_a_share = dinner();
    in_a_share.money.debtors[0].ext = vec![ExtEntry { ty: 1, flags: 2, value: vec![] }];
    assert!(!in_a_share.counts_in_balances(none));
    let mut read_only = dinner();
    read_only.money.ext = vec![ExtEntry { ty: 1, flags: 1, value: vec![] }];
    assert_eq!(read_only.money_effect(none), Effect { read_only: true, hidden: false });
    assert!(read_only.counts_in_balances(none));
    let mut whole_row = dinner();
    whole_row.ext = vec![ExtEntry { ty: 1, flags: 2, value: vec![] }];
    assert!(!whole_row.counts_in_balances(none));
    let mut skipped = dinner();
    skipped.money.ext = vec![ExtEntry { ty: 1, flags: 0, value: vec![0xff] }];
    assert_eq!(skipped.money_effect(none), Effect::default());

    let mut template = rent();
    template.template.ext = vec![ExtEntry { ty: 1, flags: 1, value: vec![] }];
    assert_eq!(template.template_effect(none), Effect { read_only: true, hidden: false });
}

#[test]
fn a_tombstone_is_terminal_and_only_an_expense_or_a_rule_has_one() {
    assert_eq!(after_tombstone("expense", 3, &[0xa3; 32], 3, None), Ok(()));
    assert_eq!(after_tombstone("expense", 3, &[0xa3; 32], 2, Some(&[0xa2; 32])), Ok(()));
    assert_eq!(after_tombstone("expense", 3, &[0xa3; 32], 4, Some(&[0xb3; 32])), Err(Refused::AfterTombstone));
    assert_eq!(after_tombstone("expense", 3, &[0xa3; 32], 3, Some(&[0xa3; 32])), Err(Refused::AfterTombstone));
    assert_eq!(after_tombstone("rule", 3, &[0xa3; 32], 4, Some(&[0xa3; 32])), Err(Refused::AfterTombstone));
    for slot in MEMBERSHIP_SLOTS {
        assert_eq!(after_tombstone(slot, 3, &[0xa3; 32], 4, Some(&[0xa3; 32])), Ok(()), "{slot}");
    }

    let tombstone = through_a_pair("expense", TOMBSTONE_JSON);
    assert_eq!(read_participant(&tombstone), Err(malformed(Malformed::UnknownKey)));
    assert_eq!(read_project(&tombstone), Err(malformed(Malformed::UnknownKey)));
    assert_eq!(read_history(&tombstone), Err(malformed(Malformed::UnknownKey)));
    for (json, expected) in [
        (r#"{"deleted":false}"#, Malformed::Type),
        (r#"{"deleted":true,"at":1}"#, Malformed::UnknownKey),
        (r#"{"ext":[{"type":1,"flags":0,"value":""}],"deleted":true}"#, Malformed::UnknownKey),
    ] {
        assert_eq!(read_expense(&padded(json)), Err(malformed(expected)), "{json}");
        assert_eq!(read_rule(&padded(json)), Err(malformed(expected)), "{json}");
    }
    assert_eq!(read_expense(TOMBSTONE_JSON.as_bytes()), Err(malformed(Malformed::Padding)));
}

#[test]
fn a_tombstone_may_end_with_an_ext_of_flags_0_only() {
    let with_flags = |flags: u8| format!(r#"{{"deleted":true,"ext":[{{"type":7,"flags":{flags},"value":"AQ"}}]}}"#);
    let kept = String::from_utf8(padded(&with_flags(0))).unwrap();
    assert_eq!(read_expense(kept.as_bytes()).and_then(|row| write_expense(&row)), Ok(kept.clone()));
    assert_eq!(read_rule(kept.as_bytes()).and_then(|row| write_rule(&row)), Ok(kept.clone()));
    assert_eq!(read_expense(kept.as_bytes()), Ok(Row::Deleted(vec![ExtEntry { ty: 7, flags: 0, value: vec![1] }])));
    for flags in [1, 2] {
        assert_eq!(write_expense(&Row::Deleted(vec![ExtEntry { ty: 7, flags, value: vec![1] }])), Err(malformed(Malformed::Range)), "flags {flags}");
        assert_eq!(read_expense(&padded(&with_flags(flags))), Err(malformed(Malformed::Range)), "flags {flags}");
        assert_eq!(read_rule(&padded(&with_flags(flags))), Err(malformed(Malformed::Range)), "flags {flags}");
    }
}

#[test]
fn the_tombstone_with_an_ext_matches_its_known_answer() {
    const WITH_EXT: &str = r#"{"deleted":true,"ext":[{"type":1,"flags":0,"value":"AQ"}]}"#;
    let ext = || vec![ExtEntry { ty: 1, flags: 0, value: vec![1] }];
    for written in [write_expense(&Row::Deleted(ext())).unwrap(), write_rule(&Row::Deleted(ext())).unwrap()] {
        assert_eq!((unpadded(&written), written.len(), sha256(written.as_bytes()).as_str()), (WITH_EXT, 256, "af45afebf907970034407fe30e88c5fefaa776acb35abd674657c8004a516a82"));
    }
    let sealed = through_a_pair("expense", WITH_EXT);
    assert_eq!(read_expense(&sealed), Ok(Row::Deleted(ext())));
    assert_eq!(read_rule(&sealed), Ok(Row::Deleted(ext())));
    assert_eq!(read_participant(&sealed), Err(malformed(Malformed::UnknownKey)));
    let first = r#"{"ext":[{"type":1,"flags":0,"value":"AQ"}],"deleted":true}"#;
    assert_eq!(read_expense(&padded(first)), Err(malformed(Malformed::UnknownKey)));
    assert_eq!(read_rule(&padded(first)), Err(malformed(Malformed::UnknownKey)));
    for flags in ["1", "2"] {
        let refused = through_a_pair("expense", &WITH_EXT.replacen(r#""flags":0"#, &format!(r#""flags":{flags}"#), 1));
        assert_eq!(read_expense(&refused), Err(malformed(Malformed::Range)), "flags {flags}");
        assert_eq!(read_rule(&refused), Err(malformed(Malformed::Range)), "flags {flags}");
    }
}

#[test]
fn a_history_entry_names_the_groups_of_its_target_in_layout_order() {
    let with = |from: &str, to: &str| HISTORY_JSON.replacen(from, to, 1);
    let read = |json: &str| read_history(&padded(json));
    for (json, expected) in [
        (with(r#"["name"]"#, r#"["name","money"]"#), Malformed::Order),
        (with(r#"["name"]"#, r#"["name","name"]"#), Malformed::Order),
        (with(r#"["name"]"#, r#"["participant"]"#), Malformed::Form),
        (with(r#"["name"]"#, r#"[]"#), Malformed::Empty),
        (with(r#""updated""#, r#""created""#), Malformed::UnknownKey),
        (with(r#","changed":["name"]"#, ""), Malformed::MissingKey),
        (with(r#""action":"updated","#, ""), Malformed::MissingKey),
        (with(r#""updated""#, r#""renamed""#), Malformed::Form),
        (with(r#""rev":2"#, r#""rev":0"#), Malformed::Range),
        (with(r#""rev":2"#, &format!(r#""rev":{}"#, MAX_JSON_INT + 1)), Malformed::Range),
        (with(r#""slot":"expense""#, r#""slot":"project""#), Malformed::UnknownKey),
        (with(r#","eid":"00000000-0000-0000-0000-00000000000a""#, ""), Malformed::MissingKey),
        (with(r#""slot":"expense""#, r#""slot":"history""#), Malformed::Form),
    ] {
        assert_eq!(read(&json), Err(malformed(expected)), "{json}");
    }
    let accepted = [
        with(r#","rev":2"#, ""),
        with(r#""rev":2"#, &format!(r#""rev":{MAX_JSON_INT}"#)),
        with(r#""slot":"expense","eid":"00000000-0000-0000-0000-00000000000a""#, r#""slot":"project""#).replacen(r#"["name"]"#, r#"["name","currency","claimTagSecret","ext"]"#, 1),
        with(r#""updated""#, r#""deleted""#).replacen(r#","changed":["name"]"#, "", 1),
        r#"{"summary":"","at":0}"#.to_string(),
        with(r#"["name"]"#, r#"["money","at","ext"]"#),
    ];
    for json in accepted {
        let history = read(&json).unwrap_or_else(|e| panic!("{json}: {e:?}"));
        assert_eq!(write_history(&history).unwrap().as_bytes(), padded(&json));
    }
    let rule_groups = with(r#""slot":"expense""#, r#""slot":"rule""#).replacen(r#"["name"]"#, r#"["template","schedule"]"#, 1);
    assert!(read(&rule_groups).is_ok());
    let participant = with(r#""slot":"expense""#, r#""slot":"participant""#).replacen(r#"["name"]"#, r#"["participant"]"#, 1);
    assert!(read(&participant).is_ok());
}

#[test]
fn project_keys_take_their_forms() {
    let with = |from: &str, to: &str| PROJECT_JSON.replacen(from, to, 1);
    let read = |json: &str| read_project(&padded(json));
    let status = r#""status":"ongoing""#;
    let insert = |json: &str| with(status, &format!("{status},{json}"));
    for (json, expected) in [
        (with(r#""ongoing""#, r#""open""#), Malformed::Form),
        (with(&format!("{status},"), ""), Malformed::MissingKey),
        (insert(r#""emoji":"x""#), Malformed::Form),
        (insert(r#""emoji":"""#), Malformed::Empty),
        (insert(r#""kind":"shared""#), Malformed::Form),
        (insert(r#""budgets":{"monthly":{},"alert":true}"#), Malformed::Empty),
        (insert(r#""budgets":{"monthly":{"":1},"alert":true}"#), Malformed::Empty),
        (insert(r#""budgets":{"monthly":{"food":100}}"#), Malformed::MissingKey),
        (insert(r#""budgets":{"monthly":{"rent":1,"food":1},"alert":true}"#), Malformed::Order),
        (insert(r#""budgetsCustom":{"c-0123abcd":0}"#), Malformed::Range),
        (insert(r#""budgetsCustom":{"food":100}"#), Malformed::Form),
        (insert(r#""budgetsCustom":{"c-0123ABCD":100}"#), Malformed::Form),
        (insert(r#""categories":[]"#), Malformed::Empty),
        (insert(&format!(r#""categories":[{}]"#, vec![r#"{"id":"food","hidden":true}"#; 31].join(","))), Malformed::Range),
        (insert(r#""categories":[{"id":"c-0123abcd","name":"Vélo"}]"#), Malformed::MissingKey),
        (insert(r#""categories":[{"id":"c-0123abcd","name":"Vélo","parent":"transport","hidden":true}]"#), Malformed::Form),
        (insert(r#""categories":[{"id":"food","parent":"transport"}]"#), Malformed::Form),
        (insert(r#""categories":[{"id":"food","name":""}]"#), Malformed::Empty),
        (insert(r#""categories":[{"id":"c-0123abcd","name":"Vélo","parent":"transport","deleted":true}]"#), Malformed::Form),
        (insert(r#""categories":[{"id":"c-0123abcd","deleted":true}]"#), Malformed::MissingKey),
        (insert(r#""categories":[{"id":"c-0123abcd","parent":"transport","deleted":false}]"#), Malformed::Type),
        (insert(r#""categories":[{"parent":"transport","id":"c-0123abcd","deleted":true}]"#), Malformed::KeyOrder),
        (insert(r#""gainsDebitReceiver":false"#), Malformed::Type),
        (insert(r#""gainsDebitReceiver":"later""#), Malformed::Form),
        (with(r#":2}"#, r#":1}"#), Malformed::Range),
        (with(r#":2}"#, r#":100}"#), Malformed::Range),
        (with(r#"{"00000000-0000-0000-0000-00000000000b":2}"#, r#"{}"#), Malformed::Empty),
        (with(r#""00000000-0000-0000-0000-00000000000b":2"#, r#""00000000-0000-0000-0000-00000000000d":2,"00000000-0000-0000-0000-00000000000b":2"#), Malformed::Order),
        (with(r#""00000000-0000-0000-0000-00000000000b":2"#, r#""00000000-0000-0000-0000-00000000000B":2"#), Malformed::Form),
        (with(r#""claimTagSecret""#, r#""importing":false,"claimTagSecret""#), Malformed::Type),
        (with(r#""claimTagSecret""#, r#""rotatedFrom":[],"claimTagSecret""#), Malformed::Empty),
        (with(r#""claimTagSecret""#, r#""rotatedFrom":["AAAA"],"claimTagSecret""#), Malformed::Form),
        (with(r#""HBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBw""#, r#""HBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHA""#), Malformed::Form),
        (with(r#"{"name":"Trip"}"#, r#"{"name":"Trip","description":""}"#), Malformed::Empty),
    ] {
        assert_eq!(read(&json), Err(malformed(expected)), "{json}");
    }

    let everything = format!(
        r#"{{"name":{{"name":"Trip","description":"Rome"}},"currency":"EUR","status":"archived","emoji":"🏖️","kind":"personal","budgets":{{"monthly":{{"food":10000,"rent":-1}},"alert":false}},"budgetsCustom":{{"c-0123abcd":500}},"categories":[{{"id":"c-0123abcd","name":"Vélo","emoji":"🚲","parent":"transport"}},{{"id":"food","name":"Repas","hidden":true}},{{"id":"rent"}},{{"id":"c-99999999","parent":"other","deleted":true}}],"gainsDebitReceiver":true,"defaultShares":{{"00000000-0000-0000-0000-00000000000b":2,"00000000-0000-0000-0000-00000000000d":99}},"importing":true,"rotatedFrom":["{}","{}"],"claimTagSecret":"HBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBw","ext":[{{"type":7,"flags":0,"value":"AA"}}]}}"#,
        crate::rotation::rotated_from_hash(&[0x08; 32]),
        crate::rotation::rotated_from_hash(&[0x07; 32]),
    );
    let project = read(&everything).unwrap();
    assert_eq!(project.categories.len(), 4);
    assert_eq!(project.gains_debit_receiver, Some(GainsDebitReceiver::True));
    assert_eq!(write_project(&project).unwrap().as_bytes(), padded(&everything));
    let created = insert(r#""gainsDebitReceiver":"created""#);
    assert_eq!(read(&created).unwrap().gains_debit_receiver, Some(GainsDebitReceiver::Created));
}

const REMOVED_SET: &str = r#""removed":["00000000-0000-0000-0000-00000000000b","00000000-0000-0000-0000-00000000000d"]"#;

fn with_removed(set: &str) -> String {
    PROJECT_JSON.replacen(r#","claimTagSecret""#, &format!(r#",{set},"claimTagSecret""#), 1)
}

#[test]
fn the_removed_set_is_a_strictly_ascending_list_after_default_shares() {
    let set = with_removed(REMOVED_SET);
    let written = read_project(&padded(&set)).and_then(|project| write_project(&project));
    assert_eq!(written.map(String::into_bytes), Ok(padded(&set)));
    let b = r#""00000000-0000-0000-0000-00000000000b""#;
    let d = r#""00000000-0000-0000-0000-00000000000d""#;
    let project = read_project(&padded(&set)).unwrap();
    assert_eq!(project.removed, vec![ALICE, BOB]);
    assert_eq!(PROJECT_GROUPS[9..11], ["defaultShares", "removed"]);
    let (mut hidden, mut restored) = (trip(), trip());
    hidden.set_removed(BOB, true);
    hidden.set_removed(ALICE, true);
    hidden.set_removed(ALICE, true);
    assert_eq!(hidden, project);
    restored.set_removed(BOB, false);
    assert_eq!(write_project(&restored).unwrap().as_bytes(), padded(PROJECT_JSON));
    hidden.set_removed(BOB, false);
    hidden.set_removed(ALICE, false);
    assert_eq!(hidden, trip());
    for (json, expected) in [
        (with_removed(&format!(r#""removed":[{d},{b}]"#)), Malformed::Order),
        (with_removed(&format!(r#""removed":[{b},{b}]"#)), Malformed::Order),
        (with_removed(r#""removed":[]"#), Malformed::Empty),
        (with_removed(r#""removed":["00000000-0000-0000-0000-00000000000B"]"#), Malformed::Form),
        (with_removed(r#""removed":true"#), Malformed::Type),
        (PROJECT_JSON.replacen(r#""defaultShares""#, &format!(r#"{REMOVED_SET},"defaultShares""#), 1), Malformed::KeyOrder),
    ] {
        assert_eq!(read_project(&padded(&json)), Err(malformed(expected)), "{json}");
    }
}

#[test]
fn a_v1_removed_moves_into_the_project_payloads_set() {
    let v1 = |json: &str| serde_json::from_str::<shared::UserPayload>(json).unwrap();
    let rows = [
        (BOB, v1(r#"{"name":"Bob","removed":true,"eid":"00000000-0000-0000-0000-00000000000d","slot":"participant","later":1}"#)),
        (Uuid::from_u128(0xe), v1(r#"{"name":"Erin"}"#)),
        (ALICE, v1(r#"{"name":"Alice","removed":true}"#)),
    ];
    let (participants, removed) = convert_participants(&rows);
    assert_eq!(removed, vec![ALICE, BOB]);
    let written: Vec<(Uuid, Vec<u8>)> = participants.iter().map(|(eid, participant)| (*eid, write_participant(participant).unwrap().into_bytes())).collect();
    let expected = vec![(BOB, padded(r#"{"name":"Bob"}"#)), (Uuid::from_u128(0xe), padded(r#"{"name":"Erin"}"#)), (ALICE, padded(r#"{"name":"Alice"}"#))];
    assert_eq!(written, expected);

    let project = Project { removed, ..trip() };
    let written = write_project(&project).unwrap();
    assert_eq!((unpadded(&written), written.len(), sha256(written.as_bytes()).as_str()), (with_removed(REMOVED_SET).as_str(), 512, "16a306abf6efb8e17ce9e432535df9a0b72f2b0897ad81428444a76765913de4"));
    assert_eq!(convert_participants(&rows[1..2]).1, Vec::<Uuid>::new());
    assert_eq!(write_project(&Project { removed: convert_participants(&rows[1..2]).1, ..trip() }).unwrap().as_bytes(), padded(PROJECT_JSON));
}

const COPY_JSON: &str = r#"{"methods":[{"kind":"iban","value":"FR7630006000011234567890189","label":"Main"},{"kind":"paypal","value":"alice@example.org"}],"sourceRev":3}"#;

fn v1_method(kind: &str, value: &str, label: Option<&str>, shared: bool) -> shared::PaymentMethod {
    shared::PaymentMethod { kind: kind.into(), value: value.into(), label: label.map(str::to_string), shared }
}

fn alice_copy() -> PaymentCopy {
    let method = |kind: &str, value: &str, label: Option<&str>| PaymentMethod { kind: kind.into(), value: value.into(), label: label.map(str::to_string), ext: vec![] };
    PaymentCopy { methods: vec![method("iban", "FR7630006000011234567890189", Some("Main")), method("paypal", "alice@example.org", None)], source_rev: 3, ext: vec![] }
}

#[test]
fn a_payment_copy_names_its_source_rev_and_carries_no_shared_flag() {
    let written = write_payment_copy(&Row::Live(alice_copy())).unwrap();
    assert_eq!((unpadded(&written), written.len(), sha256(written.as_bytes()).as_str()), (COPY_JSON, 256, "c6025edec06969a498ef7dde433511b37f7960bfccede2fa07408401fc6a0a09"));
    assert_eq!(read_payment_copy(&through_a_pair("payment-copy", COPY_JSON)), Ok(Row::Live(alice_copy())));
    let account = shared::PaymentMethods {
        methods: vec![
            v1_method("iban", "FR7630006000011234567890189", Some("Main"), true),
            v1_method("iban", "FR7610107001011234567890129", Some("Savings"), false),
            v1_method("paypal", "alice@example.org", Some(""), true),
        ],
    };
    for over_live in [false, true] {
        assert_eq!(derive_payment_copy(&account, 3, over_live), Some(Row::Live(alice_copy())));
    }
    let unshared = shared::PaymentMethods { methods: vec![v1_method("iban", "FR7610107001011234567890129", None, false)] };
    assert_eq!(derive_payment_copy(&unshared, 4, true), Some(Row::Deleted(vec![])));
    assert_eq!(derive_payment_copy(&unshared, 4, false), None, "no tombstone for a project that holds no live copy");
    assert_eq!(clear_source_rev(&Row::Live(alice_copy())), Some(3));
    assert_eq!(clear_source_rev(&Row::Deleted(vec![])), None);

    let with = |from: &str, to: &str| COPY_JSON.replacen(from, to, 1);
    let rev = |n: u64| with(r#""sourceRev":3"#, &format!(r#""sourceRev":{n}"#));
    for n in [1, MAX_JSON_INT] {
        assert_eq!(read_payment_copy(&padded(&rev(n))).map(|row| clear_source_rev(&row)), Ok(Some(n)), "{n}");
    }
    for (json, expected) in [
        (rev(0), Malformed::Range),
        (rev(MAX_JSON_INT + 1), Malformed::Range),
        (with(r#","sourceRev":3"#, ""), Malformed::MissingKey),
        (with(r#""label":"Main""#, r#""label":"Main","shared":true"#), Malformed::UnknownKey),
        (with(r#""label":"Main""#, r#""label":"""#), Malformed::Empty),
        (with(r#""sourceRev":3"#, r#""sourceRev":3,"rev":3"#), Malformed::UnknownKey),
        (with(r#""sourceRev":3"#, r#""sourceRev":"3""#), Malformed::Type),
        (r#"{"deleted":true,"sourceRev":3}"#.to_string(), Malformed::UnknownKey),
    ] {
        assert_eq!(read_payment_copy(&padded(&json)), Err(malformed(expected)), "{json}");
    }
    let empty = r#"{"methods":[],"sourceRev":1}"#;
    assert_eq!(read_payment_copy(&padded(empty)).and_then(|row| write_payment_copy(&row)).map(String::into_bytes), Ok(padded(empty)));
    assert_eq!(read_payment_copy(&through_a_pair("payment-copy", TOMBSTONE_JSON)), Ok(Row::Deleted(vec![])));
    assert_eq!(write_payment_copy(&Row::Deleted(vec![])).map(String::into_bytes), Ok(padded(TOMBSTONE_JSON)));
}

#[test]
fn a_payment_copy_is_padded_within_the_cap() {
    assert_eq!(PAYMENT_COPY_LARGEST, 24_560);
    let long = |len: usize| PaymentCopy { methods: vec![PaymentMethod { kind: "other".into(), value: "x".repeat(len), label: Some("Big".into()), ext: vec![] }], ..alice_copy() };
    let overhead = write_payment_copy(&Row::Live(long(0))).unwrap().trim_end().len();
    for (json_len, padded_len) in [(256, 256), (257, 512), (16_384, 16_384), (16_385, 24_560), (24_560, 24_560), (24_561, 24_561)] {
        let copy = long(json_len - overhead);
        let written = write_payment_copy(&Row::Live(copy.clone())).unwrap();
        assert_eq!((written.trim_end().len(), written.len()), (json_len, padded_len));
        assert_eq!(read_payment_copy(written.as_bytes()), Ok(Row::Live(copy)));
        let json = written.trim_end();
        for wrong in [json_len.max(256).next_power_of_two(), padded_len + 1, padded_len - 1] {
            if wrong != padded_len && wrong >= json_len {
                let bytes = format!("{json}{}", " ".repeat(wrong - json_len));
                assert_eq!(read_payment_copy(bytes.as_bytes()), Err(malformed(Malformed::Padding)), "{json_len} at {wrong}");
            }
        }
    }
}

#[test]
fn a_participant_carries_no_removed_key() {
    for (json, expected) in [
        (r#"{"name":"Alice","removed":true}"#, Malformed::UnknownKey),
        (r#"{"removed":true,"name":"Alice"}"#, Malformed::UnknownKey),
        (r#"{"name":"Alice","ext":[{"type":7,"flags":0,"value":"AQ"}],"removed":true}"#, Malformed::UnknownKey),
        (r#"{"name":"Alice","eid":"00000000-0000-0000-0000-00000000000b"}"#, Malformed::UnknownKey),
        (r#"{"ext":[{"type":7,"flags":0,"value":"AQ"}],"name":"Alice"}"#, Malformed::KeyOrder),
        (r#"{"ext":[{"type":7,"flags":0,"value":"AQ"}]}"#, Malformed::MissingKey),
    ] {
        assert_eq!(read_participant(&padded(json)), Err(malformed(expected)), "{json}");
    }
    let with_ext = r#"{"name":"Alice","ext":[{"type":7,"flags":0,"value":"AQ"}]}"#;
    assert_eq!(read_participant(&padded(with_ext)).and_then(|participant| write_participant(&participant)).map(String::into_bytes), Ok(padded(with_ext)));
}

#[test]
fn rule_keys_take_their_ranges() {
    let with = |from: &str, to: &str| RULE_JSON.replacen(from, to, 1);
    let read = |json: &str| read_rule(&padded(json));
    let never = r#"{"kind":"never"}"#;
    for (json, expected) in [
        (with(r#""interval":1"#, r#""interval":0"#), Malformed::Range),
        (with(r#""interval":1"#, r#""interval":4294967296"#), Malformed::Range),
        (with(r#""next":0"#, r#""next":4294967296"#), Malformed::Range),
        (with(never, r#"{"kind":"after","value":4294967296}"#), Malformed::Range),
        (with(never, r#"{"kind":"never","value":0}"#), Malformed::UnknownKey),
        (with(never, r#"{"kind":"after"}"#), Malformed::MissingKey),
        (with(never, r#"{"kind":"on","value":"2026-02-30"}"#), Malformed::Form),
        (with(never, r#"{"kind":"forever"}"#), Malformed::Form),
        (with(r#""monthly""#, r#""daily""#), Malformed::Form),
        (with(r#","sourceCurrency":"USD""#, r#","sourceCurrency":"""#), Malformed::Empty),
        (with(r#""paused":false,"#, ""), Malformed::MissingKey),
        (with(r#""seed":"00000000-0000-0000-0000-000000000010""#, r#""seed":"00000000-0000-0000-0000-000000000000""#), Malformed::Form),
    ] {
        assert_eq!(read(&json), Err(malformed(expected)), "{json}");
    }
    for json in [
        with(r#""interval":1"#, r#""interval":4294967295"#),
        with(r#""next":0"#, r#""next":4294967295"#),
        with(never, r#"{"kind":"after","value":0}"#),
        with(never, r#"{"kind":"after","value":4294967295}"#),
        with(never, r#"{"kind":"on","value":"2027-01-01"}"#),
        with(never, r#"{"kind":"on","value":"2027-01-01","ext":[{"type":1,"flags":0,"value":""}]}"#),
        with(r#""next":0"#, r#""next":0,"ext":[{"type":1,"flags":0,"value":""}]"#),
        with(r#""amount":1600}]"#, r#""amount":1600,"ext":[{"type":1,"flags":0,"value":""}]}]"#),
        with(r#""rate":"1.0815""#, r#""rate":"1.0815","rateAck":"0.5""#),
        with(r#""author":"00000000-0000-0000-0000-00000000000b""#, r#""author":"00000000-0000-0000-0000-00000000000b","ext":[{"type":3,"flags":1,"value":"__4"}]"#),
    ] {
        let rule = read(&json).unwrap_or_else(|e| panic!("{json}: {e:?}"));
        assert_eq!(write_rule(&rule).unwrap().as_bytes(), padded(&json));
    }
    let mut zero = rent();
    zero.schedule.interval = 0;
    assert_eq!(write_rule(&Row::Live(zero)), Err(malformed(Malformed::Range)));
}

#[test]
fn the_sealed_part_takes_its_keys_only_as_the_entry_says() {
    let c_p = c_p();
    let sealed = carol_sealed();
    let written = write_roster_sealed(&sealed, carol_entry(&c_p)).unwrap();
    let wrong = shared::recovery_sign::commitment(Uuid::from_u128(2), &rpk_0());
    let roster_hash = [Field::Bytes(&[0x2a; 32])];
    let opened = sealed_and_opened(&Slot { name: "roster-sealed", ids: &roster_hash, rev: None }, true, written.as_bytes());
    assert_eq!(read_roster_sealed(&opened, carol_entry(&c_p)), Ok(sealed.clone()));
    assert_eq!(read_roster_sealed(&opened, carol_entry(&wrong)), Err(Refused::Commitment));
    let other_rpk = shared::recovery_sign::rpk(&RECOVERY_KEY, ACCOUNT_C, 1);
    let mut swapped = sealed.clone();
    swapped.rpk = Some((other_rpk, 0));
    assert_eq!(write_roster_sealed(&swapped, carol_entry(&c_p)), Err(Refused::Commitment));
    let link_only = Entry { project: PROJECT_ID, account_member: false, c_p: Some(&c_p) };
    assert_eq!(read_roster_sealed(written.as_bytes(), link_only), Err(malformed(Malformed::Form)));
    let no_c_p = Entry { project: PROJECT_ID, account_member: true, c_p: None };
    assert_eq!(read_roster_sealed(written.as_bytes(), no_c_p), Err(malformed(Malformed::Form)));

    let device = RosterSealed { salt: [0x1d; 32], name: String::new(), pcert: None, rpk: None, ext: vec![] };
    let link_only = Entry { project: PROJECT_ID, account_member: false, c_p: None };
    let written = write_roster_sealed(&device, link_only).unwrap();
    assert_eq!(
        unpadded(&written),
        r#"{"salt":"HR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0","name":""}"#
    );
    let read = |json: &str| read_roster_sealed(&padded(json), link_only);
    for (json, expected) in [
        (r#"{"name":"","salt":"HR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0"}"#, Malformed::KeyOrder),
        (r#"{"salt":"HR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0","name":"","generation":0}"#, Malformed::MissingKey),
        (r#"{"salt":"HR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0","name":"","badge":"x"}"#, Malformed::UnknownKey),
        (r#"{"salt":"HR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0dHQ","name":""}"#, Malformed::Form),
        (r#"{"salt":"HR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0dHR0","name":null}"#, Malformed::Type),
    ] {
        assert_eq!(read(json), Err(malformed(expected)), "{json}");
    }
}

#[test]
fn a_record_or_a_list_entry_whose_signature_fails_counts_nothing() {
    let identity = identity_key().verifying_key();
    let record = carol_record();
    let written = write_recovery_record(&record, ACCOUNT_C, &identity).unwrap();
    let record_slot = Slot { name: "recovery-record", ids: &[], rev: Some(1) };
    let moved_generation = written.replacen(r#""generation":0"#, r#""generation":1"#, 1);
    let opened = sealed_and_opened(&record_slot, false, moved_generation.as_bytes());
    assert_eq!(read_recovery_record(&opened, ACCOUNT_C, &identity), Err(Refused::Signature));
    assert_eq!(read_recovery_record(written.as_bytes(), Uuid::from_u128(0xe), &identity), Err(Refused::Signature));
    assert_eq!(read_recovery_record(written.as_bytes(), ACCOUNT_C, &list_key().verifying_key()), Err(Refused::Signature));
    let mut flipped = record.clone();
    flipped.signature[0] ^= 1;
    assert_eq!(write_recovery_record(&flipped, ACCOUNT_C, &identity), Err(Refused::Signature));
    let mut moved = record.clone();
    moved.current.as_mut().unwrap().generation = 1;
    assert_eq!(write_recovery_record(&moved, ACCOUNT_C, &identity), Err(Refused::Signature));
    let mut two = record.clone();
    let (low, high) = (vec![0x01; PUBLIC_KEY_LENGTH], vec![0x02; PUBLIC_KEY_LENGTH]);
    two.replaced_rpks = vec![high.clone(), low.clone()];
    assert_eq!(write_recovery_record(&two, ACCOUNT_C, &identity), Err(malformed(Malformed::Order)));
    two.replaced_rpks = vec![low.clone(), low];
    assert_eq!(write_recovery_record(&two, ACCOUNT_C, &identity), Err(malformed(Malformed::Order)));

    let entry = install_entry();
    let written = write_device_list(&DeviceList { devices: vec![entry.clone()], ext: vec![] }).unwrap();
    let relabelled = written.replacen(r#""label":"Test""#, r#""label":"Tess""#, 1);
    let opened = sealed_and_opened(&Slot { name: "device-list", ids: &[], rev: Some(1) }, false, relabelled.as_bytes());
    let list = read_device_list(&opened).unwrap();
    assert_eq!(list.devices[0].label, "Tess");
    assert!(!device_entry_counts(ACCOUNT_C, &list.devices[0]));
    for change in [
        (|e: &mut DeviceEntry| e.label = "Tess".into()) as fn(&mut DeviceEntry),
        |e| e.certs = vec![],
        |e| e.added = day("2026-12-09"),
        |e| e.signature[3372] ^= 1,
        |e| e.ext = vec![ExtEntry { ty: 1, flags: 0, value: vec![] }],
    ] {
        let mut changed = entry.clone();
        change(&mut changed);
        assert!(!device_entry_counts(ACCOUNT_C, &changed));
        let list = DeviceList { devices: vec![changed.clone()], ext: vec![] };
        assert_eq!(read_device_list(write_device_list(&list).unwrap().as_bytes()), Ok(list));
    }
    assert!(!device_entry_counts(Uuid::from_u128(0xe), &entry));
    let mut long = entry.clone();
    long.label = "x".repeat(MAX_LABEL_BYTES + 1);
    assert_eq!(write_device_list(&DeviceList { devices: vec![long], ext: vec![] }), Err(malformed(Malformed::Range)));
    let mut second = entry.clone();
    second.id = Uuid::from_u128(0xe);
    assert_eq!(write_device_list(&DeviceList { devices: vec![entry.clone(), second], ext: vec![] }), Err(malformed(Malformed::Order)));
    let mut certs = entry;
    certs.certs = vec![[2; 32], [1; 32]];
    assert_eq!(write_device_list(&DeviceList { devices: vec![certs], ext: vec![] }), Err(malformed(Malformed::Order)));
}

#[test]
fn a_writer_refuses_what_its_reader_refuses() {
    let mut project = trip();
    project.default_shares = vec![(ALICE, 1)];
    assert_eq!(write_project(&project), Err(malformed(Malformed::Range)));
    let mut project = trip();
    project.description = Some(String::new());
    assert_eq!(write_project(&project), Err(malformed(Malformed::Empty)));
    let mut expense = dinner();
    expense.money.payers = vec![share(BOB, 1), share(ALICE, 1)];
    assert_eq!(write_expense(&Row::Live(expense)), Err(malformed(Malformed::Order)));
    let mut expense = dinner();
    expense.money.amount = MAX_AMOUNT_CENTS + 1;
    assert_eq!(write_expense(&Row::Live(expense)), Err(malformed(Malformed::Range)));
    let mut expense = dinner();
    expense.money.rate = Some(0.0);
    assert_eq!(write_expense(&Row::Live(expense)), Err(malformed(Malformed::Range)));
    let mut expense = dinner();
    expense.at = MAX_JSON_INT + 1;
    assert_eq!(write_expense(&Row::Live(expense)), Err(malformed(Malformed::Range)));
    let mut expense = dinner();
    expense.author = Some(Uuid::nil());
    assert_eq!(write_expense(&Row::Live(expense)), Err(malformed(Malformed::Form)));
    let mut history = renamed();
    history.action = Some((Action::Updated(vec![]), Target { row: Described::Project, rev: None, ext: vec![] }));
    assert_eq!(write_history(&history), Err(malformed(Malformed::Empty)));
    let mut history = renamed();
    history.action = Some((Action::Created, Target { row: Described::Rule(RULE_ID), rev: Some(0), ext: vec![] }));
    assert_eq!(write_history(&history), Err(malformed(Malformed::Range)));
}

const EXT_0: &str = r#""ext":[{"type":1,"flags":0,"value":"AQ"}]"#;

fn reads_as_its_own_bytes<T>(json: &str, read: impl Fn(&[u8]) -> Result<T, Refused>, write: impl Fn(&T) -> Result<String, Refused>) {
    let read = read(&padded(json)).unwrap_or_else(|e| panic!("{json}: {e:?}"));
    assert_eq!(write(&read).unwrap().as_bytes(), padded(json), "{json}");
}

#[test]
fn every_object_of_a_row_payload_may_end_with_its_own_ext() {
    let project = PROJECT_JSON
        .replacen(r#"{"name":"Trip"}"#, &format!(r#"{{"name":"Trip",{EXT_0}}}"#), 1)
        .replacen(
            r#""defaultShares""#,
            &format!(
                r#""budgets":{{"monthly":{{"food":100}},"alert":true,{EXT_0}}},"categories":[{{"id":"food","name":"Eats",{EXT_0}}},{{"id":"c-0123abcd","name":"Pets","parent":"other",{EXT_0}}},{{"id":"c-0123abce","parent":"other","deleted":true,{EXT_0}}}],"defaultShares""#
            ),
            1,
        );
    reads_as_its_own_bytes(&project, read_project, write_project);

    let rule = RULE_JSON
        .replacen(r#""amount":1600}]},"#, &format!(r#""amount":1600,{EXT_0}}}],{EXT_0}}},"#), 1)
        .replacen(r#"{"kind":"never"}}"#, &format!(r#"{{"kind":"never",{EXT_0}}},{EXT_0}}}"#), 1)
        .replacen(r#""next":0}"#, &format!(r#""next":0,{EXT_0}}}"#), 1);
    reads_as_its_own_bytes(&rule, read_rule, write_rule);

    let history = HISTORY_JSON.replacen(r#""rev":2}"#, &format!(r#""rev":2,{EXT_0}}}"#), 1);
    reads_as_its_own_bytes(&history, read_history, write_history);

    let flags = |flags: u8| vec![ExtEntry { ty: 1, flags, value: vec![] }];
    let mut in_a_side_entry = rent();
    in_a_side_entry.template.debtors.entries[1].ext = flags(2);
    assert_eq!(in_a_side_entry.template_effect(none), Effect { read_only: false, hidden: true });
    assert_eq!(in_a_side_entry.schedule_effect(none), Effect::default());
    let mut in_a_side = rent();
    in_a_side.template.payers.ext = flags(1);
    assert_eq!(in_a_side.template_effect(none), Effect { read_only: true, hidden: false });
    let mut in_ends = rent();
    in_ends.schedule.ends_ext = flags(2);
    assert_eq!(in_ends.schedule_effect(none), Effect { read_only: false, hidden: true });
    assert_eq!(in_ends.template_effect(none), Effect::default());
    let mut in_name = trip();
    in_name.name_ext = flags(1);
    assert_eq!(in_name.group_effect("name", none), Effect { read_only: true, hidden: false });
    assert_eq!(in_name.group_effect("currency", none), Effect::default());
    let mut whole_row = trip();
    whole_row.ext = flags(2);
    assert_eq!(whole_row.group_effect("currency", none), Effect { read_only: false, hidden: true });
    let mut in_target = renamed();
    in_target.action.as_mut().unwrap().1.ext = flags(2);
    assert_eq!(in_target.effect(none), Effect { read_only: false, hidden: true });
    assert_eq!(in_target.effect(|ty| ty == 1), Effect::default());

    let json = PROJECT_JSON.replacen(r#"{"name":"Trip"}"#, r#"{"name":"Trip","ext":[]}"#, 1);
    assert_eq!(read_project(&padded(&json)), Err(malformed(Malformed::Empty)), "{json}");
}

fn arb_id() -> impl Strategy<Value = Uuid> {
    (1..=u128::MAX).prop_map(Uuid::from_u128)
}

fn arb_text() -> impl Strategy<Value = String> {
    prop_oneof!["[\\x00-\\x7f]{0,6}", "[a-zé\u{2028}😀]{0,4}", any::<String>().prop_map(|s| s.chars().take(6).collect())]
}

fn arb_expense_type() -> impl Strategy<Value = ExpenseType> {
    prop::sample::select(vec![ExpenseType::Expense, ExpenseType::Transfer, ExpenseType::Gain])
}

fn arb_filled() -> impl Strategy<Value = String> {
    arb_text().prop_filter("a ? key holds something", |text| !text.is_empty())
}

fn arb_amount() -> impl Strategy<Value = i64> {
    prop_oneof![-MAX_AMOUNT_CENTS..=MAX_AMOUNT_CENTS, -2000..2000i64]
}

fn arb_rate() -> impl Strategy<Value = f64> {
    prop_oneof![1e-9..1e9f64, Just(1.0815), Just(0.5)].prop_filter("a valid rate", |rate| shared::is_valid_rate(*rate))
}

fn arb_date() -> impl Strategy<Value = Date> {
    (1970..2200i32, 1..=12u32, 1..=28u32).prop_map(|(y, m, d)| day(&format!("{y:04}-{m:02}-{d:02}")))
}

fn arb_ext() -> impl Strategy<Value = Vec<ExtEntry>> {
    prop::collection::btree_map(1..=u16::MAX, (0..=2u8, prop::collection::vec(any::<u8>(), 0..6)), 0..3)
        .prop_map(|map| map.into_iter().map(|(ty, (flags, value))| ExtEntry { ty, flags, value }).collect())
}

fn arb_shares() -> impl Strategy<Value = Vec<Share>> {
    prop::collection::btree_map(arb_id(), (arb_amount(), arb_ext()), 0..4)
        .prop_map(|map| map.into_iter().map(|(pid, (amount, ext))| Share { pid, amount, ext }).collect())
}

fn arb_expense() -> impl Strategy<Value = Expense> {
    let money = (
        arb_amount(),
        arb_expense_type(),
        arb_shares(),
        arb_shares(),
        prop::option::of(arb_filled()),
        prop::option::of(arb_amount()),
        prop::option::of(arb_rate()),
        any::<bool>(),
        arb_ext(),
    )
        .prop_map(|(amount, expense_type, payers, debtors, source_currency, source_amount, rate, estimate, ext)| Money {
            amount,
            expense_type,
            payers,
            debtors,
            source_currency,
            source_amount,
            rate,
            estimate,
            ext,
        });
    (
        money,
        arb_text(),
        arb_date(),
        prop::option::of(arb_filled()),
        prop::option::of(arb_filled()),
        prop::option::of(arb_id()),
        prop::option::of(arb_id()),
        0..=MAX_JSON_INT,
        arb_ext(),
    )
        .prop_map(|(money, name, date, description, category, author, recurring, at, ext)| Expense {
            money,
            name,
            date,
            description,
            category,
            author,
            recurring,
            at,
            ext,
        })
}

fn arb_side() -> impl Strategy<Value = Side> {
    (any::<bool>(), arb_shares(), arb_ext()).prop_map(|(exact, entries, ext)| Side { exact, entries, ext })
}

fn arb_rule() -> impl Strategy<Value = Rule> {
    let template = (
        arb_text(),
        arb_expense_type(),
        prop::option::of(arb_filled()),
        arb_amount(),
        arb_side(),
        arb_side(),
        prop::option::of(arb_filled()),
        prop::option::of(arb_amount()),
        prop::option::of(arb_rate()),
        prop::option::of(arb_rate()),
        any::<bool>(),
        arb_ext(),
    )
        .prop_map(
            |(name, expense_type, category, amount, payers, debtors, source_currency, source_amount, rate, rate_ack, variable, ext)| Template {
                name,
                expense_type,
                category,
                amount,
                payers,
                debtors,
                source_currency,
                source_amount,
                rate,
                rate_ack,
                variable,
                ext,
            },
        );
    let ends = prop_oneof![Just(Ends::Never), arb_date().prop_map(Ends::On), any::<u32>().prop_map(Ends::After)];
    let schedule = (prop::sample::select(FREQS.map(|(_, freq)| freq).to_vec()), 1..=u32::MAX, arb_date(), ends, any::<u32>(), arb_ext(), arb_ext(), arb_ext())
        .prop_map(|(freq, interval, anchor, ends, next, ext, rule_ext, ends_ext)| Schedule { freq, interval, anchor, ends, next, ext, rule_ext, ends_ext });
    (template, schedule, any::<bool>(), arb_id(), prop::option::of(arb_id()), arb_ext())
        .prop_map(|(template, schedule, paused, seed, author, ext)| Rule { template, schedule, paused, seed, author, ext })
}

fn arb_category() -> impl Strategy<Value = Category> {
    let custom_id = "c-[0-9a-f]{8}";
    let builtin = prop::sample::select(vec!["food", "rent", "transport", "other"]).prop_map(str::to_string);
    prop_oneof![
        (custom_id, arb_text(), prop::option::of(arb_filled()), builtin.clone(), arb_ext())
            .prop_map(|(id, name, emoji, parent, ext)| Category::Custom { id, name, emoji, parent, ext }),
        (builtin.clone(), prop::option::of(arb_filled()), prop::option::of(arb_filled()), any::<bool>(), arb_ext())
            .prop_map(|(id, name, emoji, hidden, ext)| Category::Override { id, name, emoji, hidden, ext }),
        ("c-[0-9a-f]{8}", builtin, arb_ext()).prop_map(|(id, parent, ext)| Category::Deletion { id, parent, ext }),
    ]
}

fn arb_project() -> impl Strategy<Value = Project> {
    let budgets = prop::option::of(
        (prop::collection::btree_map("[a-z]{1,6}", arb_amount(), 1..3), any::<bool>(), arb_ext())
            .prop_map(|(monthly, alert, ext)| Budgets { monthly: monthly.into_iter().collect(), alert, ext }),
    );
    let first = (
        arb_text(),
        prop::option::of(arb_filled()),
        arb_ext(),
        arb_text(),
        prop::sample::select(STATUSES.map(|(_, status)| status).to_vec()),
        prop::option::of(prop::sample::select(vec!["🏖️", "🚲", "1️⃣"]).prop_map(str::to_string)),
        any::<bool>(),
        budgets,
    );
    let second = (
        prop::collection::btree_map("c-[0-9a-f]{8}", 1..=MAX_AMOUNT_CENTS, 0..3),
        prop::collection::vec(arb_category(), 0..4),
        prop::option::of(prop_oneof![Just(GainsDebitReceiver::Created), Just(GainsDebitReceiver::True)]),
        prop::collection::btree_map(arb_id(), 2..=99u8, 0..3),
        prop::collection::btree_set(arb_id(), 0..3),
        any::<bool>(),
        prop::collection::vec(any::<[u8; 32]>(), 0..3),
        prop::option::of(any::<[u8; 32]>()),
        arb_ext(),
    );
    (first, second).prop_map(
        |(
            (name, description, name_ext, currency, status, emoji, personal, budgets),
            (budgets_custom, categories, gains_debit_receiver, default_shares, removed, importing, rotated_from, claim_tag_secret, ext),
        )| Project {
            name,
            description,
            name_ext,
            currency,
            status,
            emoji,
            personal,
            budgets,
            budgets_custom: budgets_custom.into_iter().collect(),
            categories,
            gains_debit_receiver,
            default_shares: default_shares.into_iter().collect(),
            removed: removed.into_iter().collect(),
            importing,
            rotated_from,
            claim_tag_secret,
            ext,
        },
    )
}

fn arb_history() -> impl Strategy<Value = History> {
    let row = prop_oneof![
        Just(Described::Project),
        arb_id().prop_map(Described::Participant),
        arb_id().prop_map(Described::Expense),
        arb_id().prop_map(Described::Rule),
    ];
    let target = (row, prop::option::of(1..=MAX_JSON_INT), arb_ext()).prop_map(|(row, rev, ext)| Target { row, rev, ext });
    let action = (target, 0..3u8, prop::collection::vec(any::<bool>(), PROJECT_GROUPS.len())).prop_map(|(target, kind, picks)| {
        let groups = target.row.groups();
        let mut changed: Vec<String> = groups.iter().zip(&picks).filter(|(_, pick)| **pick).map(|(group, _)| group.to_string()).collect();
        if changed.is_empty() {
            changed.push(groups[0].to_string());
        }
        let action = match kind {
            0 => Action::Created,
            1 => Action::Updated(changed),
            _ => Action::Deleted,
        };
        (action, target)
    });
    (arb_text(), prop::option::of(arb_id()), prop::option::of(action), 0..=MAX_JSON_INT, arb_ext())
        .prop_map(|(summary, actor, action, at, ext)| History { summary, actor, action, at, ext })
}

const MUTATION_BYTES: &[u8] = b" 0129-.e\\\"u,:{}[]tfnx\x01\xc3\xa9\xff";

fn mutated(mut bytes: Vec<u8>, edits: &[(usize, u8, usize)]) -> Vec<u8> {
    for &(at, op, pick) in edits {
        let byte = MUTATION_BYTES[pick % MUTATION_BYTES.len()];
        match op {
            0 => bytes.insert(at % (bytes.len() + 1), byte),
            1 => {
                bytes.remove(at % bytes.len());
            }
            _ => {
                let at = at % bytes.len();
                bytes[at] = byte;
            }
        }
    }
    bytes
}

/// Any bytes a reader takes are the writer's bytes for what it read: one encoding per value.
fn one_encoding<T>(bytes: &[u8], read: impl Fn(&[u8]) -> Result<T, Refused>, write: impl Fn(&T) -> Result<String, Refused>) -> Result<(), TestCaseError> {
    if let Ok(value) = read(bytes) {
        prop_assert_eq!(write(&value).map(String::into_bytes), Ok(bytes.to_vec()));
    }
    Ok(())
}

fn arb_edits() -> impl Strategy<Value = Vec<(usize, u8, usize)>> {
    prop::collection::vec((any::<usize>(), 0..3u8, any::<usize>()), 1..4)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn a_written_row_reads_back(expense in arb_expense(), rule in arb_rule(), project in arb_project(), history in arb_history()) {
        let written = write_expense(&Row::Live(expense.clone())).unwrap();
        prop_assert_eq!(read_expense(written.as_bytes()), Ok(Row::Live(expense)));
        let written = write_rule(&Row::Live(rule.clone())).unwrap();
        prop_assert_eq!(read_rule(written.as_bytes()), Ok(Row::Live(rule)));
        let written = write_project(&project).unwrap();
        prop_assert_eq!(read_project(written.as_bytes()), Ok(project));
        let written = write_history(&history).unwrap();
        prop_assert_eq!(read_history(written.as_bytes()), Ok(history));
    }

    #[test]
    fn a_written_participant_reads_back(name in arb_text(), ext in arb_ext()) {
        let participant = Participant { name, ext };
        let written = write_participant(&participant).unwrap();
        prop_assert_eq!(read_participant(written.as_bytes()), Ok(participant));
    }

    #[test]
    fn a_written_payment_copy_reads_back(
        methods in prop::collection::vec((arb_text(), arb_text(), prop::option::of(arb_filled()), arb_ext()), 0..4),
        source_rev in SOURCE_REVS,
        ext in arb_ext(),
        edits in arb_edits(),
    ) {
        let methods = methods.into_iter().map(|(kind, value, label, ext)| PaymentMethod { kind, value, label, ext }).collect();
        let copy = Row::Live(PaymentCopy { methods, source_rev, ext });
        let written = write_payment_copy(&copy).unwrap();
        prop_assert_eq!(read_payment_copy(written.as_bytes()), Ok(copy));
        one_encoding(&mutated(written.into_bytes(), &edits), read_payment_copy, write_payment_copy)?;
    }

    #[test]
    fn a_mutated_row_is_refused_or_read_as_its_own_bytes(
        expense in arb_expense(), rule in arb_rule(), project in arb_project(), history in arb_history(), edits in arb_edits()
    ) {
        let bytes = mutated(write_expense(&Row::Live(expense)).unwrap().into_bytes(), &edits);
        one_encoding(&bytes, read_expense, write_expense)?;
        let bytes = mutated(write_rule(&Row::Live(rule)).unwrap().into_bytes(), &edits);
        one_encoding(&bytes, read_rule, write_rule)?;
        let bytes = mutated(write_project(&project).unwrap().into_bytes(), &edits);
        one_encoding(&bytes, read_project, write_project)?;
        let bytes = mutated(write_history(&history).unwrap().into_bytes(), &edits);
        one_encoding(&bytes, read_history, write_history)?;
    }

    #[test]
    fn a_mutated_json_is_refused_or_read_as_its_own_bytes(
        expense in arb_expense(), rule in arb_rule(), project in arb_project(), history in arb_history(), edits in arb_edits()
    ) {
        let repadded = |written: String| {
            let mut json = mutated(unpadded(&written).as_bytes().to_vec(), &edits);
            json.resize(json.len().max(256).next_power_of_two(), b' ');
            json
        };
        one_encoding(&repadded(write_expense(&Row::Live(expense)).unwrap()), read_expense, write_expense)?;
        one_encoding(&repadded(write_rule(&Row::Live(rule)).unwrap()), read_rule, write_rule)?;
        one_encoding(&repadded(write_project(&project).unwrap()), read_project, write_project)?;
        one_encoding(&repadded(write_history(&history).unwrap()), read_history, write_history)?;
    }
}

