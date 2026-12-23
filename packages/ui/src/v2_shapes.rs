//! The v2 row and account payloads of SPEC §15.2.1, read and written on the strict JSON of
//! [`crate::v2_json`], each padded as `pad_json` pads. Reference code for the §16 vectors; nothing
//! in the app calls it yet. A writer refuses every value its reader refuses: it writes, reads its
//! bytes back and returns them only if they read as the value it was given.

use crate::v2_json::{
    amount, amount_value, array, b64, b64_value, b64url, b64url_value, boolean, date, ext_bytes, ext_value, group_effect, id,
    id_value, keyed, object, one_of, only_true, present, rate, rate_value, read_ext, read_padded, read_padded_within, string,
    strictly_ascending, uint, uint_value, write_padded, write_padded_within, Effect, ExtEntry, Key, Malformed, Value, EXT, INTERVALS,
    NEXTS, OCCURRENCES, SOURCE_REVS, TARGET_REVS, TIMES,
};
use hkdf::Hkdf;
use sha2::{Digest, Sha256};
use shared::composite_sig::{Signature, VerifyingKey, PUBLIC_KEY_LENGTH, SIGNATURE_LENGTH};
use shared::time::Date;
use shared::ExpenseType;
use uuid::Uuid;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Refused {
    Malformed(Malformed),
    /// A sealed part's `rpk` that does not open the entry's `c_P` (SPEC §15.2.1, §15.8.4).
    Commitment,
    /// A recovery record whose signature does not verify under the account identity key.
    Signature,
    /// A version of a row above its verified tombstone, or whose parent is the tombstone.
    AfterTombstone,
}

impl From<Malformed> for Refused {
    fn from(malformed: Malformed) -> Self {
        Refused::Malformed(malformed)
    }
}

type Read<T> = Result<T, Malformed>;

fn field(bytes: &[u8]) -> Vec<u8> {
    let length = u32::try_from(bytes.len()).expect("a field fits in u32");
    [&length.to_be_bytes()[..], bytes].concat()
}

fn entries(pairs: Vec<(&str, Option<Value>)>) -> Value {
    Value::Object(pairs.into_iter().filter_map(|(key, value)| Some((key.to_string(), value?))).collect())
}

fn text(value: &str) -> Value {
    Value::Str(value.to_string())
}

/// A `?` key holds something when present: an empty string, list or object is written as no key
/// (backlog 37.45 (a)).
fn filled(text: &str) -> Read<String> {
    if text.is_empty() {
        return Err(Malformed::Empty);
    }
    Ok(text.to_string())
}

fn optional_text(value: Option<&Value>) -> Read<Option<String>> {
    value.map(|value| filled(string(value)?)).transpose()
}

fn optional_text_value(text: &Option<String>) -> Option<Value> {
    text.as_deref().map(self::text)
}

fn filled_list(value: &Value) -> Read<&[Value]> {
    let items = array(value)?;
    if items.is_empty() {
        return Err(Malformed::Empty);
    }
    Ok(items)
}

fn filled_keyed(value: &Value) -> Read<&[(String, Value)]> {
    let entries = keyed(value)?;
    if entries.is_empty() {
        return Err(Malformed::Empty);
    }
    Ok(entries)
}

fn ext_of(value: Option<&Value>) -> Read<Vec<ExtEntry>> {
    Ok(value.map(read_ext).transpose()?.unwrap_or_default())
}

fn flag(value: Option<&Value>) -> Read<bool> {
    value.map(only_true).transpose().map(|v| v.is_some())
}

fn true_value(on: bool) -> Option<Value> {
    on.then_some(Value::Bool(true))
}

fn list_value(items: Vec<Value>) -> Option<Value> {
    (!items.is_empty()).then_some(Value::Array(items))
}

fn keyed_value(entries: Vec<(String, Value)>) -> Option<Value> {
    (!entries.is_empty()).then_some(Value::Object(entries))
}

fn bytes32(value: &Value) -> Read<[u8; 32]> {
    Ok(b64url(value, Some(32))?.try_into().expect("32 bytes"))
}

fn u32_of(value: &Value, range: std::ops::RangeInclusive<u64>) -> Read<u32> {
    u32::try_from(uint(value, range)?).map_err(|_| Malformed::Range)
}

/// Writes `value` padded and returns the bytes only if `read` gives back `expected`.
fn checked_write<T: PartialEq>(value: Read<Value>, read: impl Fn(&[u8]) -> Result<T, Refused>, expected: &T) -> Result<String, Refused> {
    checked_bytes(write_padded(&value?), read, expected)
}

fn checked_bytes<T: PartialEq>(written: String, read: impl Fn(&[u8]) -> Result<T, Refused>, expected: &T) -> Result<String, Refused> {
    match read(written.as_bytes()) {
        Ok(back) if &back == expected => Ok(written),
        Ok(_) => Err(Malformed::NotCanonical.into()),
        Err(refused) => Err(refused),
    }
}

/// The merge groups of each row slot, in layout order: what a history entry's `changed` names
/// (SPEC §15.2.1). The top-level `ext` is a group of its own.
pub const PROJECT_GROUPS: [&str; 15] = [
    "name",
    "currency",
    "status",
    "emoji",
    "kind",
    "budgets",
    "budgetsCustom",
    "categories",
    "gainsDebitReceiver",
    "defaultShares",
    "removed",
    "importing",
    "rotatedFrom",
    "claimTagSecret",
    "ext",
];
pub const PARTICIPANT_GROUPS: [&str; 2] = ["participant", "ext"];
pub const EXPENSE_GROUPS: [&str; 9] = ["money", "name", "date", "description", "category", "author", "recurring", "at", "ext"];
pub const RULE_GROUPS: [&str; 6] = ["template", "schedule", "paused", "seed", "author", "ext"];

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Status {
    Ongoing,
    Closed,
    Archived,
}

const STATUSES: [(&str, Status); 3] = [("ongoing", Status::Ongoing), ("closed", Status::Closed), ("archived", Status::Archived)];

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum GainsDebitReceiver {
    Created,
    True,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Budgets {
    pub monthly: Vec<(String, i64)>,
    pub alert: bool,
    pub ext: Vec<ExtEntry>,
}

/// One of the three forms `custom.rs` writes (SPEC §15.2.1).
#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Category {
    Custom { id: String, name: String, emoji: Option<String>, parent: String, ext: Vec<ExtEntry> },
    Override { id: String, name: Option<String>, emoji: Option<String>, hidden: bool, ext: Vec<ExtEntry> },
    Deletion { id: String, parent: String, ext: Vec<ExtEntry> },
}

impl Category {
    fn ext(&self) -> &[ExtEntry] {
        match self {
            Category::Custom { ext, .. } | Category::Override { ext, .. } | Category::Deletion { ext, .. } => ext,
        }
    }
}

pub const MAX_CATEGORIES: usize = 30;
pub const DEFAULT_SHARES: std::ops::RangeInclusive<u64> = 2..=99;

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Project {
    pub name: String,
    pub description: Option<String>,
    /// The `name` group's own `ext`.
    pub name_ext: Vec<ExtEntry>,
    pub currency: String,
    pub status: Status,
    pub emoji: Option<String>,
    pub personal: bool,
    pub budgets: Option<Budgets>,
    pub budgets_custom: Vec<(String, i64)>,
    pub categories: Vec<Category>,
    pub gains_debit_receiver: Option<GainsDebitReceiver>,
    pub default_shares: Vec<(Uuid, u8)>,
    /// SPEC §15.2.1, backlog 0.175 (d).
    pub removed: Vec<Uuid>,
    pub importing: bool,
    pub rotated_from: Vec<[u8; 32]>,
    pub claim_tag_secret: Option<[u8; 32]>,
    pub ext: Vec<ExtEntry>,
}

const PROJECT: [Key; 15] = [
    Key::required("name"),
    Key::required("currency"),
    Key::required("status"),
    Key::optional("emoji"),
    Key::optional("kind"),
    Key::optional("budgets"),
    Key::optional("budgetsCustom"),
    Key::optional("categories"),
    Key::optional("gainsDebitReceiver"),
    Key::optional("defaultShares"),
    Key::optional("removed"),
    Key::optional("importing"),
    Key::optional("rotatedFrom"),
    Key::optional("claimTagSecret"),
    EXT,
];
const PROJECT_NAME: [Key; 3] = [Key::required("name"), Key::optional("description"), EXT];
const BUDGETS: [Key; 3] = [Key::required("monthly"), Key::required("alert"), EXT];
const CATEGORY: [Key; 7] = [
    Key::required("id"),
    Key::by_form("name"),
    Key::optional("emoji"),
    Key::optional("parent"),
    Key::optional("hidden"),
    Key::optional("deleted"),
    EXT,
];

fn category(value: &Value) -> Read<Category> {
    let [id, name, emoji, parent, hidden, deleted, ext] = object(value, &CATEGORY)?;
    let id = filled(string(present(id)?)?)?;
    let name = name.map(|name| string(name).map(str::to_string)).transpose()?;
    let emoji = optional_text(emoji)?;
    let parent = optional_text(parent)?;
    let (hidden, deleted, ext) = (flag(hidden)?, flag(deleted)?, ext_of(ext)?);
    match (deleted, crate::categories::custom::is_custom_id(&id)) {
        (true, _) if name.is_none() && emoji.is_none() && !hidden => Ok(Category::Deletion { id, parent: parent.ok_or(Malformed::MissingKey)?, ext }),
        (false, true) if !hidden => Ok(Category::Custom {
            id,
            name: name.ok_or(Malformed::MissingKey)?,
            emoji,
            parent: parent.ok_or(Malformed::MissingKey)?,
            ext,
        }),
        (false, false) if parent.is_none() => Ok(Category::Override { id, name: name.map(|name| filled(&name)).transpose()?, emoji, hidden, ext }),
        _ => Err(Malformed::Form),
    }
}

fn category_value(category: &Category) -> Read<Value> {
    Ok(match category {
        Category::Custom { id, name, emoji, parent, ext } => entries(vec![
            ("id", Some(text(id))),
            ("name", Some(text(name))),
            ("emoji", optional_text_value(emoji)),
            ("parent", Some(text(parent))),
            ("ext", ext_value(ext)?),
        ]),
        Category::Override { id, name, emoji, hidden, ext } => entries(vec![
            ("id", Some(text(id))),
            ("name", name.as_deref().map(text)),
            ("emoji", optional_text_value(emoji)),
            ("hidden", true_value(*hidden)),
            ("ext", ext_value(ext)?),
        ]),
        Category::Deletion { id, parent, ext } => {
            entries(vec![("id", Some(text(id))), ("parent", Some(text(parent))), ("deleted", Some(Value::Bool(true))), ("ext", ext_value(ext)?)])
        }
    })
}

fn amounts(value: &Value, above_zero: bool) -> Read<Vec<(String, i64)>> {
    filled_keyed(value)?
        .iter()
        .map(|(key, value)| {
            let cents = amount(value)?;
            if above_zero && cents <= 0 {
                return Err(Malformed::Range);
            }
            Ok((filled(key)?, cents))
        })
        .collect()
}

fn amounts_value(entries: &[(String, i64)]) -> Read<Option<Value>> {
    Ok(keyed_value(entries.iter().map(|(key, cents)| Ok((key.clone(), amount_value(*cents)?))).collect::<Read<_>>()?))
}

pub fn read_project(bytes: &[u8]) -> Result<Project, Refused> {
    let value = read_padded(bytes)?;
    let [name, currency, status, emoji, kind, budgets, budgets_custom, categories, gains, default_shares, removed, importing, rotated_from, claim_tag_secret, ext] =
        object(&value, &PROJECT)?;
    let [title, description, name_ext] = object(present(name)?, &PROJECT_NAME)?;
    let status = one_of(present(status)?, &STATUSES.map(|(name, _)| name))?;
    let emoji = optional_text(emoji)?;
    if emoji.as_deref().is_some_and(|emoji| !shared::emoji::is_allowed_emoji(emoji)) {
        return Err(Malformed::Form.into());
    }
    let budgets = budgets
        .map(|budgets| {
            let [monthly, alert, ext] = object(budgets, &BUDGETS)?;
            Ok::<_, Malformed>(Budgets { monthly: amounts(present(monthly)?, false)?, alert: boolean(present(alert)?)?, ext: ext_of(ext)? })
        })
        .transpose()?;
    let budgets_custom = budgets_custom.map(|value| amounts(value, true)).transpose()?.unwrap_or_default();
    if budgets_custom.iter().any(|(id, _)| !crate::categories::custom::is_custom_id(id)) {
        return Err(Malformed::Form.into());
    }
    let categories = match categories {
        Some(value) => {
            let items = filled_list(value)?;
            if items.len() > MAX_CATEGORIES {
                return Err(Malformed::Range.into());
            }
            items.iter().map(category).collect::<Read<Vec<_>>>()?
        }
        None => Vec::new(),
    };
    let gains = gains
        .map(|value| match value {
            Value::Bool(true) => Ok(GainsDebitReceiver::True),
            value => one_of(value, &["created"]).map(|_| GainsDebitReceiver::Created),
        })
        .transpose()?;
    let default_shares = default_shares
        .map(|value| {
            filled_keyed(value)?
                .iter()
                .map(|(key, count)| Ok((id(&text(key))?, uint(count, DEFAULT_SHARES)? as u8)))
                .collect::<Read<Vec<_>>>()
        })
        .transpose()?
        .unwrap_or_default();
    let removed = removed.map(|value| filled_list(value)?.iter().map(id).collect::<Read<Vec<_>>>()).transpose()?.unwrap_or_default();
    strictly_ascending(&removed, |participant| *participant.as_bytes())?;
    let rotated_from = rotated_from
        .map(|value| {
            filled_list(value)?.iter().map(|hash| b64(hash)?.try_into().map_err(|_| Malformed::Form)).collect::<Read<Vec<[u8; 32]>>>()
        })
        .transpose()?
        .unwrap_or_default();
    Ok(Project {
        name: string(present(title)?)?.to_string(),
        description: optional_text(description)?,
        name_ext: ext_of(name_ext)?,
        currency: string(present(currency)?)?.to_string(),
        status: STATUSES.iter().find(|(name, _)| *name == status).expect("one of the statuses").1,
        emoji,
        personal: kind.map(|kind| one_of(kind, &["personal"])).transpose()?.is_some(),
        budgets,
        budgets_custom,
        categories,
        gains_debit_receiver: gains,
        default_shares,
        removed,
        importing: flag(importing)?,
        rotated_from,
        claim_tag_secret: claim_tag_secret.map(bytes32).transpose()?,
        ext: ext_of(ext)?,
    })
}

fn project_value(project: &Project) -> Read<Value> {
    let budgets = match &project.budgets {
        Some(budgets) => Some(entries(vec![
            ("monthly", amounts_value(&budgets.monthly)?),
            ("alert", Some(Value::Bool(budgets.alert))),
            ("ext", ext_value(&budgets.ext)?),
        ])),
        None => None,
    };
    let default_shares = project
        .default_shares
        .iter()
        .map(|(participant, count)| Ok((string(&id_value(*participant)?)?.to_string(), uint_value(u64::from(*count), DEFAULT_SHARES)?)))
        .collect::<Read<Vec<_>>>()?;
    Ok(entries(vec![
        (
            "name",
            Some(entries(vec![
                ("name", Some(text(&project.name))),
                ("description", optional_text_value(&project.description)),
                ("ext", ext_value(&project.name_ext)?),
            ])),
        ),
        ("currency", Some(text(&project.currency))),
        ("status", Some(text(STATUSES.iter().find(|(_, status)| *status == project.status).expect("every status").0))),
        ("emoji", optional_text_value(&project.emoji)),
        ("kind", project.personal.then(|| text("personal"))),
        ("budgets", budgets),
        ("budgetsCustom", amounts_value(&project.budgets_custom)?),
        ("categories", list_value(project.categories.iter().map(category_value).collect::<Read<_>>()?)),
        (
            "gainsDebitReceiver",
            project.gains_debit_receiver.map(|gains| match gains {
                GainsDebitReceiver::Created => text("created"),
                GainsDebitReceiver::True => Value::Bool(true),
            }),
        ),
        ("defaultShares", keyed_value(default_shares)),
        ("removed", list_value(project.removed.iter().map(|participant| id_value(*participant)).collect::<Read<_>>()?)),
        ("importing", true_value(project.importing)),
        ("rotatedFrom", list_value(project.rotated_from.iter().map(|hash| b64_value(hash)).collect())),
        ("claimTagSecret", project.claim_tag_secret.map(|secret| b64url_value(&secret))),
        ("ext", ext_value(&project.ext)?),
    ]))
}

impl Project {
    /// A group's effect (SPEC §15.2.1): its own `ext`, that of every object inside it, and the
    /// row's top-level `ext`. Only `name`, `budgets` and `categories` hold objects of their own.
    pub fn group_effect(&self, group: &str, understood: impl Fn(u16) -> bool) -> Effect {
        let own: Vec<ExtEntry> = match group {
            "name" => self.name_ext.clone(),
            "budgets" => self.budgets.iter().flat_map(|budgets| budgets.ext.iter().cloned()).collect(),
            "categories" => self.categories.iter().flat_map(|category| category.ext().iter().cloned()).collect(),
            _ => vec![],
        };
        group_effect(&self.ext, &own, understood)
    }

    /// A hide or a restore: in v2 a write of the project row's set, of no participant row (SPEC
    /// §15.2.1, backlog 0.175 (d)).
    pub fn set_removed(&mut self, participant: Uuid, removed: bool) {
        match (self.removed.binary_search(&participant), removed) {
            (Err(at), true) => self.removed.insert(at, participant),
            (Ok(at), false) => {
                self.removed.remove(at);
            }
            _ => {}
        }
    }
}

pub fn write_project(project: &Project) -> Result<String, Refused> {
    checked_write(project_value(project), read_project, project)
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Participant {
    pub name: String,
    pub ext: Vec<ExtEntry>,
}

const PARTICIPANT: [Key; 2] = [Key::required("name"), EXT];

pub fn read_participant(bytes: &[u8]) -> Result<Participant, Refused> {
    let value = read_padded(bytes)?;
    let [name, ext] = object(&value, &PARTICIPANT)?;
    Ok(Participant { name: string(present(name)?)?.to_string(), ext: ext_of(ext)? })
}

pub fn write_participant(participant: &Participant) -> Result<String, Refused> {
    let value = ext_value(&participant.ext).map(|ext| entries(vec![("name", Some(text(&participant.name))), ("ext", ext)]));
    checked_write(value, read_participant, participant)
}

/// A project's v1 participant rows converted (SPEC §15.2.1, backlog 0.175 (d)): each keeps its
/// name, every other v1 key dropped, and each one v1 marks `removed` goes into the project
/// payload's set, returned strictly ascending.
pub fn convert_participants(rows: &[(Uuid, shared::UserPayload)]) -> (Vec<(Uuid, Participant)>, Vec<Uuid>) {
    let participants = rows.iter().map(|(eid, v1)| (*eid, Participant { name: v1.name.clone(), ext: vec![] })).collect();
    let mut removed: Vec<Uuid> = rows.iter().filter(|(_, v1)| v1.removed).map(|(eid, _)| *eid).collect();
    removed.sort();
    removed.dedup();
    (participants, removed)
}

/// A payer or a debtor of an expense: a participant's entity id and its amount.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Share {
    pub pid: Uuid,
    pub amount: i64,
    pub ext: Vec<ExtEntry>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Money {
    pub amount: i64,
    pub expense_type: ExpenseType,
    pub payers: Vec<Share>,
    pub debtors: Vec<Share>,
    pub source_currency: Option<String>,
    pub source_amount: Option<i64>,
    pub rate: Option<f64>,
    pub estimate: bool,
    pub ext: Vec<ExtEntry>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Expense {
    pub money: Money,
    pub name: String,
    pub date: Date,
    pub description: Option<String>,
    pub category: Option<String>,
    pub author: Option<Uuid>,
    pub recurring: Option<Uuid>,
    pub at: u64,
    pub ext: Vec<ExtEntry>,
}

impl Expense {
    /// The `money` group's effect: its own `ext`, each share's, and the row's top-level `ext`.
    pub fn money_effect(&self, understood: impl Fn(u16) -> bool) -> Effect {
        let shares = self.money.payers.iter().chain(&self.money.debtors).flat_map(|share| share.ext.iter().cloned());
        let group: Vec<ExtEntry> = self.money.ext.iter().cloned().chain(shares).collect();
        group_effect(&self.ext, &group, understood)
    }

    /// A row whose `money` group is hidden counts in no balance (SPEC §15.5.2).
    pub fn counts_in_balances(&self, understood: impl Fn(u16) -> bool) -> bool {
        !self.money_effect(understood).hidden
    }
}

/// A live row, or the tombstone of a deleted expense or rule (SPEC §15.2.1), whose `ext` holds
/// flags-0 entries only (backlog 37.54 (b)).
#[derive(Debug, PartialEq, Clone)]
pub enum Row<T> {
    Live(T),
    Deleted(Vec<ExtEntry>),
}

const MONEY: [Key; 9] = [
    Key::required("amount"),
    Key::required("expenseType"),
    Key::required("payers"),
    Key::required("debtors"),
    Key::optional("sourceCurrency"),
    Key::optional("sourceAmount"),
    Key::optional("rate"),
    Key::optional("estimate"),
    EXT,
];
const SHARE: [Key; 3] = [Key::required("pid"), Key::required("amount"), EXT];
const EXPENSE: [Key; 9] = [
    Key::required("money"),
    Key::required("name"),
    Key::required("date"),
    Key::optional("description"),
    Key::optional("category"),
    Key::optional("author"),
    Key::optional("recurring"),
    Key::required("at"),
    EXT,
];
const TOMBSTONE: [Key; 2] = [Key::required("deleted"), EXT];
pub const TOMBSTONE_JSON: &str = r#"{"deleted":true}"#;

/// v1's three values, and no other: a later kind of expense comes with a flags-2 entry in the
/// `ext` of its group, which older devices leave out of balances (SPEC §15.2.1, backlog 37.46 (b)).
fn expense_type_of(value: &Value) -> Read<ExpenseType> {
    ExpenseType::parse(string(value)?).ok_or(Malformed::Form)
}

fn shares(value: &Value) -> Read<Vec<Share>> {
    let shares = array(value)?
        .iter()
        .map(|share| {
            let [pid, amount_, ext] = object(share, &SHARE)?;
            Ok(Share { pid: id(present(pid)?)?, amount: amount(present(amount_)?)?, ext: ext_of(ext)? })
        })
        .collect::<Read<Vec<_>>>()?;
    strictly_ascending(&shares, |share| *share.pid.as_bytes())?;
    Ok(shares)
}

fn shares_value(shares: &[Share]) -> Read<Value> {
    let items = shares
        .iter()
        .map(|share| Ok(entries(vec![("pid", Some(id_value(share.pid)?)), ("amount", Some(amount_value(share.amount)?)), ("ext", ext_value(&share.ext)?)])))
        .collect::<Read<Vec<_>>>()?;
    Ok(Value::Array(items))
}

fn read_row<T>(bytes: &[u8], live: impl Fn(&Value) -> Read<T>) -> Result<Row<T>, Refused> {
    row_of(read_padded(bytes)?, live)
}

fn row_of<T>(value: Value, live: impl Fn(&Value) -> Read<T>) -> Result<Row<T>, Refused> {
    if let Value::Object(pairs) = &value {
        if pairs.first().is_some_and(|(key, _)| key == "deleted") {
            let [deleted, ext] = object(&value, &TOMBSTONE)?;
            only_true(present(deleted)?)?;
            let ext = ext_of(ext)?;
            if ext.iter().any(|entry| entry.flags != 0) {
                return Err(Malformed::Range.into());
            }
            return Ok(Row::Deleted(ext));
        }
    }
    Ok(Row::Live(live(&value)?))
}

fn write_row<T: PartialEq>(row: &Row<T>, value: impl Fn(&T) -> Read<Value>, read: impl Fn(&[u8]) -> Result<Row<T>, Refused>) -> Result<String, Refused> {
    checked_write(row_value(row, value), read, row)
}

fn row_value<T>(row: &Row<T>, value: impl Fn(&T) -> Read<Value>) -> Read<Value> {
    match row {
        Row::Live(live) => value(live),
        Row::Deleted(ext) => ext_value(ext).map(|ext| entries(vec![("deleted", Some(Value::Bool(true))), ("ext", ext)])),
    }
}

fn expense(value: &Value) -> Read<Expense> {
    let [money, name, date_, description, category, author, recurring, at, ext] = object(value, &EXPENSE)?;
    let [amount_, expense_type, payers, debtors, source_currency, source_amount, rate_, estimate, money_ext] = object(present(money)?, &MONEY)?;
    Ok(Expense {
        money: Money {
            amount: amount(present(amount_)?)?,
            expense_type: expense_type_of(present(expense_type)?)?,
            payers: shares(present(payers)?)?,
            debtors: shares(present(debtors)?)?,
            source_currency: optional_text(source_currency)?,
            source_amount: source_amount.map(amount).transpose()?,
            rate: rate_.map(rate).transpose()?,
            estimate: flag(estimate)?,
            ext: ext_of(money_ext)?,
        },
        name: string(present(name)?)?.to_string(),
        date: date(present(date_)?)?,
        description: optional_text(description)?,
        category: optional_text(category)?,
        author: author.map(id).transpose()?,
        recurring: recurring.map(id).transpose()?,
        at: uint(present(at)?, TIMES)?,
        ext: ext_of(ext)?,
    })
}

fn expense_value(expense: &Expense) -> Read<Value> {
    let money = &expense.money;
    Ok(entries(vec![
        (
            "money",
            Some(entries(vec![
                ("amount", Some(amount_value(money.amount)?)),
                ("expenseType", Some(text(money.expense_type.as_str()))),
                ("payers", Some(shares_value(&money.payers)?)),
                ("debtors", Some(shares_value(&money.debtors)?)),
                ("sourceCurrency", optional_text_value(&money.source_currency)),
                ("sourceAmount", money.source_amount.map(amount_value).transpose()?),
                ("rate", money.rate.map(rate_value).transpose()?),
                ("estimate", true_value(money.estimate)),
                ("ext", ext_value(&money.ext)?),
            ])),
        ),
        ("name", Some(text(&expense.name))),
        ("date", Some(text(&expense.date.to_string()))),
        ("description", optional_text_value(&expense.description)),
        ("category", optional_text_value(&expense.category)),
        ("author", expense.author.map(id_value).transpose()?),
        ("recurring", expense.recurring.map(id_value).transpose()?),
        ("at", Some(uint_value(expense.at, TIMES)?)),
        ("ext", ext_value(&expense.ext)?),
    ]))
}

pub fn read_expense(bytes: &[u8]) -> Result<Row<Expense>, Refused> {
    read_row(bytes, expense)
}

pub fn write_expense(row: &Row<Expense>) -> Result<String, Refused> {
    write_row(row, expense_value, read_expense)
}

/// A rule's payers or debtors: each entry has the form of an expense share, so an occurrence
/// carries an entry's `ext` onto the share it builds (SPEC §15.2.1, backlog 37.44 (c)).
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Side {
    pub exact: bool,
    pub entries: Vec<Share>,
    pub ext: Vec<ExtEntry>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Template {
    pub name: String,
    pub expense_type: ExpenseType,
    pub category: Option<String>,
    pub amount: i64,
    pub payers: Side,
    pub debtors: Side,
    pub source_currency: Option<String>,
    pub source_amount: Option<i64>,
    pub rate: Option<f64>,
    pub rate_ack: Option<f64>,
    pub variable: bool,
    pub ext: Vec<ExtEntry>,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Freq {
    Weekly,
    Monthly,
    Yearly,
}

const FREQS: [(&str, Freq); 3] = [("weekly", Freq::Weekly), ("monthly", Freq::Monthly), ("yearly", Freq::Yearly)];

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Ends {
    Never,
    On(Date),
    After(u32),
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Schedule {
    pub freq: Freq,
    pub interval: u32,
    pub anchor: Date,
    pub ends: Ends,
    pub next: u32,
    /// The `ext` of the `schedule` group, of its `rule` and of `ends`.
    pub ext: Vec<ExtEntry>,
    pub rule_ext: Vec<ExtEntry>,
    pub ends_ext: Vec<ExtEntry>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Rule {
    pub template: Template,
    pub schedule: Schedule,
    pub paused: bool,
    pub seed: Uuid,
    pub author: Option<Uuid>,
    pub ext: Vec<ExtEntry>,
}

impl Rule {
    /// The `template` group's effect: its own `ext`, each side's and each side entry's, and the
    /// row's top-level `ext`.
    pub fn template_effect(&self, understood: impl Fn(u16) -> bool) -> Effect {
        let sides = [&self.template.payers, &self.template.debtors];
        let inner = sides.into_iter().flat_map(|side| side.ext.iter().chain(side.entries.iter().flat_map(|entry| &entry.ext)));
        let group: Vec<ExtEntry> = self.template.ext.iter().chain(inner).cloned().collect();
        group_effect(&self.ext, &group, understood)
    }

    pub fn schedule_effect(&self, understood: impl Fn(u16) -> bool) -> Effect {
        let schedule = &self.schedule;
        let group: Vec<ExtEntry> = schedule.ext.iter().chain(&schedule.rule_ext).chain(&schedule.ends_ext).cloned().collect();
        group_effect(&self.ext, &group, understood)
    }
}

const TEMPLATE: [Key; 12] = [
    Key::required("name"),
    Key::required("expenseType"),
    Key::optional("category"),
    Key::required("amount"),
    Key::required("payers"),
    Key::required("debtors"),
    Key::optional("sourceCurrency"),
    Key::optional("sourceAmount"),
    Key::optional("rate"),
    Key::optional("rateAck"),
    Key::required("variable"),
    EXT,
];
const SIDE: [Key; 3] = [Key::required("exact"), Key::required("entries"), EXT];
const SCHEDULE: [Key; 3] = [Key::required("rule"), Key::required("next"), EXT];
const SCHEDULE_RULE: [Key; 5] = [Key::required("freq"), Key::required("interval"), Key::required("anchor"), Key::required("ends"), EXT];
const ENDS: [Key; 3] = [Key::required("kind"), Key::optional("value"), EXT];
const RULE: [Key; 6] = [Key::required("template"), Key::required("schedule"), Key::required("paused"), Key::required("seed"), Key::optional("author"), EXT];

fn side(value: &Value) -> Read<Side> {
    let [exact, items, ext] = object(value, &SIDE)?;
    Ok(Side { exact: boolean(present(exact)?)?, entries: shares(present(items)?)?, ext: ext_of(ext)? })
}

fn side_value(side: &Side) -> Read<Value> {
    Ok(entries(vec![
        ("exact", Some(Value::Bool(side.exact))),
        ("entries", Some(shares_value(&side.entries)?)),
        ("ext", ext_value(&side.ext)?),
    ]))
}

fn ends(value: &Value) -> Read<(Ends, Vec<ExtEntry>)> {
    let [kind, end, ext] = object(value, &ENDS)?;
    let ends = match (one_of(present(kind)?, &["never", "on", "after"])?, end) {
        ("never", None) => Ends::Never,
        ("on", Some(end)) => Ends::On(date(end)?),
        ("after", Some(end)) => Ends::After(u32_of(end, OCCURRENCES)?),
        ("never", Some(_)) => return Err(Malformed::UnknownKey),
        _ => return Err(Malformed::MissingKey),
    };
    Ok((ends, ext_of(ext)?))
}

fn ends_value(ends: Ends, ext: &[ExtEntry]) -> Read<Value> {
    let (kind, value) = match ends {
        Ends::Never => ("never", None),
        Ends::On(day) => ("on", Some(text(&day.to_string()))),
        Ends::After(count) => ("after", Some(uint_value(count.into(), OCCURRENCES)?)),
    };
    Ok(entries(vec![("kind", Some(text(kind))), ("value", value), ("ext", ext_value(ext)?)]))
}

fn rule(value: &Value) -> Read<Rule> {
    let [template, schedule, paused, seed, author, ext] = object(value, &RULE)?;
    let [name, expense_type, category, amount_, payers, debtors, source_currency, source_amount, rate_, rate_ack, variable, template_ext] =
        object(present(template)?, &TEMPLATE)?;
    let [schedule_rule, next, schedule_ext] = object(present(schedule)?, &SCHEDULE)?;
    let [freq, interval, anchor, ends_, rule_ext] = object(present(schedule_rule)?, &SCHEDULE_RULE)?;
    let (ends_, ends_ext) = ends(present(ends_)?)?;
    let freq = one_of(present(freq)?, &FREQS.map(|(name, _)| name))?;
    Ok(Rule {
        template: Template {
            name: string(present(name)?)?.to_string(),
            expense_type: expense_type_of(present(expense_type)?)?,
            category: optional_text(category)?,
            amount: amount(present(amount_)?)?,
            payers: side(present(payers)?)?,
            debtors: side(present(debtors)?)?,
            source_currency: optional_text(source_currency)?,
            source_amount: source_amount.map(amount).transpose()?,
            rate: rate_.map(rate).transpose()?,
            rate_ack: rate_ack.map(rate).transpose()?,
            variable: boolean(present(variable)?)?,
            ext: ext_of(template_ext)?,
        },
        schedule: Schedule {
            freq: FREQS.iter().find(|(name, _)| *name == freq).expect("one of the frequencies").1,
            interval: u32_of(present(interval)?, INTERVALS)?,
            anchor: date(present(anchor)?)?,
            ends: ends_,
            next: u32_of(present(next)?, NEXTS)?,
            ext: ext_of(schedule_ext)?,
            rule_ext: ext_of(rule_ext)?,
            ends_ext,
        },
        paused: boolean(present(paused)?)?,
        seed: id(present(seed)?)?,
        author: author.map(id).transpose()?,
        ext: ext_of(ext)?,
    })
}

fn rule_value(rule: &Rule) -> Read<Value> {
    let template = &rule.template;
    let schedule = &rule.schedule;
    Ok(entries(vec![
        (
            "template",
            Some(entries(vec![
                ("name", Some(text(&template.name))),
                ("expenseType", Some(text(template.expense_type.as_str()))),
                ("category", optional_text_value(&template.category)),
                ("amount", Some(amount_value(template.amount)?)),
                ("payers", Some(side_value(&template.payers)?)),
                ("debtors", Some(side_value(&template.debtors)?)),
                ("sourceCurrency", optional_text_value(&template.source_currency)),
                ("sourceAmount", template.source_amount.map(amount_value).transpose()?),
                ("rate", template.rate.map(rate_value).transpose()?),
                ("rateAck", template.rate_ack.map(rate_value).transpose()?),
                ("variable", Some(Value::Bool(template.variable))),
                ("ext", ext_value(&template.ext)?),
            ])),
        ),
        (
            "schedule",
            Some(entries(vec![
                (
                    "rule",
                    Some(entries(vec![
                        ("freq", Some(text(FREQS.iter().find(|(_, freq)| *freq == schedule.freq).expect("every frequency").0))),
                        ("interval", Some(uint_value(schedule.interval.into(), INTERVALS)?)),
                        ("anchor", Some(text(&schedule.anchor.to_string()))),
                        ("ends", Some(ends_value(schedule.ends, &schedule.ends_ext)?)),
                        ("ext", ext_value(&schedule.rule_ext)?),
                    ])),
                ),
                ("next", Some(uint_value(schedule.next.into(), NEXTS)?)),
                ("ext", ext_value(&schedule.ext)?),
            ])),
        ),
        ("paused", Some(Value::Bool(rule.paused))),
        ("seed", Some(id_value(rule.seed)?)),
        ("author", rule.author.map(id_value).transpose()?),
        ("ext", ext_value(&rule.ext)?),
    ]))
}

pub fn read_rule(bytes: &[u8]) -> Result<Row<Rule>, Refused> {
    read_row(bytes, rule)
}

pub fn write_rule(row: &Row<Rule>) -> Result<String, Refused> {
    write_row(row, rule_value, read_rule)
}

/// SPEC §15.2.1, backlog 0.176 (d).
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct PaymentMethod {
    pub kind: String,
    pub value: String,
    pub label: Option<String>,
    pub ext: Vec<ExtEntry>,
}

/// A payment-method copy (SPEC §15.2.1, backlog 0.176 (d)): the shared methods, and the `rev` of
/// the account's `payment-methods` blob they were derived from. One group, never merged.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct PaymentCopy {
    pub methods: Vec<PaymentMethod>,
    pub source_rev: u64,
    pub ext: Vec<ExtEntry>,
}

/// The largest plaintext whose ciphertext fits `MAX_PAYMENT_METHODS_LENGTH` (SPEC §5.3), the v2
/// overhead being the server's (§15.1).
pub const PAYMENT_COPY_LARGEST: usize = shared::MAX_PAYMENT_METHODS_LENGTH / 4 * 3 - 16;

const PAYMENT_COPY: [Key; 3] = [Key::required("methods"), Key::required("sourceRev"), EXT];
const PAYMENT_METHOD: [Key; 4] = [Key::required("kind"), Key::required("value"), Key::optional("label"), EXT];

fn payment_copy(value: &Value) -> Read<PaymentCopy> {
    let [methods, source_rev, ext] = object(value, &PAYMENT_COPY)?;
    let methods = array(present(methods)?)?
        .iter()
        .map(|method| {
            let [kind, value, label, ext] = object(method, &PAYMENT_METHOD)?;
            Ok(PaymentMethod { kind: string(present(kind)?)?.to_string(), value: string(present(value)?)?.to_string(), label: optional_text(label)?, ext: ext_of(ext)? })
        })
        .collect::<Read<Vec<_>>>()?;
    Ok(PaymentCopy { methods, source_rev: uint(present(source_rev)?, SOURCE_REVS)?, ext: ext_of(ext)? })
}

fn payment_copy_value(copy: &PaymentCopy) -> Read<Value> {
    let methods = copy
        .methods
        .iter()
        .map(|method| {
            Ok(entries(vec![
                ("kind", Some(text(&method.kind))),
                ("value", Some(text(&method.value))),
                ("label", optional_text_value(&method.label)),
                ("ext", ext_value(&method.ext)?),
            ]))
        })
        .collect::<Read<Vec<_>>>()?;
    Ok(entries(vec![("methods", Some(Value::Array(methods))), ("sourceRev", Some(uint_value(copy.source_rev, SOURCE_REVS)?)), ("ext", ext_value(&copy.ext)?)]))
}

pub fn read_payment_copy(bytes: &[u8]) -> Result<Row<PaymentCopy>, Refused> {
    row_of(read_padded_within(bytes, PAYMENT_COPY_LARGEST)?, payment_copy)
}

pub fn write_payment_copy(row: &Row<PaymentCopy>) -> Result<String, Refused> {
    let value = row_value(row, payment_copy_value)?;
    checked_bytes(write_padded_within(&value, PAYMENT_COPY_LARGEST), read_payment_copy, row)
}

/// The copy to write from the account's `payment-methods` blob at `rev` `source_rev`: its shared
/// methods, the flag dropped, an empty label left out (backlog 37.45 (a)); with none shared, the
/// tombstone an unsharing writes over a live copy row (`over_live`), and nothing without one
/// (SPEC §15.8.2, backlog 0.166 (a)).
pub fn derive_payment_copy(account: &shared::PaymentMethods, source_rev: u64, over_live: bool) -> Option<Row<PaymentCopy>> {
    let methods: Vec<PaymentMethod> = account
        .methods
        .iter()
        .filter(|method| method.shared)
        .map(|method| PaymentMethod { kind: method.kind.clone(), value: method.value.clone(), label: method.label.clone().filter(|label| !label.is_empty()), ext: vec![] })
        .collect();
    if methods.is_empty() {
        return over_live.then(|| Row::Deleted(vec![]));
    }
    Some(Row::Live(PaymentCopy { methods, source_rev, ext: vec![] }))
}

/// The `sourceRev` a copy's write sends in clear for the server to check against the stored
/// `payment-methods` `rev`, the same as the sealed one; a tombstone's write sends none (SPEC
/// §15.2.1, backlog 0.176 (d)).
pub fn clear_source_rev(row: &Row<PaymentCopy>) -> Option<u64> {
    match row {
        Row::Live(copy) => Some(copy.source_rev),
        Row::Deleted(_) => None,
    }
}

/// The slots kept apart from the membership row, whose tombstone is not terminal (SPEC §15.2).
pub const MEMBERSHIP_SLOTS: [&str; 3] = ["claim-label", "payment-copy", "badge-copy"];

/// A device that holds a verified tombstone of a row, at `rev` `tombstone_rev` with version hash
/// `tombstone_hash`, reads as unreadable any version at a higher `rev` and any whose `parent` is
/// the tombstone (SPEC §15.2.1), but in [`MEMBERSHIP_SLOTS`], where a later version follows it and
/// counts by whose it is (backlog 0.151 (b), `v2_sig::membership_writer`).
pub fn after_tombstone(slot: &str, tombstone_rev: u64, tombstone_hash: &[u8; 32], served_rev: u64, served_parent: Option<&[u8; 32]>) -> Result<(), Refused> {
    if MEMBERSHIP_SLOTS.contains(&slot) {
        return Ok(());
    }
    if served_rev > tombstone_rev || served_parent == Some(tombstone_hash) {
        return Err(Refused::AfterTombstone);
    }
    Ok(())
}

/// The row a history entry describes: its slot and, but for the project, its entity id.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Described {
    Project,
    Participant(Uuid),
    Expense(Uuid),
    Rule(Uuid),
}

impl Described {
    pub fn groups(self) -> &'static [&'static str] {
        match self {
            Described::Project => &PROJECT_GROUPS,
            Described::Participant(_) => &PARTICIPANT_GROUPS,
            Described::Expense(_) => &EXPENSE_GROUPS,
            Described::Rule(_) => &RULE_GROUPS,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Action {
    Created,
    Updated(Vec<String>),
    Deleted,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Target {
    pub row: Described,
    pub rev: Option<u64>,
    pub ext: Vec<ExtEntry>,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct History {
    pub summary: String,
    pub actor: Option<Uuid>,
    pub action: Option<(Action, Target)>,
    pub at: u64,
    pub ext: Vec<ExtEntry>,
}

const HISTORY: [Key; 7] = [
    Key::required("summary"),
    Key::optional("actor"),
    Key::optional("action"),
    Key::optional("target"),
    Key::optional("changed"),
    Key::required("at"),
    EXT,
];
const TARGET: [Key; 4] = [Key::required("slot"), Key::optional("eid"), Key::optional("rev"), EXT];

fn target(value: &Value) -> Read<Target> {
    let [slot, eid, rev, ext] = object(value, &TARGET)?;
    let slot = one_of(present(slot)?, &["project", "participant", "expense", "rule"])?;
    let eid = eid.map(id).transpose()?;
    let row = match (slot, eid) {
        ("project", None) => Described::Project,
        ("participant", Some(eid)) => Described::Participant(eid),
        ("expense", Some(eid)) => Described::Expense(eid),
        ("rule", Some(eid)) => Described::Rule(eid),
        ("project", Some(_)) => return Err(Malformed::UnknownKey),
        _ => return Err(Malformed::MissingKey),
    };
    Ok(Target { row, rev: rev.map(|rev| uint(rev, TARGET_REVS)).transpose()?, ext: ext_of(ext)? })
}

fn target_value(target: &Target) -> Read<Value> {
    let (slot, eid) = match target.row {
        Described::Project => ("project", None),
        Described::Participant(eid) => ("participant", Some(eid)),
        Described::Expense(eid) => ("expense", Some(eid)),
        Described::Rule(eid) => ("rule", Some(eid)),
    };
    Ok(entries(vec![
        ("slot", Some(text(slot))),
        ("eid", eid.map(id_value).transpose()?),
        ("rev", target.rev.map(|rev| uint_value(rev, TARGET_REVS)).transpose()?),
        ("ext", ext_value(&target.ext)?),
    ]))
}

fn changed(value: &Value, groups: &[&str]) -> Read<Vec<String>> {
    let names = filled_list(value)?.iter().map(|name| string(name).map(str::to_string)).collect::<Read<Vec<_>>>()?;
    let positions = names.iter().map(|name| groups.iter().position(|group| group == name).ok_or(Malformed::Form)).collect::<Read<Vec<_>>>()?;
    strictly_ascending(&positions, |position| *position)?;
    Ok(names)
}

pub fn read_history(bytes: &[u8]) -> Result<History, Refused> {
    let value = read_padded(bytes)?;
    let [summary, actor, action, target_, changed_, at, ext] = object(&value, &HISTORY)?;
    let action = match (action, target_) {
        (Some(action), Some(target_)) => {
            let target_ = target(target_)?;
            let action = match (one_of(action, &["created", "updated", "deleted"])?, changed_) {
                ("updated", Some(names)) => Action::Updated(changed(names, target_.row.groups())?),
                ("created", None) => Action::Created,
                ("deleted", None) => Action::Deleted,
                ("updated", None) => return Err(Malformed::MissingKey.into()),
                _ => return Err(Malformed::UnknownKey.into()),
            };
            Some((action, target_))
        }
        (None, None) if changed_.is_none() => None,
        (None, None) => return Err(Malformed::UnknownKey.into()),
        _ => return Err(Malformed::MissingKey.into()),
    };
    Ok(History {
        summary: string(present(summary)?)?.to_string(),
        actor: actor.map(id).transpose()?,
        action,
        at: uint(present(at)?, TIMES)?,
        ext: ext_of(ext)?,
    })
}

impl History {
    /// A history entry has no groups: its top-level `ext` and its `target`'s reach the whole entry.
    pub fn effect(&self, understood: impl Fn(u16) -> bool) -> Effect {
        let target = self.action.iter().flat_map(|(_, target)| target.ext.iter().cloned()).collect::<Vec<_>>();
        group_effect(&self.ext, &target, understood)
    }
}

pub fn write_history(history: &History) -> Result<String, Refused> {
    let value = || -> Read<Value> {
        let (action, target_, changed_) = match &history.action {
            Some((action, target_)) => {
                let (name, changed_) = match action {
                    Action::Created => ("created", None),
                    Action::Updated(names) => ("updated", Some(Value::Array(names.iter().map(|name| text(name)).collect()))),
                    Action::Deleted => ("deleted", None),
                };
                (Some(text(name)), Some(target_value(target_)?), changed_)
            }
            None => (None, None, None),
        };
        Ok(entries(vec![
            ("summary", Some(text(&history.summary))),
            ("actor", history.actor.map(id_value).transpose()?),
            ("action", action),
            ("target", target_),
            ("changed", changed_),
            ("at", Some(uint_value(history.at, TIMES)?)),
            ("ext", ext_value(&history.ext)?),
        ]))
    };
    checked_write(value(), read_history, history)
}

/// A member entry's sealed part (`roster-sealed`, SPEC §15.2.1, §15.8.3).
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct RosterSealed {
    pub salt: [u8; 32],
    pub name: String,
    /// `pcert` and `pcertSig`, exactly for an account member.
    pub pcert: Option<(Vec<u8>, Vec<u8>)>,
    /// `rpk` and `generation`, exactly when the entry's `c_P` is not empty.
    pub rpk: Option<(Vec<u8>, u32)>,
    pub ext: Vec<ExtEntry>,
}

/// What the clear member entry says of its sealed part: whose it is and its `c_P`.
#[derive(Clone, Copy)]
pub struct Entry<'a> {
    pub project: Uuid,
    pub account_member: bool,
    pub c_p: Option<&'a [u8; 32]>,
}

const ROSTER_SEALED: [Key; 7] = [
    Key::required("salt"),
    Key::required("name"),
    Key::optional("pcert"),
    Key::optional("pcertSig"),
    Key::optional("rpk"),
    Key::optional("generation"),
    EXT,
];
const GENERATIONS: std::ops::RangeInclusive<u64> = 0..=u32::MAX as u64;

fn both<A, B>(a: Option<A>, b: Option<B>) -> Read<Option<(A, B)>> {
    match (a, b) {
        (Some(a), Some(b)) => Ok(Some((a, b))),
        (None, None) => Ok(None),
        _ => Err(Malformed::MissingKey),
    }
}

pub fn read_roster_sealed(bytes: &[u8], entry: Entry) -> Result<RosterSealed, Refused> {
    let value = read_padded(bytes)?;
    let [salt, name, pcert, pcert_sig, rpk, generation, ext] = object(&value, &ROSTER_SEALED)?;
    let pcert = both(pcert.map(|v| b64url(v, None)).transpose()?, pcert_sig.map(|v| b64url(v, Some(SIGNATURE_LENGTH))).transpose()?)?;
    let rpk = both(rpk.map(|v| b64url(v, Some(PUBLIC_KEY_LENGTH))).transpose()?, generation.map(|v| u32_of(v, GENERATIONS)).transpose()?)?;
    if pcert.is_some() != entry.account_member || rpk.is_some() != entry.c_p.is_some() || pcert.as_ref().is_some_and(|(pcert, _)| pcert.is_empty()) {
        return Err(Malformed::Form.into());
    }
    if let (Some((rpk, _)), Some(c_p)) = (&rpk, entry.c_p) {
        if &shared::recovery_sign::commitment(entry.project, rpk) != c_p {
            return Err(Refused::Commitment);
        }
    }
    Ok(RosterSealed { salt: bytes32(present(salt)?)?, name: string(present(name)?)?.to_string(), pcert, rpk, ext: ext_of(ext)? })
}

pub fn write_roster_sealed(sealed: &RosterSealed, entry: Entry) -> Result<String, Refused> {
    let value = ext_value(&sealed.ext).map(|ext| {
        entries(vec![
            ("salt", Some(b64url_value(&sealed.salt))),
            ("name", Some(text(&sealed.name))),
            ("pcert", sealed.pcert.as_ref().map(|(pcert, _)| b64url_value(pcert))),
            ("pcertSig", sealed.pcert.as_ref().map(|(_, sig)| b64url_value(sig))),
            ("rpk", sealed.rpk.as_ref().map(|(rpk, _)| b64url_value(rpk))),
            ("generation", sealed.rpk.as_ref().map(|(_, generation)| Value::Int((*generation).into()))),
            ("ext", ext),
        ])
    });
    checked_write(value, |bytes| read_roster_sealed(bytes, entry), sealed)
}

/// `sealed` of the clear member entry: the hash of the padded plaintext (SPEC §15.8.3).
pub fn sealed_hash(padded: &[u8]) -> [u8; 32] {
    Sha256::new().chain_update(b"counted/v2/roster-sealed-hash").chain_update(field(padded)).finalize().into()
}

/// The project identity key's seed (SPEC §15.8.1).
pub fn project_identity_seed(master_key: &[u8; 32], project: Uuid) -> [u8; 32] {
    let mut seed = [0u8; 32];
    Hkdf::<Sha256>::new(Some(b"counted/v2/project-identity"), master_key)
        .expand(&field(project.as_bytes()), &mut seed)
        .expect("32 bytes is a valid HKDF-SHA256 length");
    seed
}

/// `pcert` of SPEC §15.8.1, the bytes the account identity key signs under `project-identity`.
pub fn pcert(project: Uuid, account: Uuid, project_identity_key: &[u8], account_identity_key: &[u8], ext: &[ExtEntry]) -> Result<Vec<u8>, Malformed> {
    Ok([
        field(b"counted/v2/project-identity-cert"),
        field(project.as_bytes()),
        field(account.as_bytes()),
        field(project_identity_key),
        field(account_identity_key),
        field(&ext_bytes(ext)?),
    ]
    .concat())
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Current {
    pub generation: u32,
    pub rpk: Vec<u8>,
    pub verifier_hash: [u8; 32],
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Pending {
    pub rpk: Vec<u8>,
    pub verifier_hash: [u8; 32],
}

/// The account's recovery record (`recovery-record`, SPEC §15.2.1).
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct RecoveryRecord {
    pub current: Option<Current>,
    pub pending: Option<Pending>,
    pub replaced_identity_keys: Vec<Vec<u8>>,
    pub replaced_rpks: Vec<Vec<u8>>,
    pub signature: Vec<u8>,
    pub ext: Vec<ExtEntry>,
}

const RECOVERY_RECORD: [Key; 6] = [
    Key::optional("current"),
    Key::optional("pending"),
    Key::required("replacedIdentityKeys"),
    Key::required("replacedRpks"),
    Key::required("signature"),
    EXT,
];
const CURRENT: [Key; 3] = [Key::required("generation"), Key::required("rpk"), Key::required("verifierHash")];
const PENDING: [Key; 2] = [Key::required("rpk"), Key::required("verifierHash")];
pub const RECOVERY_STATE_CONTEXT: &[u8] = b"recovery-state";

/// `verifier_hash` over the account's `recovery_verifier` (SPEC §15.2.1, §7.5).
pub fn verifier_hash(recovery_verifier: &[u8]) -> [u8; 32] {
    Sha256::digest([field(b"counted/v2/recovery-verifier"), field(recovery_verifier)].concat()).into()
}

/// S, the bytes the account identity key signs under `recovery-state`.
pub fn recovery_state(account: Uuid, record: &RecoveryRecord) -> Result<Vec<u8>, Malformed> {
    let current = record
        .current
        .as_ref()
        .map(|current| [&current.generation.to_be_bytes()[..], &current.rpk, &current.verifier_hash].concat())
        .unwrap_or_default();
    let pending = record.pending.as_ref().map(|pending| [&pending.rpk[..], &pending.verifier_hash].concat()).unwrap_or_default();
    Ok([
        field(b"counted/v2/recovery-state"),
        field(account.as_bytes()),
        field(&current),
        field(&pending),
        field(&record.replaced_identity_keys.concat()),
        field(&record.replaced_rpks.concat()),
        field(&ext_bytes(&record.ext)?),
    ]
    .concat())
}

fn keys(value: &Value) -> Read<Vec<Vec<u8>>> {
    let keys = array(value)?.iter().map(|key| b64url(key, Some(PUBLIC_KEY_LENGTH))).collect::<Read<Vec<_>>>()?;
    strictly_ascending(&keys, |key| key.clone())?;
    Ok(keys)
}

fn record(value: &Value) -> Read<RecoveryRecord> {
    let [current, pending, replaced_identity_keys, replaced_rpks, signature, ext] = object(value, &RECOVERY_RECORD)?;
    let current = current
        .map(|current| {
            let [generation, rpk, verifier] = object(current, &CURRENT)?;
            Ok(Current {
                generation: u32_of(present(generation)?, GENERATIONS)?,
                rpk: b64url(present(rpk)?, Some(PUBLIC_KEY_LENGTH))?,
                verifier_hash: bytes32(present(verifier)?)?,
            })
        })
        .transpose()?;
    let pending = pending
        .map(|pending| {
            let [rpk, verifier] = object(pending, &PENDING)?;
            Ok(Pending { rpk: b64url(present(rpk)?, Some(PUBLIC_KEY_LENGTH))?, verifier_hash: bytes32(present(verifier)?)? })
        })
        .transpose()?;
    Ok(RecoveryRecord {
        current,
        pending,
        replaced_identity_keys: keys(present(replaced_identity_keys)?)?,
        replaced_rpks: keys(present(replaced_rpks)?)?,
        signature: b64url(present(signature)?, Some(SIGNATURE_LENGTH))?,
        ext: ext_of(ext)?,
    })
}

/// Reads the record and verifies its signature under the account identity key the device pinned,
/// or on first sight the one served: a record that does not verify counts no `rpk`.
pub fn read_recovery_record(bytes: &[u8], account: Uuid, identity_key: &VerifyingKey) -> Result<RecoveryRecord, Refused> {
    let record = record(&read_padded(bytes)?)?;
    let signature = Signature::from_bytes(&record.signature).ok_or(Refused::Signature)?;
    if !identity_key.verify(RECOVERY_STATE_CONTEXT, &recovery_state(account, &record)?, &signature) {
        return Err(Refused::Signature);
    }
    Ok(record)
}

pub fn write_recovery_record(record: &RecoveryRecord, account: Uuid, identity_key: &VerifyingKey) -> Result<String, Refused> {
    let keys_value = |keys: &[Vec<u8>]| Value::Array(keys.iter().map(|key| b64url_value(key)).collect());
    let value = ext_value(&record.ext).map(|ext| {
        entries(vec![
            (
                "current",
                record.current.as_ref().map(|current| {
                    entries(vec![
                        ("generation", Some(Value::Int(current.generation.into()))),
                        ("rpk", Some(b64url_value(&current.rpk))),
                        ("verifierHash", Some(b64url_value(&current.verifier_hash))),
                    ])
                }),
            ),
            (
                "pending",
                record.pending.as_ref().map(|pending| {
                    entries(vec![("rpk", Some(b64url_value(&pending.rpk))), ("verifierHash", Some(b64url_value(&pending.verifier_hash)))])
                }),
            ),
            ("replacedIdentityKeys", Some(keys_value(&record.replaced_identity_keys))),
            ("replacedRpks", Some(keys_value(&record.replaced_rpks))),
            ("signature", Some(b64url_value(&record.signature))),
            ("ext", ext),
        ])
    });
    checked_write(value, |bytes| read_recovery_record(bytes, account, identity_key), record)
}

/// One install's entry of the own-device list (`device-list`, SPEC §15.2.1).
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct DeviceEntry {
    pub id: Uuid,
    pub key: Vec<u8>,
    pub label: String,
    pub added: Date,
    pub certs: Vec<[u8; 32]>,
    pub signature: Vec<u8>,
    pub ext: Vec<ExtEntry>,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct DeviceList {
    pub devices: Vec<DeviceEntry>,
    pub ext: Vec<ExtEntry>,
}

const DEVICE_LIST: [Key; 2] = [Key::required("devices"), EXT];
const DEVICE: [Key; 7] = [
    Key::required("id"),
    Key::required("key"),
    Key::required("label"),
    Key::required("added"),
    Key::required("certs"),
    Key::required("signature"),
    EXT,
];
pub const MAX_LABEL_BYTES: usize = 64;
pub const DEVICE_LIST_CONTEXT: &[u8] = b"device-list";

/// The bytes an install's list key signs for its entry, under `device-list`.
pub fn device_entry_message(account: Uuid, entry: &DeviceEntry) -> Result<Vec<u8>, Malformed> {
    Ok([
        field(b"counted/v2/device-list-entry"),
        field(account.as_bytes()),
        field(entry.id.as_bytes()),
        field(&entry.key),
        field(entry.label.as_bytes()),
        field(entry.added.to_string().as_bytes()),
        field(&entry.certs.concat()),
        field(&ext_bytes(&entry.ext)?),
    ]
    .concat())
}

/// Whether an entry counts: its signature verifies under its own `key`. One that does not counts
/// none of its hashes, label or date, and stays in the list for its install to rewrite.
pub fn device_entry_counts(account: Uuid, entry: &DeviceEntry) -> bool {
    let (Some(key), Some(signature)) = (VerifyingKey::from_bytes(&entry.key), Signature::from_bytes(&entry.signature)) else {
        return false;
    };
    device_entry_message(account, entry).is_ok_and(|message| key.verify(DEVICE_LIST_CONTEXT, &message, &signature))
}

fn device(value: &Value) -> Read<DeviceEntry> {
    let [entry_id, key, label, added, certs, signature, ext] = object(value, &DEVICE)?;
    let label = string(present(label)?)?.to_string();
    if label.len() > MAX_LABEL_BYTES {
        return Err(Malformed::Range);
    }
    let certs = array(present(certs)?)?.iter().map(bytes32).collect::<Read<Vec<_>>>()?;
    strictly_ascending(&certs, |cert| *cert)?;
    Ok(DeviceEntry {
        id: id(present(entry_id)?)?,
        key: b64url(present(key)?, Some(PUBLIC_KEY_LENGTH))?,
        label,
        added: date(present(added)?)?,
        certs,
        signature: b64url(present(signature)?, Some(SIGNATURE_LENGTH))?,
        ext: ext_of(ext)?,
    })
}

pub fn read_device_list(bytes: &[u8]) -> Result<DeviceList, Refused> {
    let value = read_padded(bytes)?;
    let [devices, ext] = object(&value, &DEVICE_LIST)?;
    let devices = array(present(devices)?)?.iter().map(device).collect::<Read<Vec<_>>>()?;
    strictly_ascending(&devices, |device| *device.id.as_bytes())?;
    Ok(DeviceList { devices, ext: ext_of(ext)? })
}

pub fn write_device_list(list: &DeviceList) -> Result<String, Refused> {
    let device_value = |entry: &DeviceEntry| -> Read<Value> {
        Ok(entries(vec![
            ("id", Some(id_value(entry.id)?)),
            ("key", Some(b64url_value(&entry.key))),
            ("label", Some(text(&entry.label))),
            ("added", Some(text(&entry.added.to_string()))),
            ("certs", Some(Value::Array(entry.certs.iter().map(|cert| b64url_value(cert)).collect()))),
            ("signature", Some(b64url_value(&entry.signature))),
            ("ext", ext_value(&entry.ext)?),
        ]))
    };
    let value = || -> Read<Value> {
        let devices = list.devices.iter().map(device_value).collect::<Read<Vec<_>>>()?;
        Ok(entries(vec![("devices", Some(Value::Array(devices))), ("ext", ext_value(&list.ext)?)]))
    };
    checked_write(value(), read_device_list, list)
}

#[cfg(test)]
#[path = "v2_shapes_tests.rs"]
mod tests;
