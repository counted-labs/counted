use dioxus::prelude::*;

use super::amount_input::AmountInput;
use crate::categories::{ProjectCategories, ShownCategory};
use crate::common::{haptic, Haptic};
use crate::expenses::helpers::category_parts::{next_category, rest, CategoryPart, MAX_PARTS};
use crate::expenses::helpers::expense_form_helpers::parse_amount;
use crate::icons::PlusIcon;
use crate::tid;

/// F1: the first category takes what the lines below leave; each line is a category and its amount.
#[component]
pub fn CategoryPartsEditor(
    parts: Signal<Vec<CategoryPart>>,
    first: ShownCategory,
    total: f64,
    currency: String,
    categories: ProjectCategories,
    on_single: EventHandler<()>,
) -> Element {
    let mut parts = parts;
    let choices: Vec<ShownCategory> = categories.custom_shown().into_iter().chain(categories.builtin_shown()).collect();
    let ids: Vec<String> = choices.iter().map(|c| c.id.clone()).collect();
    let left = rest(total, &parts.read());
    let next = next_category(&first.id, &parts.read(), &ids);
    rsx! {
        div { id: "category-parts", class: "flex flex-col gap-1.5 px-5 pt-2.5 pb-3 border-b border-base-200",
            div { class: "flex items-center justify-between",
                span { class: "text-sm font-medium", {tid!("category-parts-title")} }
                button {
                    id: "category-parts-single",
                    r#type: "button",
                    class: "text-xs font-semibold text-primary py-1",
                    onclick: move |_| {
                        haptic(Haptic::Light);
                        on_single.call(());
                    },
                    {tid!("category-parts-single")}
                }
            }
            ul { class: "flex flex-col divide-y divide-base-200 rounded-box bg-base-100 border border-base-300",
                li { class: "flex items-center gap-3 px-3 min-h-12",
                    span { aria_hidden: "true", class: "size-8 shrink-0 rounded-full grid place-items-center text-lg", style: "background: {first.color()}", "{first.emoji}" }
                    span { class: "grow min-w-0 font-semibold truncate", dir: "auto", {first.label()} }
                    span { id: "category-parts-rest", class: if left > 0.0 { "text-base-content/60" } else { "text-error" }, {crate::common::amount(left, &currency)} }
                }
                for (i, part) in parts.read().iter().enumerate() {
                    li { key: "{i}", class: "category-part flex items-center gap-3 px-3 min-h-12",
                        {
                            let shown = categories.resolve(Some(&part.category), "");
                            rsx! { span { aria_hidden: "true", class: "size-8 shrink-0 rounded-full grid place-items-center text-lg", style: "background: {shown.color()}", "{shown.emoji}" } }
                        }
                        select {
                            class: "category-part-category grow min-w-0 bg-transparent font-semibold truncate",
                            aria_label: tid!("expense-category"),
                            value: "{part.category}",
                            oninput: move |e| {
                                if let Some(p) = parts.write().get_mut(i) {
                                    p.category = e.value();
                                }
                            },
                            for c in choices.iter() {
                                option { value: "{c.id}", selected: c.id == part.category, "{c.emoji} {c.label()}" }
                            }
                        }
                        AmountInput {
                            class: "w-28",
                            value: part.amount,
                            aria_label: tid!("field-amount"),
                            oninput: move |raw: String| {
                                if let Some(p) = parts.write().get_mut(i) {
                                    p.amount = parse_amount(&raw).unwrap_or(0.0);
                                }
                            },
                        }
                    }
                }
            }
            if let Some(category) = next.filter(|_| parts.read().len() < MAX_PARTS - 1) {
                button {
                    id: "category-parts-add",
                    r#type: "button",
                    class: "self-start flex items-center gap-2 text-sm font-semibold text-primary py-1",
                    onclick: move |_| {
                        haptic(Haptic::Light);
                        parts.write().push(CategoryPart { category: category.clone(), amount: 0.0 });
                    },
                    PlusIcon { size: 18 }
                    {tid!("category-parts-add")}
                }
            }
        }
    }
}
