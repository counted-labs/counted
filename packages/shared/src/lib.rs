pub mod account_keys;
pub mod api;
pub mod balances;
pub mod claim_tag;
pub mod composite_sig;
pub mod recovery_sign;
pub mod reminder_handle;
pub mod emoji;
pub mod entity;
pub mod merge;
// The settlement before the 2026-10 rewrite, kept until no store serves it: a group on mixed
// versions must see the same transfers (docs/plans/rust-correctness.md §2.4).
#[cfg(test)]
mod balances_v1;
#[cfg(test)]
mod time_golden;
pub mod errors;
pub mod time;
pub mod view_models;

pub use errors::{EMAIL_NOT_VERIFIED, PROJECT_NOT_FOUND};

#[cfg(feature = "server")]
use sqlx::FromRow;
use std::collections::HashMap;
use std::fmt;

use crate::time::{Date, DateTime};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub fn round_currency(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// Every consistency comparison goes through this, so the validator quantises exactly as
/// `distribute` does - otherwise a split the form produced could fail the validation that follows.
/// Saturating: a tampered payload can decrypt to NaN or inf, which must not panic.
pub fn to_cents(amount: f64) -> i64 {
    (amount * 100.0).round() as i64
}

/// True when a side adds up to the total, to the cent. Quantised before summing, not after: a
/// float sum of a hundred 0.01 rows drifts, a sum of a hundred `1i64` cannot. Checked: release
/// builds wrap on overflow, and two saturated cents could wrap back onto the total.
pub fn sums_to_total(total: f64, amounts: impl IntoIterator<Item = f64>) -> bool {
    amounts.into_iter().try_fold(0i64, |sum, amount| sum.checked_add(to_cents(amount)))
        == Some(to_cents(total))
}

/// Above any real ledger, even in rials or dong, and 100 cents of it stay exact in an `f64`
/// (2^53 is about 9e15).
pub const MAX_AMOUNT: f64 = 1e12;

/// Every amount entering the app goes through this: the form, and every decrypted payload, which
/// any key holder can write.
pub fn is_valid_amount(amount: f64) -> bool {
    amount.is_finite() && amount.abs() <= MAX_AMOUNT
}

pub struct Currency {
    pub code: &'static str,
    pub name: &'static str,
}

/// Every active ISO 4217 currency, which is the whole currency picker.
///
/// EUR first (the base and the default), then sorted by code, so the `<select>` needs no sorting
/// of its own. Funds codes (BOV, CHE, CHW, CLF, COU, MXV, USN, UYI, UYW), precious metals, XDR and
/// the test codes are left out: nobody pays a restaurant in them. Names are English on purpose -
/// they are near-universal, and 150 keys in seven locales is not worth the bytes.
///
/// The InforEuro table quotes ~152 codes and covers all but KPW, SVC and ZWG (quoted as the
/// non-ISO `ZIG`); those three simply ask for a rate by hand.
pub const CURRENCIES: &[Currency] = &[
    Currency { code: "EUR", name: "Euro" },
    Currency { code: "AED", name: "UAE Dirham" },
    Currency { code: "AFN", name: "Afghan Afghani" },
    Currency { code: "ALL", name: "Albanian Lek" },
    Currency { code: "AMD", name: "Armenian Dram" },
    Currency { code: "AOA", name: "Angolan Kwanza" },
    Currency { code: "ARS", name: "Argentine Peso" },
    Currency { code: "AUD", name: "Australian Dollar" },
    Currency { code: "AWG", name: "Aruban Florin" },
    Currency { code: "AZN", name: "Azerbaijani Manat" },
    Currency { code: "BAM", name: "Bosnia and Herzegovina Convertible Mark" },
    Currency { code: "BBD", name: "Barbadian Dollar" },
    Currency { code: "BDT", name: "Bangladeshi Taka" },
    Currency { code: "BHD", name: "Bahraini Dinar" },
    Currency { code: "BIF", name: "Burundian Franc" },
    Currency { code: "BMD", name: "Bermudian Dollar" },
    Currency { code: "BND", name: "Brunei Dollar" },
    Currency { code: "BOB", name: "Bolivian Boliviano" },
    Currency { code: "BRL", name: "Brazilian Real" },
    Currency { code: "BSD", name: "Bahamian Dollar" },
    Currency { code: "BTN", name: "Bhutanese Ngultrum" },
    Currency { code: "BWP", name: "Botswana Pula" },
    Currency { code: "BYN", name: "Belarusian Ruble" },
    Currency { code: "BZD", name: "Belize Dollar" },
    Currency { code: "CAD", name: "Canadian Dollar" },
    Currency { code: "CDF", name: "Congolese Franc" },
    Currency { code: "CHF", name: "Swiss Franc" },
    Currency { code: "CLP", name: "Chilean Peso" },
    Currency { code: "CNY", name: "Chinese Yuan" },
    Currency { code: "COP", name: "Colombian Peso" },
    Currency { code: "CRC", name: "Costa Rican Colón" },
    Currency { code: "CUP", name: "Cuban Peso" },
    Currency { code: "CVE", name: "Cape Verdean Escudo" },
    Currency { code: "CZK", name: "Czech Koruna" },
    Currency { code: "DJF", name: "Djiboutian Franc" },
    Currency { code: "DKK", name: "Danish Krone" },
    Currency { code: "DOP", name: "Dominican Peso" },
    Currency { code: "DZD", name: "Algerian Dinar" },
    Currency { code: "EGP", name: "Egyptian Pound" },
    Currency { code: "ERN", name: "Eritrean Nakfa" },
    Currency { code: "ETB", name: "Ethiopian Birr" },
    Currency { code: "FJD", name: "Fijian Dollar" },
    Currency { code: "FKP", name: "Falkland Islands Pound" },
    Currency { code: "GBP", name: "Pound Sterling" },
    Currency { code: "GEL", name: "Georgian Lari" },
    Currency { code: "GHS", name: "Ghanaian Cedi" },
    Currency { code: "GIP", name: "Gibraltar Pound" },
    Currency { code: "GMD", name: "Gambian Dalasi" },
    Currency { code: "GNF", name: "Guinean Franc" },
    Currency { code: "GTQ", name: "Guatemalan Quetzal" },
    Currency { code: "GYD", name: "Guyanese Dollar" },
    Currency { code: "HKD", name: "Hong Kong Dollar" },
    Currency { code: "HNL", name: "Honduran Lempira" },
    Currency { code: "HTG", name: "Haitian Gourde" },
    Currency { code: "HUF", name: "Hungarian Forint" },
    Currency { code: "IDR", name: "Indonesian Rupiah" },
    Currency { code: "ILS", name: "Israeli New Shekel" },
    Currency { code: "INR", name: "Indian Rupee" },
    Currency { code: "IQD", name: "Iraqi Dinar" },
    Currency { code: "IRR", name: "Iranian Rial" },
    Currency { code: "ISK", name: "Icelandic Króna" },
    Currency { code: "JMD", name: "Jamaican Dollar" },
    Currency { code: "JOD", name: "Jordanian Dinar" },
    Currency { code: "JPY", name: "Japanese Yen" },
    Currency { code: "KES", name: "Kenyan Shilling" },
    Currency { code: "KGS", name: "Kyrgyzstani Som" },
    Currency { code: "KHR", name: "Cambodian Riel" },
    Currency { code: "KMF", name: "Comorian Franc" },
    Currency { code: "KPW", name: "North Korean Won" },
    Currency { code: "KRW", name: "South Korean Won" },
    Currency { code: "KWD", name: "Kuwaiti Dinar" },
    Currency { code: "KYD", name: "Cayman Islands Dollar" },
    Currency { code: "KZT", name: "Kazakhstani Tenge" },
    Currency { code: "LAK", name: "Lao Kip" },
    Currency { code: "LBP", name: "Lebanese Pound" },
    Currency { code: "LKR", name: "Sri Lankan Rupee" },
    Currency { code: "LRD", name: "Liberian Dollar" },
    Currency { code: "LSL", name: "Lesotho Loti" },
    Currency { code: "LYD", name: "Libyan Dinar" },
    Currency { code: "MAD", name: "Moroccan Dirham" },
    Currency { code: "MDL", name: "Moldovan Leu" },
    Currency { code: "MGA", name: "Malagasy Ariary" },
    Currency { code: "MKD", name: "Macedonian Denar" },
    Currency { code: "MMK", name: "Myanmar Kyat" },
    Currency { code: "MNT", name: "Mongolian Tögrög" },
    Currency { code: "MOP", name: "Macanese Pataca" },
    Currency { code: "MRU", name: "Mauritanian Ouguiya" },
    Currency { code: "MUR", name: "Mauritian Rupee" },
    Currency { code: "MVR", name: "Maldivian Rufiyaa" },
    Currency { code: "MWK", name: "Malawian Kwacha" },
    Currency { code: "MXN", name: "Mexican Peso" },
    Currency { code: "MYR", name: "Malaysian Ringgit" },
    Currency { code: "MZN", name: "Mozambican Metical" },
    Currency { code: "NAD", name: "Namibian Dollar" },
    Currency { code: "NGN", name: "Nigerian Naira" },
    Currency { code: "NIO", name: "Nicaraguan Córdoba" },
    Currency { code: "NOK", name: "Norwegian Krone" },
    Currency { code: "NPR", name: "Nepalese Rupee" },
    Currency { code: "NZD", name: "New Zealand Dollar" },
    Currency { code: "OMR", name: "Omani Rial" },
    Currency { code: "PAB", name: "Panamanian Balboa" },
    Currency { code: "PEN", name: "Peruvian Sol" },
    Currency { code: "PGK", name: "Papua New Guinean Kina" },
    Currency { code: "PHP", name: "Philippine Peso" },
    Currency { code: "PKR", name: "Pakistani Rupee" },
    Currency { code: "PLN", name: "Polish Złoty" },
    Currency { code: "PYG", name: "Paraguayan Guaraní" },
    Currency { code: "QAR", name: "Qatari Riyal" },
    Currency { code: "RON", name: "Romanian Leu" },
    Currency { code: "RSD", name: "Serbian Dinar" },
    Currency { code: "RUB", name: "Russian Ruble" },
    Currency { code: "RWF", name: "Rwandan Franc" },
    Currency { code: "SAR", name: "Saudi Riyal" },
    Currency { code: "SBD", name: "Solomon Islands Dollar" },
    Currency { code: "SCR", name: "Seychellois Rupee" },
    Currency { code: "SDG", name: "Sudanese Pound" },
    Currency { code: "SEK", name: "Swedish Krona" },
    Currency { code: "SGD", name: "Singapore Dollar" },
    Currency { code: "SHP", name: "Saint Helena Pound" },
    Currency { code: "SLE", name: "Sierra Leonean Leone" },
    Currency { code: "SOS", name: "Somali Shilling" },
    Currency { code: "SRD", name: "Surinamese Dollar" },
    Currency { code: "SSP", name: "South Sudanese Pound" },
    Currency { code: "STN", name: "São Tomé and Príncipe Dobra" },
    Currency { code: "SVC", name: "Salvadoran Colón" },
    Currency { code: "SYP", name: "Syrian Pound" },
    Currency { code: "SZL", name: "Swazi Lilangeni" },
    Currency { code: "THB", name: "Thai Baht" },
    Currency { code: "TJS", name: "Tajikistani Somoni" },
    Currency { code: "TMT", name: "Turkmenistani Manat" },
    Currency { code: "TND", name: "Tunisian Dinar" },
    Currency { code: "TOP", name: "Tongan Paʻanga" },
    Currency { code: "TRY", name: "Turkish Lira" },
    Currency { code: "TTD", name: "Trinidad and Tobago Dollar" },
    Currency { code: "TWD", name: "New Taiwan Dollar" },
    Currency { code: "TZS", name: "Tanzanian Shilling" },
    Currency { code: "UAH", name: "Ukrainian Hryvnia" },
    Currency { code: "UGX", name: "Ugandan Shilling" },
    Currency { code: "USD", name: "US Dollar" },
    Currency { code: "UYU", name: "Uruguayan Peso" },
    Currency { code: "UZS", name: "Uzbekistani Som" },
    Currency { code: "VES", name: "Venezuelan Bolívar" },
    Currency { code: "VND", name: "Vietnamese Dong" },
    Currency { code: "VUV", name: "Vanuatu Vatu" },
    Currency { code: "WST", name: "Samoan Tala" },
    Currency { code: "XAF", name: "Central African CFA Franc" },
    Currency { code: "XCD", name: "East Caribbean Dollar" },
    Currency { code: "XCG", name: "Caribbean Guilder" },
    Currency { code: "XOF", name: "West African CFA Franc" },
    Currency { code: "XPF", name: "CFP Franc" },
    Currency { code: "YER", name: "Yemeni Rial" },
    Currency { code: "ZAR", name: "South African Rand" },
    Currency { code: "ZMW", name: "Zambian Kwacha" },
    Currency { code: "ZWG", name: "Zimbabwe Gold" },
];

/// The largest exchange rate anyone can enter by hand.
///
/// Not a real-world ceiling (the widest ECB pair is ~4 orders of magnitude) but an overflow guard:
/// `amount * rate` must stay finite, and a rate this size already means a typo.
pub const MAX_EXCHANGE_RATE: f64 = 1e9;

/// Converts a source-currency amount into the project currency.
///
/// `rate` is units of project currency per one unit of source currency, so
/// `amount_project = amount_source * rate`.
///
/// **Called once, on the expense total - never per share.** The converted total is what
/// `distribute` then splits into cents, which is what keeps `sum(payers) == total == sum(debtors)`
/// exact. Converting each share separately and rounding each one is precisely where the drift that
/// `sums_to_total` would reject comes from.
pub fn convert_to_project(source_amount: f64, rate: f64) -> f64 {
    round_currency(source_amount * rate)
}

/// True when a rate is usable: finite, positive, and small enough that `amount * rate` cannot
/// overflow to infinity. Applies to a hand-typed rate and to one parsed off the ECB feed alike.
pub fn is_valid_rate(rate: f64) -> bool {
    rate.is_finite() && rate > 0.0 && rate <= MAX_EXCHANGE_RATE
}

/// The rate to get from `from` into `to`, given an InforEuro table of units-per-EUR.
///
/// Everything is quoted against EUR, so any other pair is a quotient of two of its rates.
/// `None` when either currency is absent or the result is not a usable rate.
pub fn cross_rate(rates: &HashMap<String, f64>, from: &str, to: &str) -> Option<f64> {
    let from_rate = *rates.get(from)?;
    let to_rate = *rates.get(to)?;
    if !is_valid_rate(from_rate) || !is_valid_rate(to_rate) {
        return None;
    }
    let rate = to_rate / from_rate;
    is_valid_rate(rate).then_some(rate)
}

/// The European Commission's InforEuro monthly table, as served by `GET /api/v1/fx/rates`.
///
/// `day` is the first day of the month the rates are valid for - InforEuro fixes one rate per
/// currency per calendar month - and the client shows that month next to the rate.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FxRates {
    pub day: String,
    pub base: String,
    pub rates: HashMap<String, f64>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Default)]
pub struct EncryptedPair {
    pub ct: String,
    pub iv: String,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "server", derive(sqlx::Type))]
#[cfg_attr(feature = "server", sqlx(type_name = "project_status", rename_all = "lowercase"))]
pub enum ProjectStatus {
    Ongoing,
    Closed,
    Archived,
}

// Plaintext payloads: serialised to JSON, then encrypted as a single blob.

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct HistoryPayload {
    pub summary: String,
    /// Replaces `project_history.actor_user_id` - see docs/plans/participant-links-encryption.md.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor_user_id: Option<i32>,
    /// Replace the `action`, `entity` and `entity_id` columns, read first with the columns as
    /// fallback (audit 2026-10-19 L5, phase B). `entity_id` is `None` on a creation: the id is the
    /// server's to assign.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<HistoryAction>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity: Option<HistoryEntity>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entity_id: Option<i32>,
    /// Keys this build does not know, `eid` and `slot` among them (SPEC 15.9.2 W5).
    #[serde(flatten)]
    pub extra: Unknown,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProjectPayload {
    pub name: String,
    pub currency: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Replaces `projects.status`; `None` means the column still holds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<ProjectStatus>,
    /// Fields written by a newer build, kept so that an edit made here does not erase them.
    #[serde(flatten)]
    pub extra: Unknown,
}

pub type Unknown = serde_json::Map<String, serde_json::Value>;

const BUDGETS_CUSTOM: &str = "budgetsCustom";
const BUDGET_TOTAL: &str = "budgetTotal";
const MONTH_START: &str = "monthStart";
const ROLLOVER_FROM: &str = "rolloverFrom";

/// SPEC 15.9.6: the project counts a gain against whoever received the money. Read from 3.4.1,
/// written by the build after it.
pub const GAINS_DEBIT_RECEIVER: &str = "gainsDebitReceiver";

/// The value a project is created with from the build that writes the key: its gains have counted
/// against whoever received them since its first row. The writer puts `true` in an older one.
pub const GAIN_RULE_AT_CREATION: &str = "created";

/// Backlog 25.18: the secret claim tags are derived under (`claim_tag`), `b64url` of 32 bytes.
pub const CLAIM_TAG_SECRET: &str = "claimTagSecret";

const DEFAULT_SHARES_PREFIX: &str = "defaultShares:";

pub const DEFAULT_SHARES_RANGE: std::ops::RangeInclusive<u32> = 1..=99;

pub fn default_shares_key(row: i32) -> String {
    format!("{DEFAULT_SHARES_PREFIX}{row}")
}

/// The participant row a `defaultShares:<row>` key names.
pub fn default_shares_row(key: &str) -> Option<i32> {
    let row = key.strip_prefix(DEFAULT_SHARES_PREFIX)?.parse().ok()?;
    (default_shares_key(row) == key).then_some(row)
}

pub fn default_shares_count(value: Option<&serde_json::Value>) -> u32 {
    value
        .and_then(serde_json::Value::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .filter(|n| DEFAULT_SHARES_RANGE.contains(n))
        .unwrap_or(1)
}

impl ProjectPayload {
    /// A new project, ongoing, under the gain rule from its first row, with its own claim tag secret.
    pub fn new_project(name: String, currency: String, description: Option<String>) -> Self {
        let mut extra = Unknown::new();
        extra.insert(GAINS_DEBIT_RECEIVER.into(), GAIN_RULE_AT_CREATION.into());
        let mut payload = ProjectPayload { name, currency, description, status: Some(ProjectStatus::Ongoing), extra };
        payload.take_claim_tag_secret(None);
        payload
    }

    /// The writer's change: `true` where the key is missing or `null`. False when there was nothing
    /// to write.
    pub fn take_gain_rule(&mut self) -> bool {
        if self.gains_debit_receiver() {
            return false;
        }
        self.extra.insert(GAINS_DEBIT_RECEIVER.into(), serde_json::Value::Bool(true));
        true
    }

    /// The secret the project's claim tags are derived under. A value that is not 32 bytes in
    /// canonical `b64url` reads as none.
    pub fn claim_tag_secret(&self) -> Option<[u8; claim_tag::SECRET_LENGTH]> {
        use base64::Engine as _;
        let text = self.extra.get(CLAIM_TAG_SECRET)?.as_str()?;
        base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(text).ok()?.try_into().ok()
    }

    /// Where the payload holds no readable secret, the one this device pinned for the project key,
    /// else a fresh one (participant-tag.md §2.5). False when there was nothing to write.
    pub fn take_claim_tag_secret(&mut self, pinned: Option<[u8; claim_tag::SECRET_LENGTH]>) -> bool {
        use base64::Engine as _;
        if self.claim_tag_secret().is_some() {
            return false;
        }
        let secret = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(pinned.unwrap_or_else(claim_tag::new_secret));
        self.extra.insert(CLAIM_TAG_SECRET.into(), secret.into());
        true
    }

    /// The project held gains counted the old way before the rule came: anything but the creation
    /// value, a missing key included.
    pub fn predates_gain_rule(&self) -> bool {
        self.extra.get(GAINS_DEBIT_RECEIVER).and_then(serde_json::Value::as_str) != Some(GAIN_RULE_AT_CREATION)
    }

    /// Any value counts, `false` included, so a member can clear the rule only by removing the key
    /// and a garbled value never fails the decrypt.
    pub fn gains_debit_receiver(&self) -> bool {
        self.extra.get(GAINS_DEBIT_RECEIVER).is_some_and(|v| !v.is_null())
    }

    /// The account's own "Mes dépenses" project. Read from `extra` until the build that creates
    /// one makes `kind` a field: a string, so a kind added later never fails the decrypt.
    pub fn is_personal(&self) -> bool {
        self.extra.get("kind").and_then(serde_json::Value::as_str) == Some("personal")
    }

    /// The personal project's monthly budgets. A blob this build cannot read counts as none.
    pub fn budgets(&self) -> Budgets {
        self.extra.get("budgets").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default()
    }

    /// Shown in place of the initial. One a member wrote that fails the check reads as none.
    pub fn emoji(&self) -> Option<String> {
        self.extra
            .get("emoji")
            .and_then(serde_json::Value::as_str)
            .filter(|e| emoji::is_allowed_emoji(e))
            .map(str::to_string)
    }

    pub fn set_emoji(&mut self, value: Option<&str>) {
        match value.filter(|e| emoji::is_allowed_emoji(e)) {
            Some(e) => {
                self.extra.insert("emoji".into(), serde_json::Value::String(e.to_string()));
            }
            None => {
                self.extra.remove("emoji");
            }
        }
    }

    /// Ceilings on the project's own categories, by id. Kept apart from `budgets`: 3.2.7 and 3.2.8
    /// rebuild `budgets.monthly` from the built-in categories alone and would erase them.
    pub fn budgets_custom(&self) -> std::collections::BTreeMap<String, f64> {
        let Some(serde_json::Value::Object(map)) = self.extra.get(BUDGETS_CUSTOM) else { return Default::default() };
        map.iter()
            .filter_map(|(id, v)| Some((id.clone(), v.as_f64().filter(|v| v.is_finite() && *v > 0.0)?)))
            .collect()
    }

    /// Writes the ceilings of the ids in `shown` from `typed`; every other id stays as stored.
    pub fn merge_budgets_custom(&mut self, shown: &[String], typed: &std::collections::BTreeMap<String, f64>) {
        let mut map = match self.extra.remove(BUDGETS_CUSTOM) {
            Some(serde_json::Value::Object(map)) => map,
            _ => serde_json::Map::new(),
        };
        for id in shown {
            map.remove(id);
            if let Some(v) = typed.get(id).copied().and_then(serde_json::Number::from_f64) {
                map.insert(id.clone(), serde_json::Value::Number(v));
            }
        }
        if !map.is_empty() {
            self.extra.insert(BUDGETS_CUSTOM.into(), serde_json::Value::Object(map));
        }
    }

    /// The share count a new expense starts participant `row` at (backlog 16.23). Any member can
    /// write the payload, so anything but a whole number in [`DEFAULT_SHARES_RANGE`] reads as 1.
    pub fn default_shares(&self, row: i32) -> u32 {
        default_shares_count(self.extra.get(&default_shares_key(row)))
    }

    /// Every participant whose count is not 1, by row.
    pub fn default_shares_map(&self) -> std::collections::BTreeMap<i32, u32> {
        self.extra
            .iter()
            .filter_map(|(key, value)| Some((default_shares_row(key)?, default_shares_count(Some(value)))))
            .filter(|(_, count)| *count != 1)
            .collect()
    }

    /// A count of 1, or one out of range, is written as no key.
    pub fn set_default_shares(&mut self, row: i32, count: u32) {
        let key = default_shares_key(row);
        if count != 1 && DEFAULT_SHARES_RANGE.contains(&count) {
            self.extra.insert(key, serde_json::Value::from(count));
        } else {
            self.extra.remove(&key);
        }
    }

    /// The dated budgets for the whole month, oldest first. Any member can write the payload: an
    /// entry that is not a month with a finite amount of 0 or more is left out, and of two for one
    /// month the first stored.
    pub fn budget_totals(&self) -> Vec<DatedBudget> {
        let Some(serde_json::Value::Array(items)) = self.extra.get(BUDGET_TOTAL) else { return Vec::new() };
        let mut totals: Vec<DatedBudget> = items
            .iter()
            .filter_map(|v| serde_json::from_value::<DatedBudget>(v.clone()).ok())
            .filter(|b| is_month_key(&b.from) && b.amount.is_finite() && b.amount >= 0.0)
            .collect();
        totals.sort_by(|a, b| a.from.cmp(&b.from));
        totals.dedup_by(|later, earlier| later.from == earlier.from);
        totals
    }

    /// From `month` on, `amount`, `None` for no budget; the months before keep theirs.
    pub fn set_budget_total(&mut self, month: Date, amount: Option<f64>) {
        let from = month_key(month);
        let mut totals: Vec<DatedBudget> = self.budget_totals().into_iter().filter(|b| b.from < from).collect();
        let amount = amount.filter(|a| a.is_finite() && *a > 0.0).unwrap_or(0.0);
        if amount > 0.0 || totals.last().is_some_and(|b| b.amount > 0.0) {
            totals.push(DatedBudget { from, amount });
        }
        match serde_json::to_value(&totals) {
            Ok(value) if !totals.is_empty() => {
                self.extra.insert(BUDGET_TOTAL.into(), value);
            }
            _ => {
                self.extra.remove(BUDGET_TOTAL);
            }
        }
    }

    /// The day the personal project's month starts on (plan personal-tracker-next.md B5), 1 unless
    /// a whole day from 1 to 31 is stored; a day past a month's length is its last.
    pub fn month_start(&self) -> u32 {
        self.extra.get(MONTH_START).and_then(serde_json::Value::as_u64).filter(|d| (1..=31).contains(d)).map_or(1, |d| d as u32)
    }

    /// 1, or a day out of range, is written as no key.
    pub fn set_month_start(&mut self, day: u32) {
        if (2..=31).contains(&day) {
            self.extra.insert(MONTH_START.into(), serde_json::Value::from(day));
        } else {
            self.extra.remove(MONTH_START);
        }
    }

    /// F5: the month "Reporter le reste" was switched on, `None` while it is off.
    pub fn rollover_from(&self) -> Option<Date> {
        let key = self.extra.get(ROLLOVER_FROM)?.as_str().filter(|s| is_month_key(s))?;
        Date::parse_ymd(&format!("{key}-01"))
    }

    /// Off removes the key, so switching it on again starts a new carry.
    pub fn set_rollover_from(&mut self, month: Option<Date>) {
        match month {
            Some(month) => {
                self.extra.insert(ROLLOVER_FROM.into(), serde_json::Value::from(month_key(month)));
            }
            None => {
                self.extra.remove(ROLLOVER_FROM);
            }
        }
    }

    /// The alert stays while a budget for the month exists, with no ceiling left.
    pub fn set_budgets(&mut self, budgets: &Budgets) {
        let any_total = self.budget_totals().iter().any(|b| b.amount > 0.0);
        match serde_json::to_value(budgets) {
            Ok(value) if !budgets.monthly.is_empty() || (budgets.alert && any_total) => {
                self.extra.insert("budgets".into(), value);
            }
            _ => {
                self.extra.remove("budgets");
            }
        }
    }
}

/// One budget for the whole month from a month on (plan personal-tracker-next.md B3), so a past
/// month keeps the budget it had. Beside `budgets`, not in it: `Budgets` keeps no field it does not
/// know, so an older build saving its ceilings would drop one put inside. An amount of 0 ends the
/// budget before it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct DatedBudget {
    /// `YYYY-MM`.
    pub from: String,
    pub amount: f64,
}

/// The budget `totals` (as [`ProjectPayload::budget_totals`] reads them) set for `month`.
pub fn budget_total_in(totals: &[DatedBudget], month: Date) -> Option<f64> {
    let key = month_key(month);
    totals.iter().rfind(|b| b.from <= key).map(|b| b.amount).filter(|a| *a > 0.0)
}

fn month_key(month: Date) -> String {
    format!("{:04}-{:02}", month.year(), month.month())
}

fn is_month_key(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 7 && b[4] == b'-' && b[..4].iter().chain(&b[5..]).all(u8::is_ascii_digit) && matches!(s[5..].parse::<u32>(), Ok(1..=12))
}

/// A ceiling per chart category, on my share of the month: personal expenses plus counted groups,
/// in the personal project's currency.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Budgets {
    #[serde(default)]
    pub monthly: std::collections::BTreeMap<String, f64>,
    /// Warn on this device once a category reaches 80 %.
    #[serde(default)]
    pub alert: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UserPayload {
    pub name: String,
    /// Participants are never deleted once the server cannot see their payments: a removed one
    /// leaves the pickers and keeps its name on past expenses.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub removed: bool,
    /// Keys this build does not know, `eid` and `slot` among them (SPEC 15.9.2 W5).
    #[serde(flatten)]
    pub extra: Unknown,
}

/// One payer's or debtor's part of an expense, inside its payload. Replaces a `payments` row,
/// whose `user_id` was in clear.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseShare {
    pub user_id: i32,
    pub amount: f64,
    pub is_debt: bool,
    /// Kept by an edit for the same participant on the same side (`entity::keep_share_extras`).
    #[serde(flatten)]
    pub extra: Unknown,
}

/// `amount` is **always** in the project's currency, whatever currency the expense was entered in.
///
/// That is what makes multi-currency additive: every reader - `balances.rs`, the charts, the export,
/// `payments_are_inconsistent` - keeps comparing one currency and needs no change, and a client
/// built before this feature ignores the three `source_*`/`rate` fields and still shows the right
/// number. The conversion happens once, at write time, on the total (see [`convert_to_project`]).
///
/// The three are `Option` + `default` together: all absent means the expense was entered in the
/// project currency and no conversion took place.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExpensePayload {
    pub name: String,
    pub amount: f64,
    pub expense_type: String,
    pub date: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    /// The currency the amount was typed in, when it differs from the project's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_currency: Option<String>,
    /// The amount as typed, before conversion. Display and audit only - never summed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_amount: Option<f64>,
    /// Units of project currency per one unit of `source_currency`, frozen at write time so the
    /// expense keeps the rate it was booked at rather than drifting with the market.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rate: Option<f64>,
    /// The recurring rule this occurrence was materialized from. Inside the ciphertext, so the
    /// server cannot link an expense to its rule.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recurring_id: Option<Uuid>,
    /// Added with the previous occurrence's amount, awaiting the real figure.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub estimate: bool,
    /// Replaces `expenses.author_id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_id: Option<i32>,
    /// Replaces the `payments` rows. `Some` is the format of
    /// docs/plans/participant-links-encryption.md; `None` means the rows still hold them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shares: Option<Vec<ExpenseShare>>,
    #[serde(flatten)]
    pub extra: Unknown,
}

/// Pads serialised JSON with trailing spaces, which every JSON parser skips, to the next power of
/// two from 256 bytes. XChaCha20 keeps `len(ct) == len(plaintext)`, so without it a payload's length
/// would tell the server how many shares it holds.
pub fn pad_json(mut json: String) -> String {
    let target = json.len().max(256).next_power_of_two();
    json.push_str(&" ".repeat(target - json.len()));
    json
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PaymentPayload {
    pub amount: f64,
    pub is_debt: bool,
}

/// Everything the project page reads, in one request.
///
/// `expenses`/`payments` are withheld (`None` together) when the caller's `data_version` already
/// matches. `project`/`users` are always sent - they are `Option` only so a rollback to a server
/// that predates the merge still deserialises. Why the two halves differ:
/// `docs/plans/expenses-tab-performance.md` §5.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSync {
    pub data_version: i64,
    #[serde(default)]
    pub project: Option<ProjectDto>,
    #[serde(default)]
    pub users: Option<Vec<User>>,
    pub expenses: Option<Vec<Expense>>,
    pub payments: Option<Vec<Payment>>,
    /// Always sent, like `users`: a rule's cursor and the expenses it produced come from the same
    /// snapshot.
    #[serde(default)]
    pub recurring: Option<Vec<RecurringExpense>>,
    /// The server's UTC date: the one clock every member's materialization is measured against.
    #[serde(default)]
    pub server_date: Option<Date>,
    /// The same clock as an instant, which each member reads in their own time zone for the day a
    /// rule is due on. Clients before it keep the UTC date.
    #[serde(default)]
    pub server_time: Option<DateTime>,
    /// Set, with nothing else, for a project whose key changed since the token this device sent
    /// (D17): the device switches through a box or its escrow, or shows the project as lost.
    /// Clients before it find no `project` and skip the entry.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotated: Option<Uuid>,
    /// The claims held by tag, which the device joins to `users` under the project's secret
    /// (backlog 25.18 §1); a claim held by `user_id` alone shows on its `User` only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claims: Option<Vec<ProjectClaim>>,
    /// `projects.claim_secret_hash` (backlog 25.30), what the payload's `claimTagSecret` is checked against.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_secret_hash: Option<claim_tag::Bytes32>,
    /// The reminder handle key's id while reminders without an account are on: a device whose
    /// handle names another asks again (anonymous-reminders.md §3.1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reminder_handle_kid: Option<u8>,
    /// The project's manifest (SPEC 15.8.2 "The read on the wire", backlog 0.568), present exactly
    /// when the server stores one; with it exactly one of `list` and `delta`, each element the b64
    /// of one entry. Kept as served: the reader decodes and checks them (`manifest_read`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub manifest: Option<ServedManifest>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delta: Option<Vec<String>>,
}

/// A manifest's values as served, with no project id: the reader builds its bytes from them and
/// the id it asked for (SPEC 15.8.2). `root`, `ext` and `mac` are canonical b64.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ServedManifest {
    pub e: u64,
    pub s: u64,
    pub mepoch: u64,
    pub count: u64,
    pub root: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ext: Option<String>,
    pub mac: String,
}

/// One link of the chain served with a carried row (SPEC 15.8.2 "The chain served with a carried
/// row"): the s whose `k_entry` MACed `entry`, the canonical b64 of an entry's stored bytes.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct ServedLink {
    pub s: i64,
    pub entry: String,
}

/// One claim of [`ProjectSync::claims`], keyed by its tag, and who wrote the tag. The claim label,
/// payment copy and badge copy stay on the participant's `User` while `user_id` is written beside
/// the tag (until backlog 25.18 S6; backlog 0.153 moves them to rows of their own).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectClaim {
    pub claim_tag: claim_tag::Bytes32,
    pub claim_tag_by: claim_tag::ClaimTagBy,
    #[serde(default)]
    pub admin: bool,
}

/// Sent by a client with nothing cached - no real version can be negative, so it never matches.
pub const NO_CACHED_VERSION: i64 = -1;

/// Ceiling on the participants of one project, and on the payers or debtors of one expense. Lives
/// here so the expense and user controllers cannot drift apart on it.
pub const MAX_PARTICIPANTS: usize = 100;

/// Ceiling on one expense, rule or history payload's ciphertext, in bytes. A full roster of shares
/// pads to 8 KiB; the rest is room for long names and descriptions.
pub const MAX_PAYLOAD_LENGTH: usize = 65536;

/// Ceiling on the account display name's ciphertext, in bytes. The name is padded (audit 2026-10-19
/// L4): 128 characters escape to at most 768 bytes of JSON, so 1024 plus the 16-byte tag.
pub const MAX_DISPLAY_NAME_LENGTH: usize = 1024 + 16;

/// XChaCha20-Poly1305's nonce, the `iv` of every `EncryptedPair` a client writes.
pub const NONCE_LENGTH: usize = 24;

/// Worst case, from `ui::payment_methods`: 20 methods x ((40 kind + 140 value + 60 label) chars x
/// 4 bytes for UTF-8 + ~48 bytes of JSON syntax incl. `"shared":true`) ~= 20,200 bytes, +16 for
/// the Poly1305 tag, x 4/3 for base64 ~= 27,000. Control characters are rejected client-side
/// precisely so JSON escaping cannot inflate that further. 32768 leaves headroom without turning
/// the row into free storage. The same cap bounds every per-project copy, which is a subset.
pub const MAX_PAYMENT_METHODS_LENGTH: usize = 32768;

/// Ceiling on the encrypted `Preferences` blob's `ct` and `iv`, in base64 characters. Here so the
/// client pads up to it and no further.
pub const MAX_PREFERENCES_LENGTH: usize = 4096;

/// Ceiling on the sealed friend-pin record's `ct` and `iv`, in base64 characters. An entry is about
/// 160 bytes of JSON, so this holds some 4,500 friends pinned or removed, against the 300 requests
/// an account may have out.
pub const MAX_FRIEND_PINS_LENGTH: usize = 1 << 20;

/// How a format v2 pair starts (mirror/SPEC.md §15.1).
pub const V2_MARKER: &str = "v2:";

/// The most a v2 `ct` is longer than the v1 `ct` of the same plaintext, in base64 characters: the
/// marker, and the 32-byte key commitment (§15.8), which is 40 or 44 characters after its plaintext.
pub const V2_CT_OVERHEAD: usize = V2_MARKER.len() + 44;

/// Whether a blob the client pads up to `cap` base64 characters fits it. A v2 pair gets
/// `V2_CT_OVERHEAD` more, so that a plaintext which fits as v1 still fits once converted.
pub fn fits_padding_cap(pair: &EncryptedPair, cap: usize) -> bool {
    let room = if pair.ct.starts_with(V2_MARKER) { cap + V2_CT_OVERHEAD } else { cap };
    pair.ct.len() <= room && pair.iv.len() <= cap
}

/// Ceiling on how many projects one account may hold, and so on how many ids a client may ask
/// about in one batch. A membership row keeps a project alive and there is no way for the real
/// members to evict a stranger, so this bounds how much of other people's data one account can pin.
/// Mitigation, not a fix: registration is open, so the hold can be spread across accounts.
pub const MAX_ACCOUNT_PROJECTS: i64 = 500;

/// An expense with the payment rows written for it - the write's own rows, all belonging to
/// `expense`. Returned by create and edit so the client patches locally instead of refetching
/// ~2 MB for a one-row change.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseWithPayments {
    pub expense: Expense,
    pub payments: Vec<Payment>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: Uuid,
    pub email: String,
    pub display_name: EncryptedPair,
    pub created_at: DateTime,
    pub email_verified: bool,
    pub kdf_salt: Vec<u8>,
    pub kdf_version: i16,
    /// `Preferences`, encrypted with the account key. `None` for an account that has never saved
    /// any - the server stores and returns it without ever being able to read it.
    pub preferences: Option<EncryptedPair>,
    /// `PaymentMethods`, encrypted with the account key. `None` for an account that has never saved
    /// any. Bank details the server holds and cannot read, same contract as `preferences`.
    pub payment_methods: Option<EncryptedPair>,
    /// The account's X25519 public key - what a friend boxes a project key to. `None` until a
    /// build that generates one has logged in. `default` so an older cached `Account` still loads.
    #[serde(default)]
    pub public_key: Option<Vec<u8>>,
    /// The matching private key, encrypted with the account key. Same contract as `preferences`.
    #[serde(default)]
    pub private_key: Option<EncryptedPair>,
    /// How many times the account master key changed. At 0 the master key is the password-derived
    /// key itself (docs/plans/key-lifecycle.md §3).
    #[serde(default)]
    pub amk_epoch: i32,
    /// The master key under the password-derived key, typed with the account id and `amk_epoch`.
    /// `None` at epoch 0.
    #[serde(default)]
    pub amk_wrap: Option<EncryptedPair>,
    /// Every build older than [`KEY_LIFECYCLE_FROM`] is refused, so an account may leave epoch 0:
    /// password change, recovery key and key rotation are offered. Set by the server.
    #[serde(default)]
    pub key_lifecycle: bool,
    /// Always true: the server refuses to start below [`HYBRID_INVITATIONS_FROM`] and takes only the
    /// hybrid box. A 3.2.10 app picks its box from it, so it stays until the floor is above 3.2.10.
    #[serde(default)]
    pub hybrid_invitations: bool,
    /// ML-KEM-768 encapsulation key, the post-quantum half of the account's hybrid keypair. `None`
    /// until a build that makes one has started with the account's master key.
    #[serde(default)]
    pub kem_public_key: Option<Vec<u8>>,
    /// Its 64-byte seed, a typed wrap under the master key.
    #[serde(default)]
    pub kem_private_key: Option<EncryptedPair>,
    /// Whether a recovery key is in effect (docs/plans/key-lifecycle.md §6.1).
    #[serde(default)]
    pub has_recovery_key: bool,
    /// When a requested recovery-key replacement takes effect. Until then the current key works,
    /// and cancels it.
    #[serde(default)]
    pub recovery_pending_at: Option<DateTime>,
    /// The `amk-recovery` wrap of the key in effect, as stored, to the account's own session only,
    /// so that a typed key is checked by opening it (SPEC 15.2.1, backlog 0.70).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recovery_wrap: Option<EncryptedPair>,
    /// When a reset requested without the recovery key takes effect (plan §6.3).
    #[serde(default)]
    pub pending_reset_at: Option<DateTime>,
    /// How many resets retired this account's memberships. A device that sees it move pushes its
    /// projects back rather than forgetting them as left elsewhere.
    #[serde(default)]
    pub membership_epoch: i32,
    /// Security mails to the account's address still unsent once the outbox lease has passed
    /// (backlog 33.54), so its devices say what the mail would have.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub undelivered_notices: Vec<UndeliveredNotice>,
    /// The account identity key, its wrap and `keys_sig` (SPEC 15.8.1), once an F2a build wrote
    /// them. Left out when there are none, so an account no F2a build signed in to is served as
    /// before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity_key: Option<IdentityKey>,
    /// `MIN_APP_VERSION` has reached [`F2A_FROM`]: every build admitted shows the 128-bit friend
    /// code, so a device pins the F2a floor and shows it (SPEC 9.2, 15.10 "Floors"). Set by the
    /// server, left out while false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub f2a_floor: bool,
}

/// The account identity key as the server stores and serves it (SPEC 15.8.1, 9.2): its composite
/// public key, 1,984 bytes, the `identity-key` v2 pair of its seed under the master key, and
/// `keys_sig` over the account's X25519 and ML-KEM-768 keys, 3,373 bytes.
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct IdentityKey {
    pub identity_wrap: EncryptedPair,
    pub identity_public_key: Vec<u8>,
    pub keys_sig: Vec<u8>,
}

/// `PUT /auth/identity-key`: the first write, write-once (409 `IDENTITY_KEY_STORED` while one is
/// stored), `keys_sig` checked over the stored encryption keys (400 `SIGNATURE_INVALID`). Only F2a
/// builds send it, with the epoch the wrap's master key is at.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SetIdentityKey {
    #[serde(flatten)]
    pub key: IdentityKey,
    pub amk_epoch: i32,
    /// The account whose master key the blob is under: 409 `ACCOUNT_KEY_CHANGED` when the session
    /// names another, one another tab moved (backlog 0.1047). A build predating the field sends none
    /// and is checked on the epoch alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amk_account: Option<Uuid>,
}

/// `identityWrap`, `identityPublicKey` and `keysSig` on a request that moves the master key (SPEC
/// 15.2.1, 15.8.1, backlog 0.761): all three from an F2a build, none from an older one, which the
/// server refuses with 400 `CLIENT_OUTDATED` on an account with an identity key (backlog 0.602).
/// Left out when absent, so an older build's request reads and hashes as before.
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct IdentityKeyFields {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity_wrap: Option<EncryptedPair>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity_public_key: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keys_sig: Option<Vec<u8>>,
}

/// Some of the three identity fields but not all.
#[derive(Debug, PartialEq)]
pub struct PartialIdentityKey;

impl IdentityKeyFields {
    /// `Ok(None)` for none of the three.
    pub fn whole(&self) -> Result<Option<IdentityKey>, PartialIdentityKey> {
        match (&self.identity_wrap, &self.identity_public_key, &self.keys_sig) {
            (None, None, None) => Ok(None),
            (Some(wrap), Some(key), Some(sig)) => {
                Ok(Some(IdentityKey { identity_wrap: wrap.clone(), identity_public_key: key.clone(), keys_sig: sig.clone() }))
            }
            _ => Err(PartialIdentityKey),
        }
    }
}

impl From<IdentityKey> for IdentityKeyFields {
    fn from(key: IdentityKey) -> Self {
        Self { identity_wrap: Some(key.identity_wrap), identity_public_key: Some(key.identity_public_key), keys_sig: Some(key.keys_sig) }
    }
}

/// `kind` is the notice's outbox kind without its `mail:` prefix, `at` when it happened.
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
pub struct UndeliveredNotice {
    pub kind: String,
    pub at: DateTime,
}

/// `PUT /auth/kem-key`. Write-once, like the X25519 keypair.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct KemKeypair {
    pub public_key: Vec<u8>,
    pub private_key: EncryptedPair,
    #[serde(default)]
    pub amk_epoch: Option<i32>,
    /// The account whose master key the blob is under: 409 `ACCOUNT_KEY_CHANGED` when the session
    /// names another, one another tab moved (backlog 0.1047). A build predating the field sends none
    /// and is checked on the epoch alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amk_account: Option<Uuid>,
}

/// ML-KEM-768 encapsulation key and ciphertext sizes (FIPS 203).
pub const KEM_PUBLIC_KEY_LENGTH: usize = 1184;
pub const KEM_CIPHERTEXT_LENGTH: usize = 1088;

/// SPEC 15.10.4 `box_key_hash`: the two public keys a box is sealed to, named for the server to
/// compare with the keys it serves.
pub fn box_key_hash(x25519: &[u8], kem: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let field = |x: &[u8]| [(x.len() as u32).to_be_bytes().as_slice(), x].concat();
    Sha256::new().chain_update(b"counted/v2/box-key-hash").chain_update(field(x25519)).chain_update(field(kem)).finalize().into()
}

/// A hybrid X25519 + ML-KEM-768 box (docs/plans/key-lifecycle.md §7).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HybridBox {
    pub ephemeral: Vec<u8>,
    pub kem_ct: Vec<u8>,
    pub nonce: Vec<u8>,
    pub ct: Vec<u8>,
}

/// A box holds one typed key of fixed-length fields, a few hundred bytes.
pub const MAX_HYBRID_BOX_CT_LENGTH: usize = 512;

impl HybridBox {
    pub fn well_formed(&self) -> bool {
        self.ephemeral.len() == 32
            && self.kem_ct.len() == KEM_CIPHERTEXT_LENGTH
            && self.nonce.len() == 24
            && (16..=MAX_HYBRID_BOX_CT_LENGTH).contains(&self.ct.len())
    }

    /// The box of a name as one fixed-length string of bytes, base64 on the wire
    /// (docs/plans/friend-names.md §3.3).
    pub fn pack(&self) -> Vec<u8> {
        [self.ephemeral.as_slice(), &self.kem_ct, &self.nonce, &self.ct].concat()
    }

    pub fn unpack(packed: &[u8]) -> Option<HybridBox> {
        if packed.len() != NAME_BOX_LENGTH {
            return None;
        }
        let (ephemeral, rest) = packed.split_at(32);
        let (kem_ct, rest) = rest.split_at(KEM_CIPHERTEXT_LENGTH);
        let (nonce, ct) = rest.split_at(24);
        Some(HybridBox { ephemeral: ephemeral.to_vec(), kem_ct: kem_ct.to_vec(), nonce: nonce.to_vec(), ct: ct.to_vec() })
    }
}

/// Every sealed name has one plaintext length, so its box says nothing of the name's.
pub const NAME_PLAINTEXT_LENGTH: usize = 384;
pub const NAME_BOX_LENGTH: usize = 32 + KEM_CIPHERTEXT_LENGTH + 24 + NAME_PLAINTEXT_LENGTH + 16;
/// Single-use keys an account leaves for the names of people it does not know yet.
pub const REQUEST_KEY_STOCK: usize = 5;
/// Rows one call about sent requests, received requests or friends' names may carry.
pub const MAX_NAME_BATCH: usize = 50;

/// One single-use public key pair, base64. As issued, nothing tells a real one from a decoy.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RequestKey {
    pub key_id: Uuid,
    pub x25519: String,
    pub kem: String,
}

/// `POST /friends/requests/keys`: one key for each of the caller's own sent requests.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TakeRequestKeys {
    pub request_ids: Vec<Uuid>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IssuedRequestKey {
    pub request_id: Uuid,
    #[serde(flatten)]
    pub key: RequestKey,
}

/// `PUT /friends/requests/names`: always answered alike, whatever became of each box.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SealedRequestName {
    pub request_id: Uuid,
    pub key_id: Uuid,
    #[serde(rename = "box")]
    pub sealed: String,
}

/// `POST /friends/requests/stock`. `keypair` is [`box_key_hash`] of the key pair they derive from:
/// a device behind a key change files nothing.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LeaveRequestKeys {
    pub keypair: String,
    pub stock: Vec<RequestKey>,
    pub bound: Vec<IssuedRequestKey>,
}

/// `PUT /friends/names`: the caller's name for each friend it is owed to. `name_iv` is the nonce of
/// the `Account.display_name` it was read from, so a device behind an edit writes nothing.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateFriendNames {
    pub name_iv: String,
    #[serde(default)]
    pub amk_epoch: Option<i32>,
    /// The account whose name it is: 409 `ACCOUNT_KEY_CHANGED` when the session
    /// names another (backlog 0.1047).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amk_account: Option<Uuid>,
    pub names: Vec<FriendName>,
}

/// `own_keys` and `friend_keys` are [`box_key_hash`] of the two pairs the box was sealed with.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FriendName {
    pub id: Uuid,
    #[serde(rename = "box")]
    pub sealed: String,
    pub own_keys: String,
    pub friend_keys: String,
}

/// `PUT /auth/display-name`, written only while `expected_iv` is the stored name's nonce.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDisplayName {
    pub display_name: EncryptedPair,
    pub expected_iv: String,
    #[serde(default)]
    pub amk_epoch: Option<i32>,
    /// The account whose master key the blob is under: 409 `ACCOUNT_KEY_CHANGED` when the session
    /// names another (backlog 0.1047).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amk_account: Option<Uuid>,
}

/// `POST /friends/in-projects`: where the caller's friends and the people asking it take part, one
/// entry per project its token opens.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectPeople {
    pub project_id: Uuid,
    pub people: Vec<ProjectPerson>,
}

/// A friend by `account_id`, or someone asking by `request_id`, never both.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectPerson {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_id: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_tag: Option<claim_tag::Bytes32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<Uuid>,
}

/// `PUT /auth/keypair`. Write-once: the server keeps the first keypair an account presents.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Keypair {
    pub public_key: Vec<u8>,
    pub private_key: EncryptedPair,
    /// The master-key epoch the private key was wrapped under. A missing value reads as 0.
    #[serde(default)]
    pub amk_epoch: Option<i32>,
    /// The account whose master key the blob is under: 409 `ACCOUNT_KEY_CHANGED` when the session
    /// names another, one another tab moved (backlog 0.1047). A build predating the field sends none
    /// and is checked on the epoch alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amk_account: Option<Uuid>,
}

/// The first build that reads the account master key and sends `amk_epoch` on every account-key
/// write. No account leaves epoch 0 before `MIN_APP_VERSION` reaches it.
pub const KEY_LIFECYCLE_FROM: &str = "3.2.9";

/// The first build that opens a hybrid invitation. None is written before `MIN_APP_VERSION`
/// reaches it, and no classical one after (docs/plans/security-fixes-2026-11-02.md §5).
pub const HYBRID_INVITATIONS_FROM: &str = "3.2.10";

/// The first build that reads the gain rule (SPEC 15.9.6). The build that writes it ships only once
/// `MIN_APP_VERSION` reaches it, so its server refuses to start below: no build that ignores the
/// key is admitted when the first one is written. An operator's guard, not a control a hostile
/// server is held to.
pub const GAIN_RULE_READ_FROM: &str = "3.4.1";

/// The first build that names `expected_rev` on every write and delete of a project row, a
/// participant or an expense (SPEC 15.9.3). A write without it is refused with `REV_REQUIRED` once
/// `MIN_APP_VERSION` reaches it.
pub const EXPECTED_REV_FROM: &str = "3.4.1";

/// The first build that names an entity id on every creation of a participant, an expense, a rule,
/// a history entry or a project, a queue entry an older build wrote included (SPEC 15.9.1). A
/// creation without one is refused with 400 `INVALID_PAYLOAD` once `MIN_APP_VERSION` reaches it.
pub const ENTITY_IDS_FROM: &str = "3.6.0";

/// The F2a build, the first that writes the account identity key (SPEC 15.8.1) and shows the
/// 128-bit friend code once it has pinned this floor (SPEC 9.2, backlog 0.564 (d)).
pub const F2A_FROM: &str = "3.9.0";

/// `POST /auth/account/delete`: the password's proof, as a login sends it, so a session alone (any
/// script on the origin, an unlocked device) cannot erase the account (security review 2026-11-02 L3).
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DeleteAccount {
    pub proof: Vec<u8>,
    /// The recovery key's auth, when a hold refused the deletion with `DELETION_HELD`: it lifts the
    /// hold only where it would cancel it (backlog 0.68, 0.94). `default` for older builds.
    #[serde(default)]
    pub recovery_auth: Option<Vec<u8>>,
    /// The interface language, one of [`UI_LANGS`]: picks the account mail's texts, kept
    /// beside the mail in `notices_owed` until it is sent (backlog 33.37).
    /// `default` so app builds predating the field still call; they read English.
    #[serde(default)]
    pub lang: Option<String>,
}

/// `PUT /auth/password` (docs/plans/key-lifecycle.md §4, §5). The proof is derived with the
/// unchanged `login_salt`; `amk_wrap` holds the master key under the new password-derived key, at
/// `expected_amk_epoch`, plus one when `rotation` is set.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ChangePassword {
    pub current_proof: Vec<u8>,
    pub new_proof: Vec<u8>,
    pub new_kdf_salt: Vec<u8>,
    pub amk_wrap: EncryptedPair,
    pub expected_amk_epoch: i32,
    /// Required at epoch 0: every account blob re-encrypted under a new random master key.
    #[serde(default)]
    pub rotation: Option<AccountRotation>,
    /// A compromise rotation's new recovery key: a replacement, effective 72 hours later, or at once
    /// from a session the server trusts under policy Y.
    #[serde(default)]
    pub recovery: Option<RecoverySetup>,
    /// The interface language, one of [`UI_LANGS`]: picks the account mail's texts, kept
    /// beside the mail in `notices_owed` until it is sent (backlog 33.37).
    /// `default` so app builds predating the field still call; they read English.
    #[serde(default)]
    pub lang: Option<String>,
}

/// Every account-key blob under a new master key. `escrow` and `friend_labels` must name exactly
/// the account's current rows; `wrap: None` marks one that did not open under the old key. What
/// the rotation supersedes is retired, never overwritten (plan §5).
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct AccountRotation {
    pub display_name: EncryptedPair,
    #[serde(default)]
    pub preferences: Option<EncryptedPair>,
    #[serde(default)]
    pub payment_methods: Option<EncryptedPair>,
    /// The private key re-wrapped, or a new one when `keypair` is set. `None` when it did not
    /// open: the account then has no keypair until the next sign-in seeds one.
    #[serde(default)]
    pub private_key: Option<EncryptedPair>,
    pub escrow: Vec<RotatedWrap>,
    pub friend_labels: Vec<RotatedWrap>,
    /// The ML-KEM seed re-wrapped, or a new one with `new_keypair`. `None` drops the ML-KEM key,
    /// which the next app start makes again.
    #[serde(default)]
    pub kem_private_key: Option<EncryptedPair>,
    /// A compromise rotation (plan §5): both halves of the keypair replaced. Friends see their code
    /// for this account change.
    #[serde(default)]
    pub new_keypair: Option<NewPublicKeys>,
    /// A compromise rotation from a build that drains its rotation boxes first (backlog 33.2): this
    /// account's directory entry for each project whose key the device holds, naming the new
    /// keypair, written in the same transaction. With it, the server deletes the boxes `drained`
    /// lists and refuses with `BOXES_PENDING` while any other is addressed to the account.
    #[serde(default)]
    pub member_keys: Option<Vec<ProjectMemberKey>>,
    #[serde(default)]
    pub drained: Vec<DrainedBox>,
    /// The friend-pin record resealed under the new master key. `None` clears it, as for a record
    /// that did not open or a build that predates it: the old one no longer opens either way.
    #[serde(default)]
    pub friend_pins: Option<EncryptedPair>,
    /// The identity key under the new master key: at epoch 0 the stored key, its wrap resealed; in a
    /// compromise rotation a new one, `keys_sig` over `new_keypair`.
    #[serde(flatten)]
    pub identity: IdentityKeyFields,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectMemberKey {
    pub project_id: Uuid,
    pub member_key: EncryptedPair,
}

/// A rotation box the device opened, or found it could not, before its keypair changed.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DrainedBox {
    pub project_id: Uuid,
    pub key_epoch: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct NewPublicKeys {
    pub public_key: Vec<u8>,
    pub kem_public_key: Vec<u8>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RotatedWrap {
    pub id: Uuid,
    #[serde(default)]
    pub wrap: Option<EncryptedPair>,
}

/// A recovery key's wrap of the master key and `SHA-256(recovery_auth)` (plan §6.1).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RecoverySetup {
    pub recovery_wrap: EncryptedPair,
    pub recovery_verifier: Vec<u8>,
}

/// `PUT /auth/recovery-key`. A first key takes effect at once; a replacement 72 hours later. At
/// epoch 0 the account first moves to a random master key: `rotation` and `amk_wrap` (under the
/// unchanged password) are then required.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SetRecoveryKey {
    pub current_proof: Vec<u8>,
    pub expected_amk_epoch: i32,
    pub setup: RecoverySetup,
    #[serde(default)]
    pub rotation: Option<AccountRotation>,
    #[serde(default)]
    pub amk_wrap: Option<EncryptedPair>,
    /// The interface language, one of [`UI_LANGS`]: picks the account mail's texts, kept
    /// beside the mail in `notices_owed` until it is sent (backlog 33.37).
    /// `default` so app builds predating the field still call; they read English.
    #[serde(default)]
    pub lang: Option<String>,
}

/// The auth secret derived from a recovery key: `HKDF-SHA256(key, salt = account id,
/// info = "counted-recovery-auth-v1")`. The server compares its SHA-256 with the stored verifier.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryAuth {
    pub recovery_auth: Vec<u8>,
}

pub const RECOVERY_AUTH_LENGTH: usize = 32;
pub const RESET_TOKEN_LENGTH: usize = 64;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ForgotPassword {
    pub email: String,
    /// The interface language, one of [`UI_LANGS`]: picks the account mail's texts, never stored.
    /// `default` so app builds predating the field still call; they read English.
    #[serde(default)]
    pub lang: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ResetToken {
    pub token: String,
}

/// What the holder of a reset link learns: they own the mailbox, so nothing here is news to them.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryStart {
    pub account_id: Uuid,
    pub login_salt: Vec<u8>,
    pub amk_epoch: i32,
    pub has_recovery_key: bool,
    pub pending_reset_at: Option<DateTime>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryWrapRequest {
    pub token: String,
    pub recovery_auth: Vec<u8>,
}

/// The recovery wrap and what checks the master key it opens: the private key and its public
/// half. `generation` is set when the key opens a retired generation (plan §5): recovering then
/// restores it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RecoveryWrap {
    pub recovery_wrap: EncryptedPair,
    pub generation: Option<i32>,
    pub public_key: Option<Vec<u8>>,
    pub private_key: Option<EncryptedPair>,
}

/// `POST /auth/recovery/complete`: a new password over the recovered master key, at
/// `expected_amk_epoch`, plus one when a retired generation is restored.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CompleteRecovery {
    pub token: String,
    pub recovery_auth: Vec<u8>,
    pub new_proof: Vec<u8>,
    pub new_kdf_salt: Vec<u8>,
    pub amk_wrap: EncryptedPair,
    pub expected_amk_epoch: i32,
    #[serde(default)]
    pub generation: Option<i32>,
    /// The interface language, one of [`UI_LANGS`]: picks the account mail's texts, kept
    /// beside the mail in `notices_owed` until it is sent (backlog 33.37).
    /// `default` so app builds predating the field still call; they read English.
    #[serde(default)]
    pub lang: Option<String>,
}

/// `POST /auth/reset/request`: a fresh account under a new master key, applied 72 hours later
/// (plan §6.3). `amk_wrap` is typed with the current epoch plus one.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RequestReset {
    pub token: String,
    pub new_proof: Vec<u8>,
    pub new_kdf_salt: Vec<u8>,
    pub amk_wrap: EncryptedPair,
    pub display_name: EncryptedPair,
    pub private_key: EncryptedPair,
    pub kem_private_key: EncryptedPair,
    pub keys: NewPublicKeys,
    /// The interface language, one of [`UI_LANGS`]: picks the account mail's texts, kept
    /// beside the mail in `notices_owed` until it is sent (backlog 33.37).
    /// `default` so app builds predating the field still call; they read English.
    #[serde(default)]
    pub lang: Option<String>,
    /// The `amk_epoch` `recovery_start` served, which `amk_wrap` is typed for plus one: any other
    /// is refused with 409 `ACCOUNT_KEY_CHANGED` (backlog 0.67). A build predating the field sends
    /// none and is queued at the epoch then current plus one, as before.
    #[serde(default)]
    pub expected_amk_epoch: Option<i32>,
    /// A fresh identity key under the new master key, `keys_sig` over `keys`, put in place with
    /// them when the reset runs.
    #[serde(flatten)]
    pub identity: IdentityKeyFields,
}

/// `POST /auth/reset/cancel`: the proof of the password, or the recovery key, in place when the
/// reset was requested, which must have been 72 hours old by then.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CancelReset {
    pub email: String,
    #[serde(default)]
    pub proof: Option<Vec<u8>>,
    #[serde(default)]
    pub recovery_auth: Option<Vec<u8>>,
    /// The interface language, one of [`UI_LANGS`]: picks the account mail's texts, kept
    /// beside the mail in `notices_owed` until it is sent (backlog 33.37).
    /// `default` so app builds predating the field still call; they read English.
    #[serde(default)]
    pub lang: Option<String>,
}

/// A retired generation's password proof, for what that generation holds.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RetiredProof {
    pub email: String,
    pub proof: Vec<u8>,
}

/// What a reset retired, served after its password's proof: enough to open its master key and
/// check it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RetiredGeneration {
    pub account_id: Uuid,
    pub generation: i32,
    pub amk_epoch: i32,
    pub current_amk_epoch: i32,
    pub kdf_salt: Vec<u8>,
    pub amk_wrap: Option<EncryptedPair>,
    pub display_name: EncryptedPair,
    pub public_key: Option<Vec<u8>>,
    pub private_key: Option<EncryptedPair>,
}

/// `POST /auth/reset/undo`: the retired generation becomes current again, its master key wrapped
/// under its own password at the current epoch plus one.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UndoReset {
    pub email: String,
    pub proof: Vec<u8>,
    pub generation: i32,
    pub amk_wrap: EncryptedPair,
    /// The interface language, one of [`UI_LANGS`]: picks the account mail's texts, kept
    /// beside the mail in `notices_owed` until it is sent (backlog 33.37).
    /// `default` so app builds predating the field still call; they read English.
    #[serde(default)]
    pub lang: Option<String>,
    /// The `current_amk_epoch` `retired_generation` served, which `amk_wrap` is typed for plus
    /// one: any other is refused with 409 `ACCOUNT_KEY_CHANGED` (backlog 0.79). A build predating
    /// the field sends none and is restored at the epoch then current plus one, as before.
    #[serde(default)]
    pub expected_amk_epoch: Option<i32>,
}

/// `GET /auth/rotation-set`: the account's escrow rows and friend labels as stored, which a
/// rotation must cover exactly.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RotationSet {
    pub escrow: Vec<RotatedWrap>,
    pub friend_labels: Vec<RotatedWrap>,
    /// The friend-pin record as stored, which a rotation reseals (mirror/SPEC.md §9.2).
    #[serde(default)]
    pub friend_pins: Option<EncryptedPair>,
}

pub const PUBLIC_KEY_LENGTH: usize = 32;

/// Ceiling on one account's outgoing friend requests (pending, accepted or rejected - the
/// requester cannot tell them apart) and on how many it may send in a day.
pub const MAX_FRIEND_REQUESTS: i64 = 300;
pub const MAX_FRIEND_REQUESTS_PER_DAY: i64 = 50;
/// Ceiling on the invitations waiting for one account, and on the ones one project has out.
pub const MAX_PENDING_PROJECT_INVITATIONS: i64 = 100;
pub const MAX_FRIEND_LABEL_LENGTH: usize = 1024;
/// Requests of the last 24 hours, this one included, up to which a sender's request may mail.
pub const MAX_INVITE_MAILS_PER_DAY: i64 = 10;

/// `POST /mail/unsubscribe`: the token of an invitation mail's link.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UnsubscribePayload {
    pub token: String,
}

/// `POST /friends/requests`. The address travels in clear for the `accounts` lookup and is stored
/// as a hash; `label` is what the requester calls this person, ciphertext under their account key.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct FriendRequestByEmail {
    pub email: String,
    pub label: EncryptedPair,
    /// The master-key epoch the blob was written under (docs/plans/key-lifecycle.md §3). A missing
    /// value reads as 0, so an older client is refused once the account has left epoch 0.
    #[serde(default)]
    pub amk_epoch: Option<i32>,
    /// The account whose master key the blob is under: 409 `ACCOUNT_KEY_CHANGED` when the session
    /// names another, one another tab moved (backlog 0.1047). A build predating the field sends none
    /// and is checked on the epoch alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amk_account: Option<Uuid>,
    /// Also mail the address an invitation (docs/plans/invite-emails.md). An older client sends
    /// nothing and nothing is mailed.
    #[serde(default)]
    pub send_mail: bool,
    /// The sender's interface language, one of [`UI_LANGS`]: picks the mail's texts and links.
    #[serde(default)]
    pub lang: Option<String>,
}

/// `POST /friends/requests/from-project`: the claimed participant `user_id` of a project the caller
/// holds. The server resolves the account; no account id crosses the wire.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct FriendRequestFromProject {
    pub project_id: Uuid,
    #[serde(default)]
    pub user_id: Option<i32>,
    /// The claimant's claim tag (backlog 25.18); with `user_id` the row must hold both.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_tag: Option<claim_tag::Bytes32>,
    pub label: EncryptedPair,
    /// The master-key epoch the blob was written under (docs/plans/key-lifecycle.md §3). A missing
    /// value reads as 0, so an older client is refused once the account has left epoch 0.
    #[serde(default)]
    pub amk_epoch: Option<i32>,
    /// The account whose master key the blob is under: 409 `ACCOUNT_KEY_CHANGED` when the session
    /// names another, one another tab moved (backlog 0.1047). A build predating the field sends none
    /// and is checked on the epoch alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amk_account: Option<Uuid>,
}

/// `GET /friends/in-project/{project_id}`: where the caller stands with one claimed participant.
/// A participant with none of these is left out of the list.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MemberFriendship {
    pub user_id: i32,
    /// The claimant's claim tag, where its row holds one (backlog 25.18).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_tag: Option<claim_tag::Bytes32>,
    pub status: FriendshipStatus,
    /// The request to accept, for `Incoming` only.
    pub request_id: Option<Uuid>,
    /// The friend's account, for `Friend` only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<Uuid>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum FriendshipStatus {
    Friend,
    Incoming,
    /// Asked from a project. A request by email never reads as sent here.
    Sent,
}

/// `POST /reminders` (backlog 14.6): rings the claimed participant `user_id` of a project the caller
/// holds. `payload` is sealed under the project key on the caller's device; the server stores it
/// unread and resolves the account, as for a friend request from a project.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SendReminder {
    pub project_id: Uuid,
    #[serde(default)]
    pub user_id: Option<i32>,
    /// The recipient's claim tag (backlog 25.18); with `user_id` the row must hold both.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_tag: Option<claim_tag::Bytes32>,
    pub payload: EncryptedPair,
    /// The recipient tag's handles, read at the press (docs/plans/anonymous-reminders.md §3.3).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub handles: Vec<SentHandle>,
    /// A sender without an account: its anonymous membership of the project.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member_id: Option<Uuid>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SentHandle {
    pub id: Uuid,
    /// Base64 of the handle the server issued.
    pub handle: String,
}

/// `POST /reminders/handle`: a handle for this device's push token, for one project and tag
/// (anonymous-reminders.md §3.1). Android: without `proof` the server sends the verification push,
/// paid by `pow`; with it, the handle comes back.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct IssueReminderHandle {
    pub project_id: Uuid,
    pub member_id: Uuid,
    pub claim_tag: claim_tag::Bytes32,
    pub row_id: Uuid,
    pub platform: PushPlatform,
    pub token: String,
    #[serde(default)]
    pub keys: Option<WebPushKeys>,
    #[serde(default)]
    pub proof: Option<String>,
    #[serde(default)]
    pub pow: Option<u64>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IssuedReminderHandle {
    /// `None` when the answer is the verification push.
    pub handle: Option<String>,
    pub kid: u8,
}

/// A handle row's id and the secret whose SHA-256 the server keeps: what replaces or deletes it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HandleRow {
    pub id: Uuid,
    pub secret: claim_tag::Bytes32,
}

/// `PUT /reminders/handle/slot`: one row of one project, `slot` sealed under the project key.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PutHandleSlot {
    pub project_id: Uuid,
    pub member_id: Uuid,
    pub claim_tag: claim_tag::Bytes32,
    pub row: HandleRow,
    pub slot: EncryptedPair,
    #[serde(default)]
    pub replaces: Option<HandleRow>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DeleteHandleSlot {
    pub project_id: Uuid,
    pub row: HandleRow,
}

/// `POST /reminders/slots`: one project, one tag.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProjectTag {
    pub project_id: Uuid,
    pub claim_tag: claim_tag::Bytes32,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HandleSlot {
    pub id: Uuid,
    pub slot: EncryptedPair,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TagInboxItem {
    pub project_id: Uuid,
    pub claim_tag: claim_tag::Bytes32,
    #[serde(default)]
    pub token: Option<Vec<u8>>,
}

/// `POST /reminders/by-tag`: every project this device holds a handle in, read in one request.
/// A read takes no row lock, so it stamps nothing on the projects it names.
pub const MAX_TAG_INBOX_ITEMS: usize = 500;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TagRemindersSeen {
    pub project_id: Uuid,
    pub ids: Vec<Uuid>,
}

/// Decoded ciphertext bytes of a handle slot.
pub const MAX_HANDLE_SLOT_LENGTH: usize = 2048;

/// One answer whether the reminder rang, refreshed a pending one or changed nothing, so the sender
/// never learns whether the recipient opened the last one (backlog 14.11).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ReminderOutcome {
    Sent,
}

/// `GET /reminders`: one waiting on the caller. Opening it is `POST /reminders/seen` with its `id`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Reminder {
    pub id: Uuid,
    pub project_id: Uuid,
    pub payload: EncryptedPair,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RemindersSeen {
    pub ids: Vec<Uuid>,
}

/// Decoded ciphertext bytes of a reminder: a payload padded to 256 or 512 bytes fits.
pub const MAX_REMINDER_LENGTH: usize = 1024;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Friend {
    pub id: Uuid,
    pub account_id: Uuid,
    pub email: String,
    pub public_key: Option<Vec<u8>>,
    #[serde(default)]
    pub kem_public_key: Option<Vec<u8>>,
    /// The friend's account identity public key and `keys_sig` (SPEC 9.2, 15.8.1), both or neither,
    /// left out until an F2a build wrote them, so a friend with none is served as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity_public_key: Option<Vec<u8>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keys_sig: Option<Vec<u8>>,
    /// The name this friend sealed to this account (docs/plans/friend-names.md §3.5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The name their request carried, until `name` arrives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_name: Option<RequestName>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub owes_name: bool,
    /// The label this account wrote when it asked this friend: the proof, on a new device, that it did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<EncryptedPair>,
}

/// A name sealed to one of the reader's own single-use keys.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RequestName {
    pub key_id: Uuid,
    #[serde(rename = "box")]
    pub sealed: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IncomingFriendRequest {
    pub id: Uuid,
    pub requester_email: String,
    pub created_at: DateTime,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<RequestName>,
    /// A key this account left for this very request waits for its sender.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub key_waiting: bool,
}

/// No status and no account id, by design: rejected, unanswered and "no such account" must be one
/// state to the requester.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OutgoingFriendRequest {
    pub id: Uuid,
    pub label: EncryptedPair,
    pub created_at: DateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct FriendsView {
    pub friends: Vec<Friend>,
    pub incoming: Vec<IncomingFriendRequest>,
    pub outgoing: Vec<OutgoingFriendRequest>,
    /// The server mails invitations (`INVITE_MAIL=1`): the add sheet offers the checkbox only then.
    #[serde(default)]
    pub invite_mail: bool,
    /// The caller's friend-pin record, sealed on its devices (mirror/SPEC.md §9.2), served with the
    /// friends so that a device merges it before it checks a single served key.
    #[serde(default)]
    pub pins: Option<EncryptedPair>,
    /// Single-use keys this account still has in stock under its current key pair.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_keys_left: Option<i64>,
}

/// `POST /projects/{id}/invitations`: the project key boxed to `to_account_id`'s public keys, in
/// exactly one form: `key` until [`HYBRID_INVITATIONS_FROM`] is the floor, `hybrid` from then on.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CreatableProjectInvitation {
    pub to_account_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<EncryptedPair>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hybrid: Option<HybridBox>,
    /// The participant the sender created for this friend, preselected when they pick who they
    /// are. Must belong to the project.
    #[serde(default)]
    pub user_id: Option<i32>,
    /// The same participant as a claim tag (backlog 25.18 D4 (a)); no participant check, a tag that
    /// maps to none preselects nothing. Builds from backlog 25.64 send none: the participant is
    /// sealed in the box and in `sender_copy`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_tag: Option<claim_tag::Bytes32>,
    /// The preselected participant for the sender's own devices: the `invite-copy` slot (SPEC 15.2)
    /// under its master key, bound to the project and `to_account_id`, as nonce, commitment and
    /// ciphertext.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_copy: Option<Vec<u8>>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProjectInvitation {
    pub id: Uuid,
    pub project_id: Uuid,
    pub from_email: String,
    pub from_public_key: Vec<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<EncryptedPair>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hybrid: Option<HybridBox>,
    pub created_at: DateTime,
    #[serde(default)]
    pub user_id: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_tag: Option<claim_tag::Bytes32>,
}

/// `GET /projects/{id}/invitations/sent`: the caller's own pending invitations that name a
/// participant, so the edit modal can mark that row as invited.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SentInvitation {
    pub to_account_id: Uuid,
    pub user_id: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_tag: Option<claim_tag::Bytes32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_copy: Option<Vec<u8>>,
}

/// The sender's copy of an invitation's preselected participant: a 24-byte nonce, the 32-byte key
/// commitment and the sealed `{"participant":..}` with its tag (SPEC 15.2, `invite-copy`).
pub const INVITE_COPY_LENGTHS: std::ops::RangeInclusive<usize> = 72..=256;

/// Every locale the app ships, by code - the same set as `ui::i18n::SUPPORTED`, which pairs them
/// with endonyms and is asserted equal to this list in its tests. Lives here because `api` cannot
/// depend on `ui` and needs a fixed list to bucket the aggregate language counters against.
pub const UI_LANGS: [&str; 32] = [
    "bs", "cs", "da", "de", "et", "en", "es", "fr", "ga", "hr", "is", "it", "lv", "lt", "hu", "mt",
    "nl", "no", "pl", "pt", "ro", "sq", "sk", "sl", "sr", "fi", "sv", "tr", "bg", "mk", "uk", "el",
];

/// APNs tokens are 64 hex characters and Web Push endpoints a URL of ~200; this is an abuse
/// bound, not a format.
pub const MAX_PUSH_TOKEN_LENGTH: usize = 4096;
/// The server's RFC 8292 VAPID public key: uncompressed P-256, base64url without padding. Android
/// hands it to its UnifiedPush distributor at registration, and push services (FCM included)
/// reject pushes not signed by the matching private key (`VAPID_PRIVATE_KEY_BASE64`). Rotating it
/// means a new app release: every device re-registers under the new key.
pub const VAPID_PUBLIC_KEY: &str =
    "BCNBjcs-UB1CqSwnyluLHXAuHisSuQGxmYLS_nUdU1WuK5xbPmqoGMNurR96xukb5annubzpNDDpTTcqWSGQLnA";
/// Devices per account; the oldest rows are dropped beyond it.
pub const MAX_PUSH_TOKENS_PER_ACCOUNT: i64 = 20;
/// Verification pushes an account may cause per rolling hour. Each one is the only request the
/// server sends to an endpoint before its owner proves they receive it, so this bounds what an
/// account can aim at an arbitrary URL.
pub const PUSH_CHALLENGES_PER_HOUR: i32 = 5;

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Copy)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "server", derive(sqlx::Type))]
#[cfg_attr(feature = "server", sqlx(type_name = "push_platform", rename_all = "lowercase"))]
pub enum PushPlatform {
    Ios,
    Android,
}

/// `PUT /push/token`. Builds up to 3.2.6 also send `lang`, which is ignored: the devices render the
/// sentence from the push's kind (audit 2026-10-19 L7).
///
/// iOS: `token` is the APNs device token and `keys` is absent. Android: `token` is the RFC 8030
/// push endpoint URL and `keys` the RFC 8291 receiver keys the payload is encrypted to.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RegisterPushToken {
    pub platform: PushPlatform,
    pub token: String,
    #[serde(default)]
    pub keys: Option<WebPushKeys>,
}

/// Base64url, as the UnifiedPush connector's `PublicKeySet` emits them: `p256dh` an uncompressed
/// P-256 point (65 bytes), `auth` a 16-byte secret.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct WebPushKeys {
    pub p256dh: String,
    pub auth: String,
}

/// `DELETE /push/token`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UnregisterPushToken {
    pub token: String,
}

/// `POST /push/verify`: the proof the server pushed to `token`, returned by the device that
/// received it. Until then the endpoint gets nothing but that one push.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct VerifyPushToken {
    pub token: String,
    pub proof: String,
}

/// UI preferences that follow the account rather than the device, serialised to JSON and encrypted
/// before it leaves the client. Every field is `Option` + `serde(default)` so a blob written by an
/// older build still deserialises after a field is added.
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Preferences {
    #[serde(default)]
    pub language: Option<String>,
    /// Groups whose share stays out of "Mes dépenses". Every group counts until switched off.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uncounted_projects: Vec<Uuid>,
    /// The months (`2026-12`) each group was switched off, on again, off again, oldest first, so a
    /// switch leaves past months as they were. `uncounted_projects` stays where it stands now: an
    /// older build flips that list alone.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub uncounted_since: std::collections::BTreeMap<Uuid, Vec<String>>,
    /// The account's "Mes dépenses". The account says which project it is, not the project: any
    /// key holder can write `kind: personal` into a shared payload (audit 2026-10-19 M3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub personal_project: Option<Uuid>,
    /// Personal badges (docs/plans/gamification.md §3.2), merged in on every write rather than
    /// written on their own, so no write follows the action that earned one.
    #[serde(default, skip_serializing_if = "BadgePreferences::is_empty")]
    pub badges: BadgePreferences,
    #[serde(flatten)]
    pub extra: Unknown,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct BadgePreferences {
    /// Badge id to the ISO date it was earned. Ids are stable strings, never an enum: a badge added
    /// by a newer build must not break an older one.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub earned: std::collections::BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub off: bool,
    /// The one shown badge the holder chose (`premiere_heure`, `anniversaire`), or none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shown: Option<String>,
}

impl BadgePreferences {
    pub fn is_empty(&self) -> bool {
        self.earned.is_empty() && !self.off && self.shown.is_none()
    }
}

/// One way the account holder can be paid back.
///
/// `kind` is a **stable id**, not a translated label and not an enum: it is persisted inside the
/// ciphertext, so renaming one orphans every blob already written, and a `MethodKind::Custom(_)`
/// enum would make a kind added by a newer build fail to deserialise on an older one - taking the
/// whole list down with it instead of the single row nobody recognises. The known ids and their
/// brand names live in the client (`ui::payment_methods::KNOWN_KINDS`); anything else, including
/// `other`, is carried as-is.
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct PaymentMethod {
    pub kind: String,
    pub value: String,
    /// The holder's own name for it - required when `kind` is `other`, optional otherwise (two
    /// IBANs need telling apart).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Visible to the members of every project this account claimed an identity in: the client
    /// re-encrypts the shared subset under each **project** key. Skipped when false so an unshared
    /// method serialises exactly as it did before the flag existed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shared: bool,
}

/// The account's payment details, serialised to JSON and encrypted before they leave the client.
///
/// A struct rather than a bare `Vec` so a later field - an ordering hint, say - can be added
/// without invalidating blobs already written, the same reason `Preferences` is a struct with one
/// field. Also the plaintext of the per-project copy, where it holds only the shared methods.
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct PaymentMethods {
    #[serde(default)]
    pub methods: Vec<PaymentMethod>,
}

/// The shared subset of an account's payment methods, encrypted under one project's key.
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProjectPaymentMethods {
    pub project_id: Uuid,
    pub payment_methods: EncryptedPair,
    /// The project's claim token (docs/plans/key-lifecycle.md §8.2): once enforced, a copy whose
    /// token does not match is dropped, so a device not yet switched to a new key writes nothing
    /// unreadable into a project now under it.
    #[serde(default)]
    pub token: Option<Vec<u8>>,
}

/// Body of `PUT /api/v1/auth/payment-methods`. `account` is flattened so the bare `{ct, iv}` an
/// older client sends still deserialises, with `shared` empty - and the server clears every
/// per-project copy it holds for the account before writing the ones listed, so a client that
/// cannot produce them leaves none stale.
///
/// This is the only writer of the per-project copies. `expected_iv` is the `iv` of the account
/// blob the copies were derived from: when set, the server writes nothing unless that is still
/// the stored blob, so a device holding an older list can never put back what a newer save
/// withdrew. A fresh nonce per encryption is what makes the `iv` a version.
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePaymentMethods {
    #[serde(flatten)]
    pub account: EncryptedPair,
    #[serde(default)]
    pub shared: Vec<ProjectPaymentMethods>,
    #[serde(default)]
    pub expected_iv: Option<String>,
    /// The master-key epoch the blob was written under (docs/plans/key-lifecycle.md §3). A missing
    /// value reads as 0, so an older client is refused once the account has left epoch 0.
    #[serde(default)]
    pub amk_epoch: Option<i32>,
    /// The account whose master key the blob is under: 409 `ACCOUNT_KEY_CHANGED` when the session
    /// names another, one another tab moved (backlog 0.1047). A build predating the field sends none
    /// and is checked on the epoch alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amk_account: Option<Uuid>,
    /// SPEC 15.8.2 "A save's answer per project": 1 from a build below F2b, absent before F2a.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_project: Option<u8>,
}

/// What `PUT /auth/payment-methods` and `PUT /distinctions` answer a request carrying `perProject`:
/// each project whose copy did not land, `[]` when every one did (SPEC 15.8.2).
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
pub struct SaveAnswer {
    pub projects: Vec<ProjectAnswer>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProjectAnswer {
    pub project_id: Uuid,
    pub code: u16,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
}

/// `PUT /friends/pins`: the account's friend-pin record, written only while `expected_iv` is still
/// the stored record's nonce, or with none only while no record is stored.
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UpdateFriendPins {
    #[serde(flatten)]
    pub pins: EncryptedPair,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_iv: Option<String>,
    #[serde(default)]
    pub amk_epoch: Option<i32>,
    /// The account whose master key the blob is under: 409 `ACCOUNT_KEY_CHANGED` when the session
    /// names another, one another tab moved (backlog 0.1047). A build predating the field sends none
    /// and is checked on the epoch alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amk_account: Option<Uuid>,
}

/// `PUT /auth/preferences`. The server writes only while `expected_iv` is still the stored blob's
/// nonce, so a device left open cannot revert what another one switched since. A bare pair writes
/// only while no blob is stored.
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePreferences {
    #[serde(flatten)]
    pub preferences: EncryptedPair,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_iv: Option<String>,
    /// The master-key epoch the blob was written under (docs/plans/key-lifecycle.md §3). A missing
    /// value reads as 0, so an older client is refused once the account has left epoch 0.
    #[serde(default)]
    pub amk_epoch: Option<i32>,
    /// The account whose master key the blob is under: 409 `ACCOUNT_KEY_CHANGED` when the session
    /// names another, one another tab moved (backlog 0.1047). A build predating the field sends none
    /// and is checked on the epoch alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amk_account: Option<Uuid>,
}

/// Byte lengths the auth endpoints accept. Shared so the client that produces them and the server
/// that checks them cannot drift.
pub const LOGIN_SALT_LENGTH: usize = 16;
pub const LOGIN_PROOF_LENGTH: usize = 32;
/// Password bounds, enforced on the client only: the server never sees the password, so the
/// length is not its to check.
pub const MIN_PASSWORD_LENGTH: usize = 12;
pub const MAX_PASSWORD_LENGTH: usize = 128;

/// How the login proof is derived from the password. The server only ever holds a hash of the
/// proof; the version tells the client which derivation to run.
///
/// - `1`: accounts registered before the proof existed. Their stored Argon2id hash *was* the
///   server's own verification (`m=19456, t=2, p=1`, PHC salt), so the proof is that exact
///   computation done client-side. No account is left at it, and clients refuse it (audit
///   2026-10-19 L2).
/// - `2`: Argon2id with a client-generated salt and the `counted-login-v2` secret, so the proof is
///   structurally distinct from the account key even under a colliding salt.
pub const AUTH_VERSION_LEGACY: i16 = 1;
pub const AUTH_VERSION_CURRENT: i16 = 2;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RegisterPayload {
    pub email: String,
    /// Argon2id of the password, derived on the client. The password itself never leaves it.
    pub proof: Vec<u8>,
    pub login_salt: Vec<u8>,
    pub display_name: EncryptedPair,
    pub kdf_salt: Vec<u8>,
    /// Whether this device already held an anonymous project membership. Feeds an aggregate daily
    /// counter only, never the account row. `default` so app builds predating the field still
    /// register.
    #[serde(default)]
    pub had_anonymous_membership: bool,
    /// Generated alongside the salts. `default` so an older build registers without one and seeds
    /// it at its first login on a newer build.
    #[serde(default)]
    pub keypair: Option<Keypair>,
    /// The interface language at the time of the request. Feeds an aggregate daily counter only,
    /// never the account row. `default` so app builds predating the field still register.
    #[serde(default)]
    pub lang: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LoginSaltPayload {
    pub email: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LoginSalt {
    pub salt: Vec<u8>,
    pub auth_version: i16,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LoginPayload {
    pub email: String,
    /// `default` so a build that still sends `password` deserialises and is told it is outdated
    /// instead of failing on shape; the server never reads the field it sent.
    #[serde(default)]
    pub proof: Vec<u8>,
    /// The interface language at the time of the request. Feeds an aggregate daily counter only,
    /// never the account row. `default` so app builds predating the field still log in.
    #[serde(default)]
    pub lang: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct VerifyEmailPayload {
    pub token: String,
    /// The login proof of the token's account: holding a link proves the mailbox, not the
    /// credentials. `default` so a build before 3.2.6, which sends none, is told it is outdated.
    #[serde(default)]
    pub proof: Vec<u8>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct VerifyEmailSaltPayload {
    pub token: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ResendVerificationPayload {
    pub email: String,
    /// The interface language, one of [`UI_LANGS`]: picks the account mail's texts, never stored.
    /// `default` so app builds predating the field still call; they read English.
    #[serde(default)]
    pub lang: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProjectDto {
    pub id: Uuid,
    pub payload: EncryptedPair,
    pub status: ProjectStatus,
    pub created_at: DateTime,
    /// Whether an account member holds the admin role (docs/plans/key-lifecycle.md §8.7). A group
    /// without one cannot change its key: the actions say so instead of offering an account.
    #[serde(default)]
    pub has_admin: bool,
    /// `MIN_APP_VERSION` has reached `KEY_LIFECYCLE_FROM`, as `Account.key_lifecycle`: the
    /// group's security actions show only then. Here too, so a device without an account knows.
    #[serde(default)]
    pub key_lifecycle: bool,
    /// How many times the key changed. A device writes its member key entry again when it moves.
    #[serde(default)]
    pub key_epoch: i32,
    /// The project still holds its creator's proof (D9): nobody claimed it yet, so a device
    /// without the secret says only the creator can become admin.
    #[serde(default)]
    pub has_creator_proof: bool,
    /// The public demo. Enforced by triggers in the database; the client only hides the controls.
    #[serde(default)]
    pub read_only: bool,
    /// The row's revision (SPEC 15.9.3), what a write of it names as `expected_rev`. `None` from a
    /// server before it. The project's entity id is `id`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rev: Option<i64>,
    /// SPEC 15.8.2 "The chain served with a carried row": absent where none is kept (backlog 0.353).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chain: Option<Vec<ServedLink>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CreatableProject {
    /// The project's entity id (SPEC 15.9.1), drawn by the client before anything is sealed. Builds
    /// before 3.4.0 send none, and the server draws it. Read only in the canonical form.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "entity::optional_canonical")]
    pub id: Option<Uuid>,
    pub payload: EncryptedPair,
    /// `SHA-256(claim_token)`, so a project is born with its verifier and never has a window in
    /// which anyone holding the UUID could seed one. `default` for builds predating it.
    #[serde(default)]
    pub claim_verifier: Option<Vec<u8>>,
    /// A visitor's throwaway copy from `/demo`: never owned, never a member, swept after 24h.
    #[serde(default)]
    pub demo: bool,
    /// Base64 `SHA-256` of the creator secret (D9), from a creator without an account. Ignored
    /// for a demo or a signed-in creator, who is admin already.
    #[serde(default)]
    pub creator_verifier: Option<String>,
    /// `claim_secret_hash` of the `claimTagSecret` the payload carries (backlog 25.30), stored with
    /// the row so no later edit has to name it. Builds before it send none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_secret_hash: Option<claim_tag::Bytes32>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EditableProject {
    pub id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<EncryptedPair>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ProjectStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history: Option<HistoryContext>,
    /// The `iv` of the payload this one was derived from. When set, the server writes nothing
    /// unless that is still the stored payload (409 `PROJECT_STALE`). Required with a payload
    /// (400 `INVALID_PAYLOAD` without); a status-only write sends none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_iv: Option<String>,
    /// Set by the client that closes the project: the status is in the payload, so the server
    /// cannot see the transition it rings the other account holders on. Rings only beside a changed
    /// payload, from a signed-in member.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub notify_closed: bool,
    /// The `rev` of the row this write was built on (SPEC 15.9.3): written only while it is the
    /// stored one, else 409 `STALE_REV`. Replaces `expected_iv` as the requirement of a payload;
    /// builds before 3.4.1 send none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_rev: Option<i64>,
    /// `claim_secret_hash` of the `claimTagSecret` this payload carries (backlog 25.30): stored
    /// when the project has none, 409 `CLAIM_SECRET_PINNED` when it differs from the stored one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_secret_hash: Option<claim_tag::Bytes32>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BatchProject {
    pub ids: Vec<Uuid>,
    /// Each project's claim token, in the order of `ids` (docs/plans/key-lifecycle.md §8.2). Once
    /// enforced, a project with a verifier is dropped from the answer unless its token matches.
    #[serde(default)]
    pub tokens: Vec<Option<Vec<u8>>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct KnownProject {
    pub id: Uuid,
    pub known_version: i64,
    /// The project's claim token, as in `BatchProject`.
    #[serde(default)]
    pub token: Option<Vec<u8>>,
    /// The `mepoch` of the manifest whose entry list the device keeps; absent when it keeps none,
    /// which asks for the whole list (SPEC 15.8.2 "The read on the wire").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub list_since: Option<u64>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BatchSync {
    pub projects: Vec<KnownProject>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "server", derive(FromRow))]
pub struct AccountProject {
    pub project_id: Uuid,
    pub user_id: Option<i32>,
    /// The project's E2EE key, encrypted under the account key - see `docs/e2ee.md`, "Key escrow".
    /// `None` for a membership recorded before escrow shipped, or by a device that held the
    /// membership without the key. `default` so a payload from an older client still deserializes.
    #[serde(default)]
    pub key: Option<EncryptedPair>,
    /// Whether `projects.claim_verifier` is set. A key-holding client pushes its `claim_token` when
    /// it is not, closing the pre-verifier window for projects that predate it.
    #[serde(default)]
    pub claim_verifier_seeded: bool,
    /// Whether the server holds this account's shared payment methods under this project's key.
    /// When it does not and the account shares something, a key-holding client re-issues
    /// `PUT /auth/payment-methods` from a fresh `me()` - see `ui::payment_methods::refill`.
    #[serde(default)]
    pub payment_methods_shared: bool,
    /// Whether any history row of the project still holds `actor_user_id` or `actor_account_id`,
    /// which only a conversion clears (docs/plans/participant-links-encryption.md). Lets a device
    /// skip the history read and the conversion write for a project with nothing left to convert.
    /// Account-only, unlike `ProjectSync`: `actor_account_id` never reaches any other reader.
    /// `None` from a server predating it means "unknown", which converts as before.
    #[serde(default)]
    pub history_has_actors: Option<bool>,
    /// This account administers the project: it may change the key and remove members.
    #[serde(default)]
    pub admin: bool,
    /// The claim tag on this account's row and who wrote it (backlog 25.18, 25.29).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "server", sqlx(skip))]
    pub claim_tag: Option<claim_tag::Bytes32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "server", sqlx(skip))]
    pub claim_tag_by: Option<claim_tag::ClaimTagBy>,
}

/// Bytes the claim proof is made of. Shared so client and server agree on the lengths.
pub const CLAIM_TOKEN_LENGTH: usize = 32;

/// Base64 lengths the membership write accepts for the blobs it carries. An untyped wrapped key is
/// the 43-character fragment plus a 16-byte tag (80 chars) with a 24-byte nonce (32 chars); a typed
/// one adds its use and project id (about 160 chars); a claim label is one display name. Bounded
/// per field so the row cannot be used as free storage.
pub const MAX_WRAPPED_KEY_LENGTH: usize = 256;
pub const MAX_CLAIM_LABEL_LENGTH: usize = 4096;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UpsertAccountProject {
    pub project_id: Uuid,
    pub user_id: Option<i32>,
    /// Wrapped project key. `None` means "I do not have it" - never "clear it": both upserts
    /// COALESCE, so a device without the key cannot wipe one another device escrowed.
    #[serde(default)]
    pub key: Option<EncryptedPair>,
    /// This account's `display_name`, re-encrypted under the **project** key so the other members
    /// can read who claimed the identity. Same "never clear it" contract as `key`.
    #[serde(default)]
    pub claim_label: Option<EncryptedPair>,
    /// `SHA-256("counted-claim-v1" || project_key)` - proof of holding the key. Required whenever
    /// `user_id` or `claim_tag` is set and the project has a verifier; also what seeds the verifier when it has
    /// none. The server compares hashes and stores hashes, never the token.
    #[serde(default)]
    pub claim_token: Option<Vec<u8>>,
    /// The master-key epoch the blob was written under (docs/plans/key-lifecycle.md §3). A missing
    /// value reads as 0, so an older client is refused once the account has left epoch 0.
    #[serde(default)]
    pub amk_epoch: Option<i32>,
    /// The account whose master key the blob is under: 409 `ACCOUNT_KEY_CHANGED` when the session
    /// names another, one another tab moved (backlog 0.1047). A build predating the field sends none
    /// and is checked on the epoch alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amk_account: Option<Uuid>,
    /// The claim as a tag (backlog 25.18), written as the account's own; needs the token as `user_id`
    /// does, and until S6 the `user_id` it was computed for (400 without). A `user_id` that changes
    /// without one clears the stored tag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_tag: Option<claim_tag::Bytes32>,
}

/// A member's conversion of the project's claims still in `user_id` form (backlog 25.18 S4, D6 (b)):
/// each tag is written once, only on another account's row holding that `user_id` and no tag, and
/// stored `converted`, so the claimant's own write later replaces it. Needs the project token.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ConvertLegacyClaims {
    pub project_id: Uuid,
    pub claim_token: Vec<u8>,
    pub claims: Vec<LegacyClaimTag>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LegacyClaimTag {
    pub user_id: i32,
    pub claim_tag: claim_tag::Bytes32,
    /// Backlog 25.35: the sealed history entry naming the converter, stored only with a row this
    /// tag converts. Builds before send none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history: Option<HistoryContext>,
}

/// What the login-time reconciliation actually managed to write.
///
/// `identity_rejected` carries the projects whose `user_id` was dropped because another account
/// already claimed that participant. The client clears those locally, which both forces a fresh
/// pick and stops `account_sync::to_push` from re-sending the same rejected claim on every load.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct BatchUpsertResult {
    pub accepted: Vec<Uuid>,
    #[serde(default)]
    pub identity_rejected: Vec<Uuid>,
    /// Projects whose `user_id` was dropped because the claim carried no valid `claim_token` or
    /// named a participant of another project. Distinct from `identity_rejected` on purpose: the
    /// client keeps its local identity here - the fix is a key, not a new pick.
    #[serde(default)]
    pub proof_rejected: Vec<Uuid>,
    /// Projects whose claim was dropped because another account's row holds its tag as `restaged`
    /// (backlog 25.39): the client keeps its local identity and tries again at its next sync.
    #[serde(default)]
    pub identity_restaged: Vec<Uuid>,
}

/// Registers a holder the server has no identity for. `member_id` is random and per-project, and
/// travels in the request body, never a URL - so it never reaches the access logs.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct JoinProject {
    pub project_id: Uuid,
    pub member_id: Uuid,
}

/// `POST /projects/admins`: an admin gives the role to the account that claimed `user_id`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GrantAdmin {
    pub project_id: Uuid,
    #[serde(default)]
    pub user_id: Option<i32>,
    /// The account's claim tag (backlog 25.18); with `user_id` the row must hold both.

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_tag: Option<claim_tag::Bytes32>,
}

/// `POST /projects/admins/revoke`: an admin takes the role from the account that claimed `user_id`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RevokeAdmin {
    pub project_id: Uuid,
    #[serde(default)]
    pub user_id: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_tag: Option<claim_tag::Bytes32>,
}

/// Bytes of the creator secret (D9), sent base64 to `POST /projects/creator/claim`.
pub const CREATOR_SECRET_LENGTH: usize = 32;

/// `POST /projects/creator/claim`: the signed-in creator proves they made the project.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ClaimCreator {
    pub project_id: Uuid,
    /// Base64 of the secret whose `SHA-256` the project was created with.
    pub secret: String,
}

/// `member_id` is set when this device joined anonymously. The account side is read from the
/// session - never from the payload.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LeaveProject {
    pub project_id: Uuid,
    pub member_id: Option<Uuid>,
    /// This device's reminder handle row there, deleted in the leave's transaction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub handle: Option<HandleRow>,
    /// Sent by every leave a device makes known signed out (backlog 0.738): the server then
    /// removes only the anonymous membership `member_id` names, never the account membership of
    /// a session cookie the device never saw. Absent before 3.8.0, which keeps the old meaning.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub member_only: bool,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct User {
    pub id: i32,
    pub payload: EncryptedPair,
    /// Always `None` from a server since backlog 25.27 dropped `users.created_at`; kept so caches
    /// written before still read the same.
    pub created_at: Option<DateTime>,
    /// An account holds this participant as its identity in the project. Blocks anyone else from
    /// picking it - a coherence guarantee, not an authorisation one: `user_id` grants nothing
    /// server-side. See docs/project-membership.md.
    #[serde(default)]
    pub claimed: bool,
    /// The claimant's account display name, encrypted under the **project** key. `None` when the
    /// claim was made without an account key available, or before this shipped. `default` so the
    /// `User` rows cached in localStorage by an older build still deserialize.
    #[serde(default)]
    pub claim_label: Option<EncryptedPair>,
    /// The claimant's shared payment methods, encrypted under the **project** key. `None` when the
    /// claimant shares nothing, or when there is no claimant.
    #[serde(default)]
    pub payment_methods: Option<EncryptedPair>,
    /// The claimant administers the project, so the locked admin actions can name who to ask.
    #[serde(default)]
    pub admin: bool,
    /// The claimant's shown badge (docs/plans/gamification.md §4): a server-signed [`Distinction`]
    /// the claimant encrypted under the **project** key. `None` when it shows none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distinctions: Option<EncryptedPair>,
    /// The row's revision (SPEC 15.9.3). `None` from a server before it, and in a cache it filled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rev: Option<i64>,
    /// The participant's entity id as the server stores it (SPEC 15.9.1), what a write names as
    /// `eid`: `None` for a row created without one, and from a server before 3.4.1.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "entity::optional_canonical")]
    pub eid: Option<Uuid>,
    /// SPEC 15.8.2 "The chain served with a carried row": absent where none is kept (backlog 0.353).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chain: Option<Vec<ServedLink>>,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub enum CreatableUserBatch {
    Single(CreatableUser),
    Multiple(Vec<CreatableUser>),
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CreatableUser {
    pub payload: EncryptedPair,
    pub project_id: Uuid,
    /// The participant's entity id (SPEC 15.9.1), the `eid` sealed in its payload. Builds before
    /// 3.4.0 send none. Unique among all participants: a taken one is refused with 409 `ID_TAKEN`.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "entity::optional_canonical")]
    pub eid: Option<Uuid>,
}

/// A participant's payload rewritten - renamed, or `removed` set or cleared.
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct EditableUser {
    pub id: i32,
    pub project_id: Uuid,
    pub payload: EncryptedPair,
    /// The `rev` the write was built on (SPEC 15.9.3, 15.9.4). Builds before 3.4.1 send none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_rev: Option<i64>,
    /// The entity id the server served with the row, `None` when it served none. Read beside
    /// `expected_rev` only.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "entity::optional_canonical")]
    pub eid: Option<Uuid>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[cfg_attr(feature = "server", derive(FromRow))]
pub struct UserProjects {
    pub project_id: Uuid,
    pub user_id: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "server", derive(sqlx::Type))]
#[cfg_attr(feature = "server", sqlx(type_name = "history_action", rename_all = "lowercase"))]
pub enum HistoryAction {
    Created,
    Updated,
    Deleted,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
#[cfg_attr(feature = "server", derive(sqlx::Type))]
#[cfg_attr(feature = "server", sqlx(type_name = "history_entity", rename_all = "lowercase"))]
pub enum HistoryEntity {
    Expense,
    Project,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HistoryContext {
    /// `None` from clients that put the actor in the payload instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor_user_id: Option<i32>,
    pub payload: EncryptedPair,
    /// The entry's own entity id (SPEC 15.9.1), never the id of the row it is about. Unique per
    /// project: an entry under a taken one is left out and the write it came with applied without it.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "entity::optional_canonical")]
    pub eid: Option<Uuid>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: i64,
    pub project_id: Uuid,
    pub actor_user_id: Option<i32>,
    /// Server-side only: an account id is a stable cross-project identifier, so two leaked share
    /// links would prove the same person is in both, and every history read is open to any
    /// project-UUID holder.
    #[serde(skip_serializing, default)]
    pub actor_account_id: Option<Uuid>,
    pub action: HistoryAction,
    pub entity: HistoryEntity,
    pub entity_id: Option<i32>,
    pub payload: EncryptedPair,
    pub created_at: DateTime,
    /// The entry's own entity id as the server stores it (SPEC 15.9.1). `None` for an entry
    /// written without one, and from a server before 3.4.1.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "entity::optional_canonical")]
    pub eid: Option<Uuid>,
    /// SPEC 15.8.2 "The chain served with a carried row": absent where none is kept (backlog 0.353).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chain: Option<Vec<ServedLink>>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Expense {
    pub id: i32,
    /// `None` once the participant who recorded it has been removed - `expenses.author_id` is
    /// `ON DELETE SET NULL`, so an expense outlives its author rather than pinning them in the
    /// project forever. `default` so blobs written by an older client still deserialize.
    #[serde(default)]
    pub author_id: Option<i32>,
    pub project_id: Uuid,
    pub created_at: DateTime,
    pub payload: EncryptedPair,
    /// The row's revision (SPEC 15.9.3). `None` from a server before it, and in a cache it filled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rev: Option<i64>,
    /// The expense's entity id as the server stores it, its `client_op_id` (SPEC 15.9.1): `None`
    /// for a row created without one, and from a server before 3.4.1.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "entity::optional_canonical")]
    pub eid: Option<Uuid>,
    /// SPEC 15.8.2 "The chain served with a carried row": absent where none is kept (backlog 0.353).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chain: Option<Vec<ServedLink>>,
}

#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
pub enum ExpenseType {
    Expense,
    Transfer,
    Gain,
}

impl fmt::Display for ExpenseType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl ExpenseType {
    pub fn as_str(&self) -> &'static str {
        match self {
            ExpenseType::Expense => "expense",
            ExpenseType::Transfer => "transfer",
            ExpenseType::Gain => "gain",
        }
    }

    /// `None` for a type this build does not know, which a newer one may have written.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "expense" => Some(ExpenseType::Expense),
            "transfer" => Some(ExpenseType::Transfer),
            "gain" => Some(ExpenseType::Gain),
            _ => None,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct EncryptedUserAmount {
    pub user_id: i32,
    pub payload: EncryptedPair,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CreatableExpense {
    pub project_id: Uuid,
    /// `author_id`, `payers` and `debtors` are what clients before
    /// docs/plans/participant-links-encryption.md send. Newer ones leave them empty and put all
    /// three in the payload.
    #[serde(default)]
    pub author_id: Option<i32>,
    pub payload: EncryptedPair,
    #[serde(default)]
    pub payers: Vec<EncryptedUserAmount>,
    #[serde(default)]
    pub debtors: Vec<EncryptedUserAmount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history: Option<HistoryContext>,
    /// The expense's entity id (SPEC 15.9.1): the `QueuedOp.id`, or an occurrence's derived id.
    /// Unique per project: a send under a taken one gets the row stored under it back.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "entity::optional_canonical")]
    pub client_op_id: Option<Uuid>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct EditableExpense {
    pub id: i32,
    pub project_id: Uuid,
    /// Optional, unlike `CreatableExpense::author_id`: creating always has an author, but editing
    /// an expense whose author has since been removed must be able to write the null back.
    #[serde(default)]
    pub author_id: Option<i32>,
    pub payload: EncryptedPair,
    #[serde(default)]
    pub payers: Vec<EncryptedUserAmount>,
    #[serde(default)]
    pub debtors: Vec<EncryptedUserAmount>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history: Option<HistoryContext>,
    /// As on `EditableUser`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_rev: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "entity::optional_canonical")]
    pub eid: Option<Uuid>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DeleteExpenseRequest {
    pub id: i32,
    pub project_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub history: Option<HistoryContext>,
    /// As on `EditableUser`: a delete of a row that is still there but not as named is `STALE_REV`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_rev: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "entity::optional_canonical")]
    pub eid: Option<Uuid>,
}

/// A recurring expense rule. `payload` holds the rule, the expense template, the cursor and the
/// seed of the occurrences' `client_op_id`s, all under the project key - the server knows neither
/// when it is due nor what it is for. See docs/plans/recurring-expenses.md.
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RecurringExpense {
    pub id: Uuid,
    pub project_id: Uuid,
    #[serde(default)]
    pub author_id: Option<i32>,
    pub payload: EncryptedPair,
    pub version: i64,
    pub created_at: DateTime,
    /// The server still lists the template's participants in clear: a rule written, or last
    /// edited, by a client before docs/plans/participant-links-encryption.md. What tells a client
    /// that the rule has still to be converted.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub listed_participants: bool,
    /// SPEC 15.8.2 "The chain served with a carried row": absent where none is kept (backlog 0.353).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chain: Option<Vec<ServedLink>>,
}

/// `participant_ids` are the template's payers and debtors, sent only by clients before
/// docs/plans/participant-links-encryption.md: newer ones leave both fields empty, the payload
/// holding the author and the template.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CreatableRecurringExpense {
    /// The rule's own id (SPEC 15.9.1), drawn by the client. Builds before 3.4.0 send none and the
    /// server draws it. A taken one is refused with 409 `ID_TAKEN`.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "entity::optional_canonical")]
    pub id: Option<Uuid>,
    pub project_id: Uuid,
    #[serde(default)]
    pub author_id: Option<i32>,
    #[serde(default)]
    pub participant_ids: Vec<i32>,
    pub payload: EncryptedPair,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history: Option<HistoryContext>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct EditableRecurringExpense {
    pub id: Uuid,
    pub project_id: Uuid,
    #[serde(default)]
    pub participant_ids: Vec<i32>,
    pub payload: EncryptedPair,
    pub expected_version: i64,
    /// The `iv` of the rule payload this write was built on (backlog 0.901). When set, the server writes
    /// nothing unless that is still the stored payload (409 `RECURRING_STALE`): a `version` held across
    /// a restore can be reached again over another payload, an `iv` cannot. Builds before 3.9.0 send none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_iv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history: Option<HistoryContext>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DeleteRecurringExpenseRequest {
    pub id: Uuid,
    pub project_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history: Option<HistoryContext>,
}

/// Claims the occurrences due up to `due_through` and writes them, in one transaction: the rule's
/// cursor (inside `payload`) advances if and only if every occurrence is written. `due_through` is
/// the client's server date (3.2.6 on; older builds sent the last occurrence's date), the only date
/// the server sees, and only to refuse one past tomorrow.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MaterializeRecurringRequest {
    pub id: Uuid,
    pub project_id: Uuid,
    pub expected_version: i64,
    /// The `iv` of the rule payload this claim was built on (backlog 0.901). When set, the server writes
    /// nothing unless that is still the stored payload (409 `RECURRING_STALE`): a `version` held across
    /// a restore can be reached again over another payload, an `iv` cannot. Builds before 3.9.0 send none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_iv: Option<String>,
    pub payload: EncryptedPair,
    pub due_through: Date,
    pub occurrences: Vec<CreatableExpense>,
}

/// Rewrites a project's rows into the format of docs/plans/participant-links-encryption.md, in one
/// transaction. Refused (409 `PROJECT_STALE`) when `expected_data_version` is no longer the
/// project's: the client re-syncs and rebuilds.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ConvertProject {
    pub project_id: Uuid,
    pub expected_data_version: i64,
    /// Each one's `author_id` and `payments` rows go.
    pub expenses: Vec<ConvertedRow<i32>>,
    /// Each one's `author_id` and participant rows go.
    pub recurring: Vec<ConvertedRule>,
    /// Rewritten with the actor inside.
    pub history: Vec<ConvertedRow<i64>>,
    /// The newest history row the client read. Every row up to it loses its actor columns: those
    /// it did not rewrite are past the history read's cap and never shown again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history_through: Option<i64>,
    /// Checked against `projects.claim_verifier`: rewriting history needs the key, not just the id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_token: Option<Vec<u8>>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ConvertedRow<Id> {
    pub id: Id,
    pub payload: EncryptedPair,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ConvertedRule {
    pub id: Uuid,
    pub expected_version: i64,
    pub payload: EncryptedPair,
}

/// Expenses per `ConvertProject` call. A larger project converts over several.
pub const MAX_CONVERTED_EXPENSES: usize = 500;

/// Bounds one materialization's transaction. A longer catch-up is several calls, each advancing
/// the cursor by at most this many occurrences.
pub const MAX_OCCURRENCES_PER_CALL: usize = 50;

pub const MAX_RECURRING_PER_PROJECT: i64 = 50;

#[derive(Debug, PartialEq, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Payment {
    pub id: i32,
    pub expense_id: i32,
    pub user_id: i32,
    pub payload: EncryptedPair,
    pub created_at: DateTime,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NewPayment {
    pub expense_id: i32,
    pub user_id: i32,
    pub payload: EncryptedPair,
}

// Balance / summary: computed client-side after decryption.

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UserBalance<K = i32> {
    pub amount: f64,
    pub user_id: K,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UserBalanceComputation {
    pub amount: f64,
    pub remaining_amount: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ReimbursementSuggestion<K = i32> {
    pub amount: f64,
    pub user_id_debtor: K,
    pub user_id_payer: K,
}

#[cfg(test)]
mod tests {
    use super::{
        budget_total_in, Budgets, DatedBudget,
        convert_to_project, cross_rate, is_valid_amount, is_valid_rate, pad_json, sums_to_total, to_cents, MAX_AMOUNT,
        ExpensePayload, ExpenseShare, HashMap, HistoryAction, HistoryEntity, HistoryPayload,
        ProjectPayload, ProjectStatus, UserPayload, CURRENCIES, MAX_EXCHANGE_RATE,
    };
    use crate::time::Date;

    /// `Friend` as 3.7.0 and 3.8.0 declare it (v3.7.0, foundations9): no `deny_unknown_fields`.
    #[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
    #[serde(rename_all = "camelCase")]
    struct FriendOf380 {
        id: uuid::Uuid,
        account_id: uuid::Uuid,
        email: String,
        public_key: Option<Vec<u8>>,
        #[serde(default)]
        kem_public_key: Option<Vec<u8>>,
    }

    #[test]
    fn a_friend_without_an_identity_key_is_served_as_before_and_one_with_it_reads_in_3_8_0() {
        let id = uuid::Uuid::from_u128(1);
        let account_id = uuid::Uuid::from_u128(2);
        let older = FriendOf380 { id, account_id, email: "a@b.c".into(), public_key: Some(vec![1; 32]), kem_public_key: Some(vec![2; 4]) };
        let none = super::Friend {
            id,
            account_id,
            email: "a@b.c".into(),
            public_key: Some(vec![1; 32]),
            kem_public_key: Some(vec![2; 4]),
            identity_public_key: None,
            keys_sig: None,
            ..Default::default()
        };
        assert_eq!(serde_json::to_string(&none).unwrap(), serde_json::to_string(&older).unwrap());
        assert_eq!(serde_json::from_str::<super::Friend>(&serde_json::to_string(&older).unwrap()).unwrap(), none);

        let with = super::Friend { identity_public_key: Some(vec![3; 4]), keys_sig: Some(vec![4; 4]), ..none };
        let wire = serde_json::to_string(&with).unwrap();
        assert!(wire.contains(r#""identityPublicKey":[3,3,3,3],"keysSig":[4,4,4,4]"#), "{wire}");
        assert_eq!(serde_json::from_str::<FriendOf380>(&wire).unwrap(), older);
        assert_eq!(serde_json::from_str::<super::Friend>(&wire).unwrap(), with);
    }

    /// What 3.2.6 sends to the endpoints whose fields phase C removed (audit 2026-10-19).
    #[test]
    fn the_requests_of_3_2_6_still_deserialise() {
        let login: super::LoginPayload =
            serde_json::from_str(r#"{"email":"a@b.c","proof":[1],"upgrade":null,"lang":"fr"}"#).unwrap();
        assert_eq!(login.proof, vec![1]);

        let push: super::RegisterPushToken =
            serde_json::from_str(r#"{"platform":"ios","token":"ab","lang":"fr"}"#).unwrap();
        assert_eq!(push.token, "ab");

        let verify: super::VerifyEmailPayload = serde_json::from_str(r#"{"token":"t","proof":[1]}"#).unwrap();
        assert_eq!(verify.proof, vec![1]);
        let without: super::VerifyEmailPayload = serde_json::from_str(r#"{"token":"t"}"#).unwrap();
        assert!(without.proof.is_empty(), "refused as outdated, not as a decode failure");
    }

    /// A 3.7.0 or 3.8.0 reset request and rotation (backlog 0.761): read with no identity field and
    /// written back byte for byte, so the replay hash of one queued before the deploy is unchanged.
    #[test]
    fn a_key_change_from_a_build_below_f2a_reads_and_writes_as_before() {
        let reset = r#"{"token":"t","newProof":[1],"newKdfSalt":[2],"amkWrap":{"ct":"a","iv":"b"},"displayName":{"ct":"c","iv":"d"},"privateKey":{"ct":"e","iv":"f"},"kemPrivateKey":{"ct":"g","iv":"h"},"keys":{"publicKey":[3],"kemPublicKey":[4]},"lang":"fr","expectedAmkEpoch":1}"#;
        let read: super::RequestReset = serde_json::from_str(reset).unwrap();
        assert_eq!(read.identity.whole(), Ok(None));
        assert_eq!(serde_json::to_string(&read).unwrap(), reset);

        let rotation = r#"{"displayName":{"ct":"c","iv":"d"},"preferences":null,"paymentMethods":null,"privateKey":null,"escrow":[],"friendLabels":[],"kemPrivateKey":null,"newKeypair":null,"memberKeys":null,"drained":[],"friendPins":null}"#;
        let read: super::AccountRotation = serde_json::from_str(rotation).unwrap();
        assert_eq!(read.identity.whole(), Ok(None));
        assert_eq!(serde_json::to_string(&read).unwrap(), rotation);

        let key = super::IdentityKey { identity_wrap: super::EncryptedPair { ct: "v2:x".into(), iv: "v2:y".into() }, identity_public_key: vec![5], keys_sig: vec![6] };
        let with: super::AccountRotation =
            serde_json::from_value(serde_json::json!({"displayName":{"ct":"c","iv":"d"},"escrow":[],"friendLabels":[],"identityWrap":{"ct":"v2:x","iv":"v2:y"},"identityPublicKey":[5],"keysSig":[6]})).unwrap();
        assert_eq!(with.identity.whole(), Ok(Some(key.clone())));
        assert_eq!(super::IdentityKeyFields::from(key), with.identity);
        let id = "00000000-0000-4000-8000-00000000000a";
        let full: super::AccountRotation = serde_json::from_value(serde_json::json!({
            "displayName":{"ct":"c","iv":"d"},"escrow":[{"id":id,"wrap":{"ct":"e","iv":"f"}}],"friendLabels":[{"id":id}],
            "memberKeys":[{"projectId":id,"memberKey":{"ct":"g","iv":"h"}}],"drained":[{"projectId":id,"keyEpoch":3}],
            "newKeypair":{"publicKey":[7],"kemPublicKey":[8]},"identityWrap":{"ct":"v2:x","iv":"v2:y"},"identityPublicKey":[5],"keysSig":[6]})).unwrap();
        assert_eq!((full.escrow[0].id.to_string(), full.drained[0].key_epoch, full.member_keys.map(|m| m.len())), (id.to_string(), 3, Some(1)));
        assert_eq!(full.identity, with.identity, "through serde's flatten buffer beside every other field");
        let partial: super::RequestReset = serde_json::from_str(&reset.replace(r#""lang""#, r#""keysSig":[6],"lang""#)).unwrap();
        assert_eq!(partial.identity.whole(), Err(super::PartialIdentityKey), "one of the three is refused, not read as an older build");
    }

    const PAIR: &str = r#""payload":{"ct":"","iv":""}"#;

    #[test]
    fn a_project_creation_without_an_id_reads_as_before_and_sends_none() {
        let older: super::CreatableProject = serde_json::from_str(&format!("{{{PAIR}}}")).unwrap();
        assert_eq!(older.id, None);
        let null: super::CreatableProject = serde_json::from_str(&format!(r#"{{"id":null,{PAIR}}}"#)).unwrap();
        assert_eq!(null.id, None);
        assert!(!serde_json::to_string(&older).unwrap().contains("\"id\""));
    }

    #[test]
    fn a_project_creation_reads_its_id_in_the_canonical_form_only() {
        let canonical = "0f8e2c4a-6b1d-4e3f-9a7b-5c2d1e0f3a4b";
        let read: super::CreatableProject =
            serde_json::from_str(&format!(r#"{{"id":"{canonical}",{PAIR}}}"#)).unwrap();
        assert_eq!(read.id.unwrap().to_string(), canonical);
        assert!(serde_json::to_string(&read).unwrap().contains(&format!(r#""id":"{canonical}""#)));

        for other in [
            "0F8E2C4A-6B1D-4E3F-9A7B-5C2D1E0F3A4B",
            "0f8e2c4a6b1d4e3f9a7b5c2d1e0f3a4b",
            "{0f8e2c4a-6b1d-4e3f-9a7b-5c2d1e0f3a4b}",
            "urn:uuid:0f8e2c4a-6b1d-4e3f-9a7b-5c2d1e0f3a4b",
            " 0f8e2c4a-6b1d-4e3f-9a7b-5c2d1e0f3a4b",
        ] {
            let refused = serde_json::from_str::<super::CreatableProject>(&format!(r#"{{"id":"{other}",{PAIR}}}"#));
            assert!(refused.is_err(), "{other} was read");
        }
    }

    const NON_CANONICAL: [&str; 4] = [
        "0F8E2C4A-6B1D-4E3F-9A7B-5C2D1E0F3A4B",
        "0f8e2c4a6b1d4e3f9a7b5c2d1e0f3a4b",
        "{0f8e2c4a-6b1d-4e3f-9a7b-5c2d1e0f3a4b}",
        "urn:uuid:0f8e2c4a-6b1d-4e3f-9a7b-5c2d1e0f3a4b",
    ];

    #[test]
    fn creations_read_their_entity_id_in_the_canonical_form_only_and_send_none_without_one() {
        use uuid::Uuid;
        let canonical = "0f8e2c4a-6b1d-4e3f-9a7b-5c2d1e0f3a4b";
        let pid = "11111111-2222-4333-8444-555555555555";
        let pair = r#""payload":{"ct":"","iv":""}"#;
        let user = |id: &str| format!(r#"{{{pair},"projectId":"{pid}"{id}}}"#);
        let history = |id: &str| format!(r#"{{{pair}{id}}}"#);
        let expense = |id: &str| format!(r#"{{"projectId":"{pid}",{pair}{id}}}"#);
        let rule = |id: &str| format!(r#"{{"projectId":"{pid}",{pair}{id}}}"#);

        let read_user = |id: &str| serde_json::from_str::<super::CreatableUser>(&user(id)).map(|u| u.eid);
        let read_history = |id: &str| serde_json::from_str::<super::HistoryContext>(&history(id)).map(|h| h.eid);
        let read_expense = |id: &str| serde_json::from_str::<super::CreatableExpense>(&expense(id)).map(|e| e.client_op_id);
        let read_rule = |id: &str| serde_json::from_str::<super::CreatableRecurringExpense>(&rule(id)).map(|r| r.id);
        let read_batch = |id: &str| match serde_json::from_str::<super::CreatableUserBatch>(&format!("[{}]", user(id))) {
            Ok(super::CreatableUserBatch::Multiple(v)) => Ok(v[0].eid),
            Ok(super::CreatableUserBatch::Single(u)) => Ok(u.eid),
            Err(e) => Err(e),
        };

        let expected = Uuid::parse_str(canonical).unwrap();
        for (key, read) in [
            ("eid", &read_user as &dyn Fn(&str) -> serde_json::Result<Option<Uuid>>),
            ("eid", &read_batch),
            ("eid", &read_history),
            ("clientOpId", &read_expense),
            ("id", &read_rule),
        ] {
            assert_eq!(read("").unwrap(), None, "{key} absent");
            assert_eq!(read(&format!(r#","{key}":null"#)).unwrap(), None, "{key} null");
            assert_eq!(read(&format!(r#","{key}":"{canonical}""#)).unwrap(), Some(expected), "{key}");
            for other in NON_CANONICAL {
                assert!(read(&format!(r#","{key}":"{other}""#)).is_err(), "{key}: {other} was read");
            }
        }

        let user = super::CreatableUser { payload: super::EncryptedPair::default(), project_id: Uuid::nil(), eid: None };
        assert!(!serde_json::to_string(&user).unwrap().contains("eid"));
        let with = super::CreatableUser { eid: Some(expected), ..user };
        assert!(serde_json::to_string(&with).unwrap().contains(&format!(r#""eid":"{canonical}""#)));
        let history = super::HistoryContext { actor_user_id: None, payload: super::EncryptedPair::default(), eid: None };
        assert_eq!(serde_json::to_string(&history).unwrap(), r#"{"payload":{"ct":"","iv":""}}"#);
        let rule = super::CreatableRecurringExpense {
            id: None,
            project_id: Uuid::nil(),
            author_id: None,
            participant_ids: vec![],
            payload: super::EncryptedPair::default(),
            history: None,
        };
        assert!(!serde_json::to_string(&rule).unwrap().contains(r#""id""#));
    }

    fn same_bytes<T: serde::Serialize + serde::de::DeserializeOwned>(json: &str) -> T {
        let read: T = serde_json::from_str(json).unwrap();
        assert_eq!(serde_json::to_string(&read).unwrap(), json, "sent differently once read");
        read
    }

    /// The writes as 3.2.10 and 3.4.0 send them, the same shapes in both builds: they name no
    /// revision and no entity id, and a write that names none goes out in the same bytes.
    #[test]
    fn the_writes_of_3_2_10_and_3_4_0_name_no_revision_and_keep_their_bytes() {
        let pid = "11111111-2222-4333-8444-555555555555";
        let pair = r#"{"ct":"Y3Q=","iv":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"}"#;
        let history = format!(r#"{{"payload":{pair}}}"#);

        let project: super::EditableProject = same_bytes(&format!(
            r#"{{"id":"{pid}","payload":{pair},"history":{history},"expectedIv":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"}}"#
        ));
        let status: super::EditableProject = same_bytes(&format!(r#"{{"id":"{pid}","status":"closed","notifyClosed":true}}"#));
        let user: super::EditableUser = same_bytes(&format!(r#"{{"id":4,"projectId":"{pid}","payload":{pair}}}"#));
        let users: Vec<super::EditableUser> = same_bytes(&format!(r#"[{{"id":4,"projectId":"{pid}","payload":{pair}}}]"#));
        let expense: super::EditableExpense = same_bytes(&format!(
            r#"{{"id":9,"projectId":"{pid}","authorId":null,"payload":{pair},"payers":[],"debtors":[],"history":{history}}}"#
        ));
        let row_expense: super::EditableExpense = same_bytes(&format!(
            r#"{{"id":9,"projectId":"{pid}","authorId":4,"payload":{pair},"payers":[{{"userId":4,"payload":{pair}}}],"debtors":[{{"userId":4,"payload":{pair}}}]}}"#
        ));
        let delete: super::DeleteExpenseRequest = same_bytes(&format!(r#"{{"id":9,"projectId":"{pid}","history":{history}}}"#));
        let commit: super::CommitRotation = same_bytes(&format!(
            r#"{{"projectId":"{pid}","rotationId":"{pid}","newVerifier":[1],"escrow":{pair},"amkEpoch":0,"memberKey":null,"boxes":[],"remove":[],"quarantine":[],"history":null}}"#
        ));

        assert_eq!((project.expected_rev, status.expected_rev), (None, None));
        assert_eq!((user.expected_rev, user.eid), (None, None));
        assert_eq!((users[0].expected_rev, users[0].eid), (None, None));
        assert_eq!((expense.expected_rev, expense.eid, row_expense.expected_rev), (None, None, None));
        assert_eq!((delete.expected_rev, delete.eid), (None, None));
        assert_eq!(commit.hidden_user_id, None);
    }

    #[test]
    fn a_write_names_its_revision_and_the_entity_id_in_the_canonical_form_only() {
        let pid = "11111111-2222-4333-8444-555555555555";
        let eid = "0f8e2c4a-6b1d-4e3f-9a7b-5c2d1e0f3a4b";
        let pair = r#""payload":{"ct":"","iv":""}"#;
        let user: super::EditableUser =
            same_bytes(&format!(r#"{{"id":4,"projectId":"{pid}",{pair},"expectedRev":3,"eid":"{eid}"}}"#));
        assert_eq!((user.expected_rev, user.eid.map(|e| e.to_string())), (Some(3), Some(eid.to_string())));
        let delete: super::DeleteExpenseRequest = same_bytes(&format!(r#"{{"id":9,"projectId":"{pid}","expectedRev":1}}"#));
        assert_eq!((delete.expected_rev, delete.eid), (Some(1), None));
        for other in NON_CANONICAL {
            let refused = serde_json::from_str::<super::EditableExpense>(&format!(
                r#"{{"id":9,"projectId":"{pid}",{pair},"expectedRev":1,"eid":"{other}"}}"#
            ));
            assert!(refused.is_err(), "{other} was read");
        }
    }

    /// What 3.4.0 reads a served row into, field for field (`git show v1.24.14`): the revision and
    /// the entity id are fields it does not know, which serde passes over.
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    #[allow(dead_code)]
    struct User340 {
        id: i32,
        payload: super::EncryptedPair,
        created_at: Option<super::DateTime>,
        #[serde(default)]
        claimed: bool,
        #[serde(default)]
        claim_label: Option<super::EncryptedPair>,
        #[serde(default)]
        payment_methods: Option<super::EncryptedPair>,
        #[serde(default)]
        admin: bool,
        #[serde(default)]
        distinctions: Option<super::EncryptedPair>,
    }

    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    #[allow(dead_code)]
    struct Expense340 {
        id: i32,
        #[serde(default)]
        author_id: Option<i32>,
        project_id: uuid::Uuid,
        created_at: super::DateTime,
        payload: super::EncryptedPair,
    }

    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    #[allow(dead_code)]
    struct Project340 {
        id: uuid::Uuid,
        payload: super::EncryptedPair,
        status: super::ProjectStatus,
        created_at: super::DateTime,
        #[serde(default)]
        has_admin: bool,
        #[serde(default)]
        key_lifecycle: bool,
        #[serde(default)]
        key_epoch: i32,
        #[serde(default)]
        has_creator_proof: bool,
        #[serde(default)]
        read_only: bool,
    }

    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    #[allow(dead_code)]
    struct History340 {
        id: i64,
        project_id: uuid::Uuid,
        actor_user_id: Option<i32>,
        action: super::HistoryAction,
        entity: super::HistoryEntity,
        entity_id: Option<i32>,
        payload: super::EncryptedPair,
        created_at: super::DateTime,
    }

    #[test]
    fn a_served_row_carries_its_revision_and_entity_id_which_a_build_before_ignores() {
        use uuid::Uuid;
        let eid = Uuid::parse_str("0f8e2c4a-6b1d-4e3f-9a7b-5c2d1e0f3a4b").unwrap();
        let user = super::User { id: 4, rev: Some(3), eid: Some(eid), ..super::User::default() };
        let expense = super::Expense { chain: None,
            id: 9,
            author_id: None,
            project_id: Uuid::nil(),
            created_at: super::DateTime::EPOCH,
            payload: super::EncryptedPair::default(),
            rev: Some(2),
            eid: Some(eid),
        };
        let project = super::ProjectDto { chain: None,
            id: eid,
            payload: super::EncryptedPair::default(),
            status: ProjectStatus::Ongoing,
            created_at: super::DateTime::EPOCH,
            has_admin: false,
            key_lifecycle: false,
            key_epoch: 0,
            has_creator_proof: false,
            read_only: false,
            rev: Some(5),
        };
        let entry = super::HistoryEntry { chain: None,
            id: 1,
            project_id: Uuid::nil(),
            actor_user_id: None,
            actor_account_id: None,
            action: HistoryAction::Updated,
            entity: HistoryEntity::Project,
            entity_id: None,
            payload: super::EncryptedPair::default(),
            created_at: super::DateTime::EPOCH,
            eid: Some(eid),
        };

        let user_json = serde_json::to_value(&user).unwrap();
        let expense_json = serde_json::to_value(&expense).unwrap();
        let project_json = serde_json::to_value(&project).unwrap();
        let entry_json = serde_json::to_value(&entry).unwrap();
        assert_eq!((user_json["rev"].as_i64(), user_json["eid"].as_str()), (Some(3), Some(eid.to_string().as_str())));
        assert_eq!((expense_json["rev"].as_i64(), expense_json["eid"].as_str()), (Some(2), Some(eid.to_string().as_str())));
        assert_eq!(project_json["rev"].as_i64(), Some(5));
        assert_eq!(entry_json["eid"].as_str(), Some(eid.to_string().as_str()));

        serde_json::from_value::<User340>(user_json.clone()).unwrap();
        serde_json::from_value::<Expense340>(expense_json.clone()).unwrap();
        serde_json::from_value::<Project340>(project_json.clone()).unwrap();
        serde_json::from_value::<History340>(entry_json.clone()).unwrap();

        assert_eq!(serde_json::from_value::<super::User>(user_json.clone()).unwrap(), user);
        assert_eq!(serde_json::from_value::<super::Expense>(expense_json.clone()).unwrap(), expense);
        assert_eq!(serde_json::from_value::<super::ProjectDto>(project_json.clone()).unwrap(), project);
    }

    /// A server rolled back to 1.24.14 serves neither field, and a cache filled before this build
    /// holds neither: both read as unknown, never as a revision.
    #[test]
    fn a_row_served_without_a_revision_reads_as_unknown() {
        let mut user = serde_json::to_value(super::User { rev: Some(3), ..super::User::default() }).unwrap();
        user.as_object_mut().unwrap().retain(|k, _| k != "rev" && k != "eid");
        let user: super::User = serde_json::from_value(user).unwrap();
        assert_eq!((user.rev, user.eid), (None, None));

        let pid = "11111111-2222-4333-8444-555555555555";
        let created = serde_json::to_string(&super::DateTime::EPOCH).unwrap();
        let expense: super::Expense =
            serde_json::from_str(&format!(r#"{{"id":9,"projectId":"{pid}","createdAt":{created},"payload":{{"ct":"","iv":""}}}}"#)).unwrap();
        assert_eq!((expense.rev, expense.eid), (None, None));
        let project: super::ProjectDto = serde_json::from_str(&format!(
            r#"{{"id":"{pid}","payload":{{"ct":"","iv":""}},"status":"ongoing","createdAt":{created}}}"#
        ))
        .unwrap();
        assert_eq!(project.rev, None);

        for other in NON_CANONICAL {
            let served = format!(r#"{{"id":9,"projectId":"{pid}","createdAt":{created},"payload":{{"ct":"","iv":""}},"rev":1,"eid":"{other}"}}"#);
            assert!(serde_json::from_str::<super::Expense>(&served).is_err(), "{other} was read");
        }
    }

    #[test]
    fn an_expense_type_parses_back_from_its_wire_name_and_an_unknown_one_does_not() {
        use super::ExpenseType;
        for t in [ExpenseType::Expense, ExpenseType::Transfer, ExpenseType::Gain] {
            assert_eq!(ExpenseType::parse(t.as_str()), Some(t));
        }
        assert_eq!(ExpenseType::parse("refund"), None);
    }

    #[test]
    fn to_cents_quantises_plain_values() {
        assert_eq!(to_cents(0.0), 0);
        assert_eq!(to_cents(10.0), 1000);
        assert_eq!(to_cents(33.33), 3333);
        assert_eq!(to_cents(99999.99), 9999999);
        assert_eq!(to_cents(1_000_000.99), 100_000_099);
    }

    #[test]
    fn to_cents_absorbs_float_drift() {
        // 0.1 + 0.2 == 0.30000000000000004
        assert_eq!(to_cents(0.1 + 0.2), 30);
        // 33.33 + 33.33 + 33.34 == 100.00000000000001
        assert_eq!(to_cents(33.33 + 33.33 + 33.34), 10000);
    }

    #[test]
    fn to_cents_saturates_instead_of_panicking() {
        // A tampered payload decrypts to whatever it wants - the cast must not be UB or a panic.
        assert_eq!(to_cents(f64::NAN), 0);
        assert_eq!(to_cents(f64::INFINITY), i64::MAX);
        assert_eq!(to_cents(f64::NEG_INFINITY), i64::MIN);
    }

    #[test]
    fn sums_to_total_accepts_an_exact_split() {
        assert!(sums_to_total(100.0, [50.0, 50.0]));
        assert!(sums_to_total(100.0, [100.0]));
        assert!(sums_to_total(100.0, [33.33, 33.33, 33.34]));
    }

    #[test]
    fn sums_to_total_rejects_a_one_cent_gap() {
        assert!(!sums_to_total(100.0, [50.0, 49.99]));
        assert!(!sums_to_total(100.0, [50.0, 50.01]));
        assert!(!sums_to_total(100.0, [33.33, 33.33, 33.33]));
    }

    #[test]
    fn sums_to_total_ignores_sub_cent_noise() {
        assert!(sums_to_total(100.0, [99.999999]));
        assert!(sums_to_total(100.0, [0.1, 0.2, 99.7]));
    }

    #[test]
    fn sums_to_total_rejects_the_reported_scenario() {
        // 100 total, two payers at 60, two debtors at 70.
        assert!(!sums_to_total(100.0, [60.0, 60.0]));
        assert!(!sums_to_total(100.0, [70.0, 70.0]));
    }

    #[test]
    fn sums_to_total_on_an_empty_side() {
        assert!(sums_to_total(0.0, []));
        assert!(!sums_to_total(10.0, []));
    }

    #[test]
    fn sums_to_total_does_not_drift_over_many_rows() {
        let rows = vec![0.01; 100];
        assert!(sums_to_total(1.0, rows));
    }

    #[test]
    fn sums_to_total_rejects_saturated_cents_that_would_wrap_onto_the_total() {
        assert!(!sums_to_total(0.0, [1e300, 1e300, 0.02]));
        assert!(!sums_to_total(0.0, [f64::NEG_INFINITY, f64::NEG_INFINITY]));
    }

    #[test]
    fn an_amount_is_valid_only_when_finite_and_within_the_bound() {
        assert!(is_valid_amount(0.0));
        assert!(is_valid_amount(-12.5));
        assert!(is_valid_amount(MAX_AMOUNT));
        assert!(!is_valid_amount(MAX_AMOUNT * 1.01));
        assert!(!is_valid_amount(-MAX_AMOUNT * 1.01));
        assert!(!is_valid_amount(f64::NAN));
        assert!(!is_valid_amount(f64::INFINITY));
    }

    #[test]
    fn test_history_action_serde() {
        assert_eq!(serde_json::to_string(&HistoryAction::Created).unwrap(), "\"created\"");
        assert_eq!(serde_json::to_string(&HistoryAction::Updated).unwrap(), "\"updated\"");
        assert_eq!(serde_json::to_string(&HistoryAction::Deleted).unwrap(), "\"deleted\"");
        let rt: HistoryAction = serde_json::from_str("\"created\"").unwrap();
        assert_eq!(rt, HistoryAction::Created);
    }

    #[test]
    fn test_history_entity_serde() {
        assert_eq!(serde_json::to_string(&HistoryEntity::Expense).unwrap(), "\"expense\"");
        assert_eq!(serde_json::to_string(&HistoryEntity::Project).unwrap(), "\"project\"");
        let rt: HistoryEntity = serde_json::from_str("\"project\"").unwrap();
        assert_eq!(rt, HistoryEntity::Project);
    }

    fn ecb_table() -> HashMap<String, f64> {
        // Real values from the 2026-09-04 publication.
        [("EUR", 1.0), ("USD", 1.1622), ("GBP", 0.85898), ("JPY", 181.59)]
            .into_iter()
            .map(|(c, r)| (c.to_string(), r))
            .collect()
    }

    #[test]
    fn convert_rounds_to_the_cent() {
        assert_eq!(convert_to_project(135.0, 0.860437), 116.16);
        assert_eq!(convert_to_project(0.005, 1.0), 0.01);
        assert_eq!(convert_to_project(10.0, 1.0), 10.0);
    }

    /// The whole point of converting the total and not the shares: whatever the rate, the converted
    /// total is a whole number of cents, so `distribute` can always split it exactly.
    #[test]
    fn converted_total_is_always_a_whole_number_of_cents() {
        for rate in [0.85898, 1.1622, 181.59, 0.000001, 1e9] {
            for amount in [1.0, 33.33, 135.0, 999999.99] {
                let converted = convert_to_project(amount, rate);
                assert_eq!(
                    converted,
                    to_cents(converted) as f64 / 100.0,
                    "amount {amount} rate {rate} did not land on a cent"
                );
            }
        }
    }

    #[test]
    fn cross_rate_round_trips_through_eur() {
        let t = ecb_table();
        let there = cross_rate(&t, "EUR", "USD").unwrap();
        let back = cross_rate(&t, "USD", "EUR").unwrap();
        assert_eq!(there, 1.1622);
        assert!((there * back - 1.0).abs() < 1e-12);
    }

    /// Neither leg is EUR - the quotient is the only way to get there.
    #[test]
    fn cross_rate_between_two_non_eur_currencies() {
        let t = ecb_table();
        let rate = cross_rate(&t, "GBP", "JPY").unwrap();
        assert!((rate - (181.59 / 0.85898)).abs() < 1e-9);
    }

    #[test]
    fn cross_rate_rejects_unknown_currency() {
        let t = ecb_table();
        assert!(cross_rate(&t, "EUR", "XXX").is_none());
        assert!(cross_rate(&t, "XXX", "EUR").is_none());
    }

    #[test]
    fn cross_rate_rejects_a_poisoned_table() {
        for bad in [f64::NAN, f64::INFINITY, 0.0, -1.0] {
            let mut t = ecb_table();
            t.insert("USD".to_string(), bad);
            assert!(cross_rate(&t, "EUR", "USD").is_none(), "accepted {bad}");
            assert!(cross_rate(&t, "USD", "EUR").is_none(), "accepted {bad} as the source");
        }
    }

    #[test]
    fn rate_validation_bounds() {
        assert!(is_valid_rate(1.0));
        assert!(is_valid_rate(0.000001));
        assert!(is_valid_rate(MAX_EXCHANGE_RATE));
        assert!(!is_valid_rate(0.0));
        assert!(!is_valid_rate(-1.0));
        assert!(!is_valid_rate(f64::NAN));
        assert!(!is_valid_rate(f64::INFINITY));
        assert!(!is_valid_rate(MAX_EXCHANGE_RATE * 10.0));
    }

    /// A blob written before multi-currency existed must still open, and must read as
    /// "no conversion" rather than failing the whole expense.
    #[test]
    fn expense_payload_without_currency_fields_still_deserialises() {
        let old = r#"{"name":"Pizza","amount":30.0,"expenseType":"expense","date":"2026-09-01"}"#;
        let p: ExpensePayload = serde_json::from_str(old).unwrap();
        assert_eq!(p.amount, 30.0);
        assert!(p.source_currency.is_none());
        assert!(p.source_amount.is_none());
        assert!(p.rate.is_none());
    }

    /// And an expense with no conversion must not grow the three keys - the ciphertext length is
    /// observable, so a same-currency expense has to stay byte-identical to what it was.
    #[test]
    fn expense_payload_omits_currency_fields_when_absent() {
        let p = ExpensePayload {
            name: "Pizza".to_string(),
            amount: 30.0,
            expense_type: "expense".to_string(),
            date: "2026-09-01".to_string(),
            description: None,
            category: None,
            source_currency: None,
            source_amount: None,
            rate: None,
            recurring_id: None,
            estimate: false,
            author_id: None,
            shares: None,
            extra: Default::default(),
        };
        let json = serde_json::to_string(&p).unwrap();
        assert!(!json.contains("sourceCurrency"), "{json}");
        assert!(!json.contains("sourceAmount"), "{json}");
        assert!(!json.contains("rate"), "{json}");
        assert!(!json.contains("recurringId"), "{json}");
        assert!(!json.contains("estimate"), "{json}");
    }

    #[test]
    fn expense_payload_round_trips_with_currency_fields() {
        let p = ExpensePayload {
            name: "Diner".to_string(),
            amount: 116.16,
            expense_type: "expense".to_string(),
            date: "2026-09-01".to_string(),
            description: None,
            category: None,
            source_currency: Some("USD".to_string()),
            source_amount: Some(135.0),
            rate: Some(0.860437),
            recurring_id: None,
            estimate: false,
            author_id: None,
            shares: None,
            extra: Default::default(),
        };
        let json = serde_json::to_string(&p).unwrap();
        assert!(json.contains("\"sourceCurrency\":\"USD\""), "{json}");
        let rt: ExpensePayload = serde_json::from_str(&json).unwrap();
        assert_eq!(rt.source_amount, Some(135.0));
        assert_eq!(rt.rate, Some(0.860437));
        assert_eq!(rt.amount, 116.16);
    }

    #[test]
    fn currency_list_is_sane() {
        assert_eq!(CURRENCIES[0].code, "EUR", "EUR must lead - it is the base and the default");
        let codes: Vec<&str> = CURRENCIES.iter().map(|c| c.code).collect();
        let mut sorted = codes[1..].to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted, codes[1..], "must be sorted and unique after EUR");
        assert!(!sorted.contains(&"EUR"));
        assert!(CURRENCIES.iter().all(|c| {
            c.code.len() == 3
                && c.code.chars().all(|ch| ch.is_ascii_uppercase())
                && !c.name.trim().is_empty()
        }));
        assert!(CURRENCIES.len() > 150, "{} currencies", CURRENCIES.len());
    }

    #[test]
    fn pad_json_doubles_from_256() {
        assert_eq!(pad_json("{}".to_string()), format!("{{}}{}", " ".repeat(254)));
        assert_eq!(pad_json("x".repeat(256)).len(), 256);
        assert_eq!(pad_json("x".repeat(257)).len(), 512);
        assert_eq!(pad_json("x".repeat(3000)).len(), 4096);
    }

    fn b64_len(bytes: usize) -> usize {
        bytes.div_ceil(3) * 4
    }

    #[test]
    fn the_v2_overhead_covers_every_plaintext_length() {
        let longest = (0..=70_000usize)
            .map(|plaintext| super::V2_MARKER.len() + b64_len(32 + plaintext + 16) - b64_len(plaintext + 16))
            .max()
            .unwrap();
        assert_eq!(longest, super::V2_CT_OVERHEAD);
    }

    #[test]
    fn a_padding_cap_leaves_a_v2_pair_its_overhead_and_a_v1_pair_none() {
        use super::{fits_padding_cap, EncryptedPair, V2_CT_OVERHEAD};
        let cap = super::MAX_PREFERENCES_LENGTH;
        let pair = |ct: String| EncryptedPair { ct, iv: "A".repeat(32) };
        assert!(fits_padding_cap(&pair("A".repeat(cap)), cap));
        assert!(!fits_padding_cap(&pair("A".repeat(cap + 1)), cap));
        assert!(fits_padding_cap(&pair(format!("v2:{}", "A".repeat(cap + V2_CT_OVERHEAD - 3))), cap));
        assert!(!fits_padding_cap(&pair(format!("v2:{}", "A".repeat(cap + V2_CT_OVERHEAD - 2))), cap));
        assert!(!fits_padding_cap(&EncryptedPair { ct: "A".into(), iv: "A".repeat(cap + 1) }, cap));
    }

    #[test]
    fn the_top_bucket_of_every_padding_cap_fits_as_v2() {
        for cap in [super::MAX_PREFERENCES_LENGTH, super::MAX_PAYMENT_METHODS_LENGTH, super::MAX_FRIEND_LABEL_LENGTH] {
            let top_bucket = cap / 4 * 3 - 16;
            assert!(b64_len(top_bucket + 16) <= cap);
            assert!(super::V2_MARKER.len() + b64_len(32 + top_bucket + 16) <= cap + super::V2_CT_OVERHEAD);
        }
    }

    #[test]
    fn a_padded_payload_parses() {
        let json = pad_json(r#"{"summary":"Edited","actorUserId":4}"#.to_string());
        let p: HistoryPayload = serde_json::from_str(&json).unwrap();
        assert_eq!(p.actor_user_id, Some(4));
    }

    /// Audit 2026-10-19 L5: the payload names its row the way the columns do.
    #[test]
    fn a_history_payload_carries_its_row() {
        let p = HistoryPayload {
            summary: "s".into(),
            actor_user_id: Some(1),
            action: Some(HistoryAction::Deleted),
            entity: Some(HistoryEntity::Expense),
            entity_id: Some(7),
            extra: Default::default(),
        };
        assert_eq!(
            serde_json::to_string(&p).unwrap(),
            r#"{"summary":"s","actorUserId":1,"action":"deleted","entity":"expense","entityId":7}"#
        );
    }

    /// SPEC 15.9.6: a project is born under the rule with the creation value, the writer gives an
    /// older one `true` and leaves any value already there, and only the creation value says the
    /// project never counted a gain the old way.
    #[test]
    fn the_gain_rule_at_creation_and_from_the_writer() {
        let created = ProjectPayload::new_project("T".into(), "EUR".into(), None);
        let mut without_secret = created.clone();
        without_secret.extra.remove(crate::CLAIM_TAG_SECRET);
        assert_eq!(serde_json::to_string(&without_secret).unwrap(), r#"{"name":"T","currency":"EUR","status":"ongoing","gainsDebitReceiver":"created"}"#);
        assert!(created.gains_debit_receiver() && !created.predates_gain_rule());
        let mut taken = created.clone();
        assert!(!taken.take_gain_rule());
        assert_eq!(serde_json::to_value(&taken).unwrap(), serde_json::to_value(&created).unwrap());

        let older = || ProjectPayload { name: "T".into(), currency: "EUR".into(), description: None, status: None, extra: Default::default() };
        for value in [None, Some(serde_json::Value::Null)] {
            let mut p = older();
            if let Some(v) = value.clone() {
                p.extra.insert(crate::GAINS_DEBIT_RECEIVER.into(), v);
            }
            assert!(p.predates_gain_rule(), "{value:?}");
            assert!(p.take_gain_rule(), "{value:?}");
            assert_eq!(p.extra.get(crate::GAINS_DEBIT_RECEIVER), Some(&serde_json::Value::Bool(true)));
            assert!(p.gains_debit_receiver() && p.predates_gain_rule(), "{value:?}");
        }
        for value in [serde_json::json!(true), serde_json::json!(false), serde_json::json!("garbled")] {
            let mut p = older();
            p.extra.insert(crate::GAINS_DEBIT_RECEIVER.into(), value.clone());
            assert!(!p.take_gain_rule(), "{value}");
            assert_eq!(p.extra.get(crate::GAINS_DEBIT_RECEIVER), Some(&value), "a value already there is never rewritten");
            assert!(p.predates_gain_rule(), "{value}");
        }
    }

    /// Backlog 25.18 S1: every project is born with its own secret, and the writer gives one to a
    /// project without a readable one, the device's pinned one if it has one, never replacing one
    /// already there.
    #[test]
    fn a_project_is_born_with_a_claim_tag_secret_and_the_writer_gives_one_where_none_reads() {
        let created = ProjectPayload::new_project("T".into(), "EUR".into(), None);
        let secret = created.claim_tag_secret().expect("born with one");
        assert_ne!(ProjectPayload::new_project("T".into(), "EUR".into(), None).claim_tag_secret(), Some(secret));
        let written = created.extra.get(crate::CLAIM_TAG_SECRET).and_then(serde_json::Value::as_str).unwrap();
        assert_eq!(written.len(), 43, "b64url of 32 bytes, no padding");
        let mut kept = created.clone();
        assert!(!kept.take_claim_tag_secret(Some([0x1c; 32])), "a secret already there is never replaced");
        assert_eq!(kept.claim_tag_secret(), Some(secret));

        let older = ProjectPayload { name: "T".into(), currency: "EUR".into(), description: None, status: None, extra: Default::default() };
        assert_eq!(older.claim_tag_secret(), None);
        let unreadable = [
            serde_json::json!(null),
            serde_json::json!(true),
            serde_json::json!("HBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBw="),
            serde_json::json!("HBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBx"),
            serde_json::json!("HBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc"),
            serde_json::json!("HBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHB+"),
        ];
        for value in [None].into_iter().chain(unreadable.into_iter().map(Some)) {
            let mut p = older.clone();
            if let Some(v) = value.clone() {
                p.extra.insert(crate::CLAIM_TAG_SECRET.into(), v);
                assert_eq!(p.claim_tag_secret(), None, "{value:?}");
            }
            let mut fresh = p.clone();
            assert!(fresh.take_claim_tag_secret(None), "{value:?}");
            assert!(fresh.claim_tag_secret().is_some_and(|s| s != [0x1c; 32]), "{value:?}");
            assert!(p.take_claim_tag_secret(Some([0x1c; 32])), "{value:?}");
            assert_eq!(p.claim_tag_secret(), Some([0x1c; 32]), "{value:?}: the pinned one written back");
        }
        let mut pinned = older.clone();
        pinned.extra.insert(crate::CLAIM_TAG_SECRET.into(), "HBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBw".into());
        assert_eq!(pinned.claim_tag_secret(), Some([0x1c; 32]));
        assert!(!pinned.take_claim_tag_secret(None));
    }

    /// A build that does not know the key keeps it through `extra` (participant-tag.md §2.1), as
    /// it keeps `gainsDebitReceiver`: here one older than `status` too.
    #[test]
    fn the_secret_survives_an_edit_by_an_older_project_payload() {
        #[derive(serde::Serialize, serde::Deserialize)]
        struct OlderProjectPayload {
            name: String,
            currency: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            description: Option<String>,
            #[serde(flatten)]
            extra: crate::Unknown,
        }
        let created = ProjectPayload::new_project("T".into(), "EUR".into(), None);
        let mut older: OlderProjectPayload = serde_json::from_str(&serde_json::to_string(&created).unwrap()).unwrap();
        older.name = "Renamed".into();
        older.description = Some("d".into());
        let back: ProjectPayload = serde_json::from_str(&crate::pad_json(serde_json::to_string(&older).unwrap())).unwrap();
        assert_eq!(back.name, "Renamed");
        assert_eq!(back.claim_tag_secret(), created.claim_tag_secret());
        assert!(back.claim_tag_secret().is_some());
    }

    /// Phase 1 of docs/plans/participant-links-encryption.md only reads the new fields: what it
    /// writes must stay byte-identical to the format every older client reads.
    #[test]
    fn payloads_without_the_new_fields_serialise_as_before() {
        let user = serde_json::to_string(&UserPayload { name: "Ann".into(), removed: false, extra: Default::default() }).unwrap();
        assert_eq!(user, r#"{"name":"Ann"}"#);
        let history = serde_json::to_string(&HistoryPayload { summary: "s".into(), actor_user_id: None, action: None, entity: None, entity_id: None, extra: Default::default() }).unwrap();
        assert_eq!(history, r#"{"summary":"s"}"#);
        let project = ProjectPayload { name: "T".into(), currency: "EUR".into(), description: None, status: None, extra: Default::default() };
        assert_eq!(serde_json::to_string(&project).unwrap(), r#"{"name":"T","currency":"EUR"}"#);
        let expense: ExpensePayload = serde_json::from_str(
            r#"{"name":"P","amount":1.0,"expenseType":"expense","date":"2026-10-01"}"#,
        )
        .unwrap();
        let json = serde_json::to_string(&expense).unwrap();
        assert!(!json.contains("authorId") && !json.contains("shares"), "{json}");
    }

    #[test]
    fn known_payloads_reserialise_byte_identical() {
        for json in [
            r#"{"name":"Diner","amount":116.16,"expenseType":"expense","date":"2026-09-01","description":"d","category":"Restauration","sourceCurrency":"USD","sourceAmount":135.0,"rate":0.860437,"estimate":true}"#,
            r#"{"name":"P","amount":1.0,"expenseType":"gain","date":"2026-10-01"}"#,
        ] {
            let p: ExpensePayload = serde_json::from_str(json).unwrap();
            assert!(p.extra.is_empty());
            assert_eq!(serde_json::to_string(&p).unwrap(), json);
        }
        let json = r#"{"name":"T","currency":"EUR","description":"x","status":"archived"}"#;
        let p: ProjectPayload = serde_json::from_str(json).unwrap();
        assert_eq!(serde_json::to_string(&p).unwrap(), json);
        let json = r#"{"language":"de"}"#;
        let p: crate::Preferences = serde_json::from_str(json).unwrap();
        assert_eq!(serde_json::to_string(&p).unwrap(), json);
    }

    #[test]
    fn only_the_personal_kind_is_personal() {
        let kind = |json: &str| serde_json::from_str::<ProjectPayload>(json).unwrap().is_personal();
        assert!(kind(r#"{"name":"Mes dépenses","currency":"EUR","kind":"personal"}"#));
        assert!(!kind(r#"{"name":"Corsica","currency":"EUR"}"#));
        assert!(!kind(r#"{"name":"Alice","currency":"EUR","kind":"direct"}"#), "a kind added later still decrypts");
        assert!(!kind(r#"{"name":"Odd","currency":"EUR","kind":true}"#));
    }

    #[test]
    fn budgets_round_trip_and_clearing_them_leaves_no_field() {
        let mut p: ProjectPayload =
            serde_json::from_str(r#"{"name":"Mes dépenses","currency":"EUR","kind":"personal"}"#).unwrap();
        assert_eq!(p.budgets(), Budgets::default());

        let set = Budgets { monthly: [("Nourriture".to_string(), 400.0)].into_iter().collect(), alert: true };
        p.set_budgets(&set);
        let json = serde_json::to_string(&p).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["budgets"], serde_json::json!({"monthly": {"Nourriture": 400.0}, "alert": true}));
        assert_eq!(serde_json::from_str::<ProjectPayload>(&json).unwrap().budgets(), set);

        p.set_budgets(&Budgets { monthly: Default::default(), alert: true });
        assert_eq!(serde_json::to_string(&p).unwrap(), r#"{"name":"Mes dépenses","currency":"EUR","kind":"personal"}"#);

        let odd: ProjectPayload = serde_json::from_str(r#"{"name":"X","currency":"EUR","budgets":"?"}"#).unwrap();
        assert_eq!(odd.budgets(), Budgets::default());
    }

    #[test]
    fn a_default_share_count_reads_as_1_unless_it_is_a_whole_number_from_1_to_99() {
        let p: ProjectPayload = serde_json::from_value(serde_json::json!({
            "name": "Lisbonne", "currency": "EUR",
            "defaultShares:1": 2, "defaultShares:2": 99, "defaultShares:3": 100, "defaultShares:4": 0,
            "defaultShares:5": 1.5, "defaultShares:6": -2, "defaultShares:7": 1e9, "defaultShares:8": "2",
            "defaultShares:9": null, "defaultShares:10": [2], "defaultShares:11": 4294967298u64,
            "defaultShares:+12": 3, "defaultShares:012": 3, "defaultShares:x": 3, "defaultShares:13": 2.0
        }))
        .unwrap();
        assert_eq!((p.default_shares(1), p.default_shares(2)), (2, 99));
        for row in 3..=13 {
            assert_eq!(p.default_shares(row), 1, "row {row}");
        }
        assert_eq!(p.default_shares(14), 1, "absent");
        assert_eq!(p.default_shares_map(), [(1, 2), (2, 99)].into_iter().collect());

        let old: ProjectPayload = serde_json::from_str(r#"{"name":"Corse","currency":"EUR"}"#).unwrap();
        assert!(old.default_shares_map().is_empty());
        assert_eq!(old.default_shares(1), 1);
    }

    #[test]
    fn a_count_of_1_or_out_of_range_is_written_as_no_key() {
        let mut p: ProjectPayload = serde_json::from_str(r#"{"name":"Corse","currency":"EUR"}"#).unwrap();
        p.set_default_shares(7, 2);
        p.set_default_shares(8, 3);
        let json = serde_json::to_value(&p).unwrap();
        assert_eq!((json["defaultShares:7"].clone(), json["defaultShares:8"].clone()), (serde_json::json!(2), serde_json::json!(3)));
        p.set_default_shares(7, 1);
        p.set_default_shares(8, 100);
        p.set_default_shares(9, 0);
        assert_eq!(serde_json::to_string(&p).unwrap(), r#"{"name":"Corse","currency":"EUR"}"#);
    }

    /// Plan personal-tracker-next.md B3: an edit in January leaves December, an end leaves both.
    #[test]
    fn the_carry_switch_is_a_month_or_nothing() {
        let mut p: ProjectPayload = serde_json::from_str(r#"{"name":"Mes dépenses","currency":"EUR"}"#).unwrap();
        assert_eq!(p.rollover_from(), None);
        p.set_rollover_from(Date::from_ymd_opt(2027, 1, 1));
        assert_eq!(p.rollover_from(), Date::from_ymd_opt(2027, 1, 1));
        assert_eq!(p.extra.get(crate::ROLLOVER_FROM), Some(&serde_json::json!("2027-01")));
        p.set_rollover_from(None);
        assert!(!p.extra.contains_key(crate::ROLLOVER_FROM));
        for hostile in [r#""2027-13""#, r#""soon""#, r#"202701"#, r#"true"#] {
            let p: ProjectPayload = serde_json::from_str(&format!(r#"{{"name":"x","currency":"EUR","rolloverFrom":{hostile}}}"#)).unwrap();
            assert_eq!(p.rollover_from(), None, "{hostile}");
        }
    }

    #[test]
    fn the_month_start_is_a_day_from_1_to_31_and_1_writes_nothing() {
        let mut p: ProjectPayload = serde_json::from_str(r#"{"name":"Mes dépenses","currency":"EUR"}"#).unwrap();
        assert_eq!(p.month_start(), 1);
        p.set_month_start(25);
        assert_eq!(p.month_start(), 25);
        p.set_month_start(1);
        assert!(!p.extra.contains_key(crate::MONTH_START));
        for hostile in [r#"0"#, r#"32"#, r#""25""#, r#"2.5"#, r#"-3"#] {
            let p: ProjectPayload = serde_json::from_str(&format!(r#"{{"name":"x","currency":"EUR","monthStart":{hostile}}}"#)).unwrap();
            assert_eq!(p.month_start(), 1, "{hostile}");
        }
    }

    #[test]
    fn a_budget_for_the_month_is_dated_and_a_later_edit_leaves_the_months_before() {
        let month = |y, m| Date::from_ymd_opt(y, m, 1).unwrap();
        let total = |p: &ProjectPayload, y, m| budget_total_in(&p.budget_totals(), month(y, m));
        let mut p: ProjectPayload = serde_json::from_str(r#"{"name":"Mes dépenses","currency":"EUR"}"#).unwrap();

        p.set_budget_total(month(2026, 12), None);
        assert!(!p.extra.contains_key("budgetTotal"), "no budget writes no field");
        p.set_budget_total(month(2026, 12), Some(1200.0));
        assert_eq!(serde_json::to_value(&p).unwrap()["budgetTotal"], serde_json::json!([{"from": "2026-12", "amount": 1200.0}]));
        p.set_budget_total(month(2027, 1), Some(1000.0));
        p.set_budget_total(month(2027, 3), None);

        assert_eq!(total(&p, 2026, 11), None);
        assert_eq!(total(&p, 2026, 12), Some(1200.0));
        assert_eq!(total(&p, 2027, 2), Some(1000.0));
        assert_eq!(total(&p, 2027, 3), None);
        p.set_budget_total(month(2027, 1), Some(900.0));
        assert_eq!((total(&p, 2026, 12), total(&p, 2027, 1), total(&p, 2027, 3)), (Some(1200.0), Some(900.0), Some(900.0)));
    }

    #[test]
    fn a_budget_a_member_wrote_wrong_is_left_out() {
        let p: ProjectPayload = serde_json::from_str(
            r#"{"name":"X","currency":"EUR","budgetTotal":[{"from":"2026-13","amount":5},{"from":"2026-11","amount":-1},{"from":"2026-10","amount":300},{"from":"2026-10","amount":400},"?",{"from":"26-12","amount":9}]}"#,
        )
        .unwrap();
        assert_eq!(p.budget_totals(), vec![DatedBudget { from: "2026-10".into(), amount: 300.0 }]);
        let odd: ProjectPayload = serde_json::from_str(r#"{"name":"X","currency":"EUR","budgetTotal":{"from":"2026-10"}}"#).unwrap();
        assert!(odd.budget_totals().is_empty());
    }

    #[test]
    fn the_alert_survives_the_last_ceiling_while_a_budget_for_the_month_exists() {
        let mut p: ProjectPayload = serde_json::from_str(r#"{"name":"Mes dépenses","currency":"EUR"}"#).unwrap();
        p.set_budget_total(Date::from_ymd_opt(2026, 12, 1).unwrap(), Some(1200.0));
        p.set_budgets(&Budgets { monthly: [("Nourriture".to_string(), 400.0)].into_iter().collect(), alert: true });
        p.set_budgets(&Budgets { monthly: Default::default(), alert: true });

        assert_eq!(p.budgets(), Budgets { monthly: Default::default(), alert: true });
    }

    #[test]
    fn custom_ceilings_survive_an_old_client_saving_its_budgets() {
        let mut p: ProjectPayload = serde_json::from_str(r#"{"name":"M","currency":"EUR"}"#).unwrap();
        let typed = [("c-0000000a".to_string(), 120.0), ("c-0000000b".to_string(), 30.0)].into_iter().collect();
        p.merge_budgets_custom(&["c-0000000a".into(), "c-0000000b".into()], &typed);
        let stored = serde_json::to_string(&p).unwrap();

        let mut old: ProjectPayload = serde_json::from_str(&stored).unwrap();
        let rebuilt = ["Nourriture", "Transport"].iter().map(|c| (c.to_string(), 50.0)).collect();
        old.set_budgets(&Budgets { monthly: rebuilt, alert: false });
        let after: ProjectPayload = serde_json::from_str(&serde_json::to_string(&old).unwrap()).unwrap();
        assert_eq!(after.budgets_custom(), typed);

        let mut newer = after.clone();
        newer.merge_budgets_custom(&["c-0000000a".into()], &Default::default());
        assert_eq!(newer.budgets_custom(), [("c-0000000b".to_string(), 30.0)].into_iter().collect());
        newer.merge_budgets_custom(&["c-0000000b".into()], &Default::default());
        assert!(!newer.extra.contains_key("budgetsCustom"));

        let odd: ProjectPayload =
            serde_json::from_str(r#"{"name":"X","currency":"EUR","budgetsCustom":{"a":"?","b":-1,"c":5}}"#).unwrap();
        assert_eq!(odd.budgets_custom(), [("c".to_string(), 5.0)].into_iter().collect());
    }

    #[test]
    fn unknown_fields_survive_a_round_trip() {
        let mut e: ExpensePayload = serde_json::from_str(
            r#"{"name":"P","amount":1.0,"expenseType":"expense","date":"2026-10-01","tags":["a"],"accountId":"x"}"#,
        )
        .unwrap();
        e.name = "Q".into();
        let json: serde_json::Value = serde_json::to_value(&e).unwrap();
        assert_eq!(json["name"], "Q");
        assert_eq!(json["tags"], serde_json::json!(["a"]));
        assert_eq!(json["accountId"], "x");

        let p: ProjectPayload =
            serde_json::from_str(r#"{"name":"T","currency":"EUR","finance":{"budgets":[1]}}"#).unwrap();
        assert_eq!(serde_json::to_value(&p).unwrap()["finance"]["budgets"][0], 1);

        let mut prefs: crate::Preferences = serde_json::from_str(r#"{"language":"de","theme":"dark"}"#).unwrap();
        prefs.language = Some("fr".into());
        assert_eq!(serde_json::to_string(&prefs).unwrap(), r#"{"language":"fr","theme":"dark"}"#);
    }

    #[test]
    fn the_new_fields_round_trip() {
        let p: ProjectPayload =
            serde_json::from_str(r#"{"name":"T","currency":"EUR","status":"archived"}"#).unwrap();
        assert_eq!(p.status, Some(ProjectStatus::Archived));
        let u: UserPayload = serde_json::from_str(r#"{"name":"Ann","removed":true}"#).unwrap();
        assert!(u.removed);
        let e: ExpensePayload = serde_json::from_str(
            r#"{"name":"P","amount":2.0,"expenseType":"expense","date":"2026-10-01","authorId":3,
                "shares":[{"userId":3,"amount":2.0,"isDebt":false}]}"#,
        )
        .unwrap();
        assert_eq!(e.author_id, Some(3));
        assert_eq!(e.shares, Some(vec![ExpenseShare { user_id: 3, amount: 2.0, is_debt: false, extra: Default::default() }]));
    }
}

/// The sets of ciphertext a project rotation re-encrypts (docs/plans/key-lifecycle.md §8.3), in the
/// order a rotation reads them. `claim_labels` and `payment_methods` are the members' own rows of
/// `account_projects`, under the project key; `distinctions` the badge copies on them, which the
/// rotater restages for every member (SPEC 15.10.6).
pub const ROTATION_TABLES: [&str; 9] = [
    "projects",
    "users",
    "expenses",
    "payments",
    "recurring_expenses",
    "project_history",
    "claim_labels",
    "payment_methods",
    "distinctions",
];

/// Rows per page of `POST /projects/rotation/rows`, and per staged batch.
pub const ROTATION_PAGE: usize = 200;

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StartRotation {
    pub project_id: Uuid,
    /// Drawn by the client so a start whose answer was lost can be sent again and answered with the
    /// rotation it began. Older clients send none and the server draws it.
    #[serde(default)]
    pub rotation_id: Option<Uuid>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RotationStarted {
    pub rotation_id: Uuid,
    /// The epoch the new key will have.
    pub key_epoch: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RotationRow {
    pub id: String,
    pub payload: EncryptedPair,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ReadRotationRows {
    pub project_id: Uuid,
    pub rotation_id: Uuid,
    pub table: String,
    #[serde(default)]
    pub after: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StageRotationRows {
    pub project_id: Uuid,
    pub rotation_id: Uuid,
    pub table: String,
    pub rows: Vec<RotationRow>,
}

/// An account member as the rotater sees it: who to box the new key to. Account ids and public
/// keys reach the group's admins only.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RotationMember {
    pub account_id: Uuid,
    pub user_id: Option<i32>,
    pub public_key: Option<Vec<u8>>,
    pub kem_public_key: Option<Vec<u8>>,
    /// `{"use":"member-key","account":..,"x25519":..,"kem":..}` under the project key, written by that member.
    pub member_key: Option<EncryptedPair>,
    /// The member's claim tag and who wrote it (backlog 25.18): a removal resolves the account only
    /// through an `own` tag (participant-tag.md §2.6).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_tag: Option<claim_tag::Bytes32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_tag_by: Option<claim_tag::ClaimTagBy>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BoxedRotationKey {
    pub to_account_id: Uuid,
    pub sealed: HybridBox,
    /// [`box_key_hash`] of the keys `sealed` is sealed to. The commit refuses one that is not the
    /// recipient's keys any more (backlog 33.20); builds before it send none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub box_key_hash: Option<Vec<u8>>,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct QuarantinedRow {
    pub table: String,
    pub id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CommitRotation {
    pub project_id: Uuid,
    pub rotation_id: Uuid,
    /// `SHA-256` of the new key's claim token.
    pub new_verifier: Vec<u8>,
    /// The new key wrapped under the rotater's master key, typed for this project.
    pub escrow: EncryptedPair,
    #[serde(default)]
    pub amk_epoch: Option<i32>,
    /// The account whose master key the blob is under: 409 `ACCOUNT_KEY_CHANGED` when the session
    /// names another, one another tab moved (backlog 0.1047). A build predating the field sends none
    /// and is checked on the epoch alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amk_account: Option<Uuid>,
    /// The rotater's own directory entry, under the new key.
    #[serde(default)]
    pub member_key: Option<EncryptedPair>,
    #[serde(default)]
    pub boxes: Vec<BoxedRotationKey>,
    /// Account members whose membership goes in the same transaction as the key.
    #[serde(default)]
    pub remove: Vec<Uuid>,
    /// Rows that did not open under the old key: left as they are, listed for the id check.
    #[serde(default)]
    pub quarantine: Vec<QuarantinedRow>,
    /// The key change, or the removal, under the new key (D16), written in the commit.
    #[serde(default)]
    pub history: Option<HistoryContext>,
    /// The participant row this commit hides as removed (D13), rewritten rather than resealed byte
    /// for byte, so its `rev` moves with the project row's (SPEC 15.9.3). Builds before 3.4.1 name
    /// none, and only the project row's moves.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden_user_id: Option<i32>,
    /// A removal's new claim-tag secret, by its hash, which the commit stores (backlog 25.18 S5,
    /// participant-tag.md §2.2). Builds before S5 name none and keep the secret.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim_secret_hash: Option<claim_tag::Bytes32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub claim_tags: Vec<RestagedClaimTag>,
}

/// A removal's restaging of one member's claim tag: the tag the rotater read on the row and the
/// one it stages under the new secret, swapped only while the row still holds the first.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RestagedClaimTag {
    pub account_id: Uuid,
    pub read: claim_tag::Bytes32,
    pub staged: claim_tag::Bytes32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct AbortRotation {
    pub project_id: Uuid,
    pub rotation_id: Uuid,
}

/// A new project key boxed to this account by the admin who rotated it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RotationBox {
    pub project_id: Uuid,
    pub key_epoch: i32,
    pub sealed: HybridBox,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ProjectRef {
    pub project_id: Uuid,
}

/// `POST /requests/ack`: the client has the answers to the writes it sent under these `Idempotency-Key`s,
/// so the server drops their outcomes (backlog 33.36), in one request for every answer of a second (33.72).
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RequestAck {
    #[serde(default)]
    pub request_ids: Vec<Uuid>,
    /// The one id 3.6.0 sends, built by F-Droid from `mobile-v3.6.0`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub request_id: Option<Uuid>,
}

/// `PUT /account/projects/member-key`: this account's directory entry for the project.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SetMemberKey {
    pub project_id: Uuid,
    pub member_key: EncryptedPair,
}

/// `PUT /account/projects/member-keys`: this account's directory entries for the projects a batch
/// sync found it had not written at their current key (SPEC 15.10.4), each with the project's claim
/// token as in `KnownProject`. Answers the projects whose entry was written; one whose token does
/// not open it, or that the account is no member of, is left out.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct MemberKeyWrite {
    pub project_id: Uuid,
    #[serde(default)]
    pub token: Option<Vec<u8>>,
    pub member_key: EncryptedPair,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SetMemberKeys {
    pub keys: Vec<MemberKeyWrite>,
}

/// Shown badges (docs/plans/gamification.md §4). The server signs one per membership, with Ed25519
/// and ML-DSA-65, both of which must verify; the holder publishes it under the project key.
pub const DISTINCTION_CONTEXT: &[u8] = b"counted-distinction-v1";
pub const SHOWN_PREMIERE_HEURE: u16 = 1;
pub const SHOWN_ANNIVERSAIRE: u16 = 2;
/// Accounts created before this day earn Première heure (owner, 2026-11-17).
pub const PREMIERE_HEURE_BEFORE: (i32, u32, u32) = (2027, 1, 1);
pub const ED25519_SIGNATURE_LEN: usize = 64;
pub const ML_DSA_65_SIGNATURE_LEN: usize = 3309;
/// badge (2) | years (1) | not_after (8) | Ed25519 signature | ML-DSA-65 signature: one length
/// whatever the badge, so the ciphertext says that a badge is shown, never which.
pub const DISTINCTION_LEN: usize = 11 + ED25519_SIGNATURE_LEN + ML_DSA_65_SIGNATURE_LEN;

/// What both signatures cover: the badge, bound to one membership and a validity limit, so a copy
/// into another row, another project or after `not_after` fails.
pub fn distinction_message(badge: u16, years: u8, not_after: i64, project_id: Uuid, user_id: i32) -> Vec<u8> {
    let mut m = Vec::with_capacity(DISTINCTION_CONTEXT.len() + 31);
    m.extend_from_slice(DISTINCTION_CONTEXT);
    m.extend_from_slice(&badge.to_be_bytes());
    m.push(years);
    m.extend_from_slice(&not_after.to_be_bytes());
    m.extend_from_slice(project_id.as_bytes());
    m.extend_from_slice(&user_id.to_be_bytes());
    m
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Distinction {
    pub badge: u16,
    pub years: u8,
    pub not_after: i64,
    pub ed25519: Vec<u8>,
    pub ml_dsa: Vec<u8>,
}

impl Distinction {
    pub fn to_bytes(&self) -> Option<Vec<u8>> {
        if self.ed25519.len() != ED25519_SIGNATURE_LEN || self.ml_dsa.len() != ML_DSA_65_SIGNATURE_LEN {
            return None;
        }
        let mut b = Vec::with_capacity(DISTINCTION_LEN);
        b.extend_from_slice(&self.badge.to_be_bytes());
        b.push(self.years);
        b.extend_from_slice(&self.not_after.to_be_bytes());
        b.extend_from_slice(&self.ed25519);
        b.extend_from_slice(&self.ml_dsa);
        Some(b)
    }

    pub fn from_bytes(b: &[u8]) -> Option<Self> {
        if b.len() != DISTINCTION_LEN {
            return None;
        }
        Some(Self {
            badge: u16::from_be_bytes([b[0], b[1]]),
            years: b[2],
            not_after: i64::from_be_bytes(b[3..11].try_into().ok()?),
            ed25519: b[11..11 + ED25519_SIGNATURE_LEN].to_vec(),
            ml_dsa: b[11 + ED25519_SIGNATURE_LEN..].to_vec(),
        })
    }
}

/// `GET /api/v1/distinctions/keys`: `None` while the server has no signing seed (badges off).
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DistinctionKeys {
    pub ed25519: Vec<u8>,
    pub ml_dsa: Vec<u8>,
}

/// `POST /api/v1/distinctions/sign`: one signature per membership where the account holds a name.
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SignDistinctions {
    pub badge: u16,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SignedDistinction {
    pub project_id: Uuid,
    pub user_id: i32,
    pub distinction: Distinction,
}

/// `PUT /api/v1/distinctions`: the holder's own copies. Every membership not listed is cleared, so
/// an empty list takes the shown badge down everywhere.
#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PublishDistinctions {
    pub copies: Vec<DistinctionCopy>,
    /// As on [`UpdatePaymentMethods`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_project: Option<u8>,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DistinctionCopy {
    pub project_id: Uuid,
    pub pair: EncryptedPair,
    /// The project's claim token, as on `ProjectPaymentMethods`: a copy whose token no longer opens the
    /// project is dropped.
    #[serde(default)]
    pub token: Option<Vec<u8>>,
}
