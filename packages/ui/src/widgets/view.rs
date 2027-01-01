//! What one widget shows, every string already in the app's language (note n-50-1): the widget
//! process lays these out and decides nothing but which of them its size and text scale keep.
use serde::Serialize;
use uuid::Uuid;

use super::{Kind, Member, Month, Snapshot, WidgetStore};
use crate::common::amount_in;
use crate::i18n::{translate_in, FluentArgs};

const MASK: &str = "•••";
const CENT: f64 = 0.005;

#[derive(Serialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    #[default]
    Flat,
    Pos,
    Neg,
    Settled,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Chip {
    pub name: String,
    pub amount: String,
    pub tone: Tone,
}

/// One line of the medium widget (backlog 50.6): a member and their balance, or a category of the
/// personal month.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub name: String,
    /// Signed for a member, the sign written so colour never says it alone.
    pub amount: String,
    /// From -1, who owes most, to 1, against the largest balance; a category's share of the month.
    pub bar: f32,
    pub me: bool,
    /// On the first row when that member owes: who pays next.
    pub next: Option<String>,
}

/// `message` set: a state with no amount (no project yet, gone, a new month), `text` and `action`
/// in place of the label and the amount.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct View {
    pub message: bool,
    pub title: String,
    /// The project's own name where `title` is a month: the list's personal row.
    pub name: Option<String>,
    pub emoji: Option<String>,
    pub personal: bool,
    pub badge: Option<String>,
    pub label: String,
    pub amount: String,
    pub tone: Tone,
    pub hidden: bool,
    pub chips: Vec<Chip>,
    pub bar: Option<f32>,
    pub over: bool,
    pub foot: Option<String>,
    pub time: Option<String>,
    pub text: String,
    pub action: String,
    pub open: String,
    pub add: Option<String>,
    pub add_label: String,
    pub description: String,
    pub rows: Vec<Row>,
    /// `more[k]`: the line under the rows when the widget's height keeps `k` of them, empty when no
    /// member is left out.
    pub more: Vec<String>,
    /// A group of two: the other one named in the label, in place of rows.
    pub duo: Option<String>,
    /// Read after `description` where the rows or `duo` are drawn.
    pub rows_description: String,
    /// The sync is not today's, and `time` shows its day.
    pub stale: bool,
}

#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct ListView {
    pub title: String,
    pub time: Option<String>,
    pub empty: Option<String>,
    pub rows: Vec<View>,
}

struct Ctx<'a> {
    lang: &'a str,
    now: shared::time::DateTime,
    synced: Option<shared::time::DateTime>,
}

impl Ctx<'_> {
    fn t(&self, key: &str) -> String {
        translate_in(self.lang, key, None).unwrap_or_default()
    }

    fn with_amount(&self, key: &str, amount: String) -> String {
        let mut args = FluentArgs::new();
        args.set("amount", amount);
        translate_in(self.lang, key, Some(&args)).unwrap_or_default()
    }

    fn with_name(&self, key: &str, name: &str) -> String {
        let mut args = FluentArgs::new();
        args.set("name", name.to_string());
        translate_in(self.lang, key, Some(&args)).unwrap_or_default()
    }

    fn with_count(&self, key: &str, count: usize) -> String {
        let mut args = FluentArgs::new();
        args.set("count", count as i64);
        translate_in(self.lang, key, Some(&args)).unwrap_or_default()
    }

    fn money(&self, value: f64, currency: &str) -> String {
        amount_in(value, currency, self.lang)
    }

    fn signed(&self, value: f64, currency: &str) -> String {
        let amount = self.money(value.abs(), currency);
        if value >= CENT {
            format!("+{amount}")
        } else if value <= -CENT {
            format!("−{amount}")
        } else {
            amount
        }
    }

    fn stale(&self) -> bool {
        self.synced.is_some_and(|synced| synced.date() != self.now.date())
    }

    fn month_title(&self, month: u32) -> String {
        let name = self.t(&format!("month-{month}"));
        let mut chars = name.chars();
        chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
    }

    /// The hour of a sync today, the day of an older one: true however long the widget stays on
    /// screen without being redrawn.
    fn time(&self) -> Option<String> {
        let synced = self.synced?;
        if synced.date() == self.now.date() {
            return Some(synced.hm());
        }
        Some(format!("{} {}", synced.date().day(), self.t(&format!("month-short-{}", synced.date().month()))))
    }
}

fn local(secs: i64, offset: i32) -> shared::time::DateTime {
    shared::time::DateTime::from_unix_millis((secs + i64::from(offset)) * 1000).unwrap_or_else(shared::time::DateTime::now_utc)
}

fn ctx<'a>(store: Option<&'a WidgetStore>, fallback_lang: &'a str, now: i64, offset: i32) -> Ctx<'a> {
    let lang = store.map(|s| s.lang.as_str()).filter(|l| !l.is_empty()).unwrap_or(fallback_lang);
    let lang = crate::i18n::SUPPORTED.iter().map(|(code, _)| *code).find(|code| *code == lang).unwrap_or(crate::i18n::FALLBACK);
    Ctx { lang, now: local(now, offset), synced: store.map(|s| s.synced_at).filter(|at| *at > 0).map(|at| local(at, offset)) }
}

fn open_link(id: Uuid) -> String {
    format!("counted://projects/{id}")
}

fn pick_link(widget: i32) -> String {
    format!("counted://widget/{widget}")
}

fn message(c: &Ctx, title: String, emoji: Option<String>, text: String, action: String, open: String) -> View {
    let description = [title.as_str(), text.as_str()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join(", ");
    View { message: true, title, emoji, text, action, open, time: c.time(), stale: c.stale(), description, ..View::default() }
}

/// One project's widget. `fallback_lang` is the phone's, for a widget the app has not written yet.
pub fn balance(store: Option<&WidgetStore>, widget: i32, fallback_lang: &str, now: i64, offset: i32) -> View {
    let c = ctx(store, fallback_lang, now, offset);
    let Some(placement) = store.and_then(|s| s.placed.get(&widget)) else {
        return message(&c, "Counted".into(), None, c.t("widget-pick"), c.t("widget-pick-action"), pick_link(widget));
    };
    let Some(snapshot) = store.and_then(|s| s.projects.iter().find(|p| p.project_id == placement.project_id)) else {
        return message(&c, "Counted".into(), None, c.t("widget-gone"), c.t("widget-pick-action"), pick_link(widget));
    };
    let mut view = project(&c, snapshot);
    if placement.hide {
        mask(&c, &mut view);
    }
    view
}

/// Every project the picker would offer, the personal one first.
pub fn list(store: Option<&WidgetStore>, fallback_lang: &str, now: i64, offset: i32) -> ListView {
    let c = ctx(store, fallback_lang, now, offset);
    let rows: Vec<View> = store
        .map(|s| {
            s.projects
                .iter()
                .map(|p| {
                    let mut row = project(&c, p);
                    if s.placed.values().any(|w| w.hide && w.project_id == p.project_id) {
                        mask(&c, &mut row);
                    }
                    row
                })
                .collect()
        })
        .unwrap_or_default();
    ListView { title: "Counted".into(), time: c.time(), empty: rows.is_empty().then(|| c.t("widget-list-empty")), rows }
}

/// The picker's line under a project's name.
pub fn detail(s: &Snapshot, lang: &str, now: i64) -> String {
    let v = project(&ctx(None, lang, now, 0), s);
    if v.message {
        v.text
    } else if v.personal {
        format!("{} · {}", v.title, v.amount)
    } else if v.amount.is_empty() {
        v.label
    } else {
        format!("{} · {}", v.label, v.amount)
    }
}

fn project(c: &Ctx, s: &Snapshot) -> View {
    let open = open_link(s.project_id);
    match &s.kind {
        Kind::Personal(None) => message(c, s.name.clone(), s.emoji.clone(), String::new(), c.t("widget-open"), open),
        Kind::Group { balance: None, members, others } => {
            let (rows, more) = member_rows(c, &s.currency, members, *others);
            View {
                rows_description: describe(&rows, &more),
                rows,
                more,
                ..message(c, s.name.clone(), s.emoji.clone(), String::new(), c.t("widget-open"), open)
            }
        }
        Kind::Personal(Some(m)) if (m.year, m.month) != (c.now.date().year(), c.now.date().month()) => View {
            personal: true,
            ..message(c, c.month_title(c.now.date().month()), None, c.t("widget-new-month"), c.t("widget-open"), open)
        },
        Kind::Personal(Some(m)) => personal(c, s, m, open),
        Kind::Group { balance: Some(b), members, others } => group(c, s, *b, members, *others, open),
    }
}

fn personal(c: &Ctx, s: &Snapshot, m: &Month, open: String) -> View {
    let spent = m.own + m.groups;
    let (bar, over, foot) = match m.budget {
        Some((limit, used)) if limit > 0.0 => {
            let over = used > limit;
            let foot = if over {
                c.with_amount("budget-over", c.money(used - limit, &s.currency))
            } else {
                c.with_amount("budget-left", c.money(limit - used, &s.currency))
            };
            (Some((used / limit).clamp(0.0, 1.0) as f32), over, Some(foot))
        }
        _ => (None, false, None),
    };
    let title = c.month_title(m.month);
    let label = c.t("my-spending-spent");
    let amount = c.money(spent, &s.currency);
    let rows: Vec<Row> = m
        .categories
        .iter()
        .map(|k| Row {
            name: k.name.clone().unwrap_or_else(|| c.t(crate::categories::category_key(&k.category))),
            amount: c.money(k.amount, &s.currency),
            bar: if spent > 0.0 { (k.amount / spent).clamp(0.0, 1.0) as f32 } else { 0.0 },
            ..Row::default()
        })
        .collect();
    View {
        rows_description: describe(&rows, &[]),
        rows,
        description: format!("{}, {title}, {label} {amount}", s.name),
        name: Some(s.name.clone()),
        title,
        personal: true,
        badge: Some(c.t("personal-badge")),
        label,
        amount,
        chips: vec![
            Chip { name: c.t("personal-badge"), amount: c.money(m.own, &s.currency), tone: Tone::Flat },
            Chip { name: c.t("my-spending-groups"), amount: c.money(m.groups, &s.currency), tone: Tone::Flat },
        ],
        bar,
        over,
        foot,
        time: c.time(),
        stale: c.stale(),
        open,
        add: s.writable.then(|| "counted://add".to_string()),
        add_label: c.t("choice-kind-add"),
        ..View::default()
    }
}

fn group(c: &Ctx, s: &Snapshot, balance: f64, members: &[Member], others: usize, open: String) -> View {
    let (label, tone, amount) = if balance.abs() < CENT {
        (c.t("balance-settled"), Tone::Settled, String::new())
    } else if balance > 0.0 {
        (c.t("charts-owed"), Tone::Pos, c.money(balance, &s.currency))
    } else {
        (c.t("charts-owe"), Tone::Neg, c.money(-balance, &s.currency))
    };
    let settled = tone == Tone::Settled;
    let other = (members.len() + others == 2).then(|| members.iter().find(|m| !m.me)).flatten().filter(|_| !settled);
    let duo = other.map(|o| c.with_name(if balance > 0.0 { "widget-owes-you" } else { "widget-you-owe" }, &o.name));
    let (rows, more) = if settled || duo.is_some() { (Vec::new(), Vec::new()) } else { member_rows(c, &s.currency, members, others) };
    View {
        rows_description: duo.clone().unwrap_or_else(|| describe(&rows, &more)),
        rows,
        more,
        duo,
        description: [s.name.as_str(), label.as_str(), amount.as_str()].iter().filter(|x| !x.is_empty()).copied().collect::<Vec<_>>().join(", "),
        title: s.name.clone(),
        emoji: s.emoji.clone(),
        label,
        amount,
        tone,
        time: c.time(),
        stale: c.stale(),
        open,
        add: s.writable.then(|| format!("counted://add/{}", s.project_id)),
        add_label: c.t("choice-kind-add"),
        ..View::default()
    }
}

/// Who owes most first, the scale of every bar the largest balance among them.
fn member_rows(c: &Ctx, currency: &str, members: &[Member], others: usize) -> (Vec<Row>, Vec<String>) {
    let scale = members.iter().map(|m| m.balance.abs()).fold(0.0, f64::max);
    let rows: Vec<Row> = members
        .iter()
        .enumerate()
        .map(|(i, m)| Row {
            name: if m.me { c.t("widget-you") } else { m.name.clone() },
            amount: c.signed(m.balance, currency),
            bar: if scale < CENT { 0.0 } else { (m.balance / scale) as f32 },
            me: m.me,
            next: (i == 0 && m.balance <= -CENT).then(|| c.t("widget-pays-next")),
        })
        .collect();
    let more = (0..=rows.len())
        .map(|shown| match others + rows.len() - shown {
            0 => String::new(),
            left => c.with_count("widget-more", left),
        })
        .collect();
    (rows, more)
}

fn describe(rows: &[Row], more: &[String]) -> String {
    rows.iter()
        .map(|r| [r.name.as_str(), r.amount.as_str(), r.next.as_deref().unwrap_or("")].iter().filter(|x| !x.is_empty()).copied().collect::<Vec<_>>().join(" "))
        .chain(more.get(rows.len()).filter(|m| !m.is_empty()).cloned())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Neither the figures nor which way they go nor with whom (backlog 50.8): a settled project looks
/// like any other, and a group's members are not drawn at all.
fn mask(c: &Ctx, view: &mut View) {
    view.rows.clear();
    view.more.clear();
    view.duo = None;
    view.rows_description.clear();
    if view.message {
        return;
    }
    view.hidden = true;
    view.label = String::new();
    view.amount = MASK.into();
    view.tone = Tone::Flat;
    view.chips.clear();
    view.bar = None;
    view.over = false;
    view.foot = None;
    view.description = format!("{}, {}", view.name.as_deref().unwrap_or(&view.title), c.t("widget-amounts-hidden"));
}
