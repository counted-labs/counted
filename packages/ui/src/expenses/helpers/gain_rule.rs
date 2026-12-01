//! Whether a project counts a gain against whoever received the money (SPEC 15.9.6), and what one
//! payment row then moves a balance by.
//!
//! The rule is the `gainsDebitReceiver` key of the project's encrypted payload. A device that has
//! stored a row carrying it keeps the rule for that project whatever is served later
//! (`LocalStorageProject::gains_debit_receiver`, read into `LiveData::gain_rule_pinned`), as it keeps
//! typed wraps (docs/e2ee.md).

use crate::decrypted::DecryptedPayment;

pub fn applies(payload: Option<&shared::ProjectPayload>, pinned: bool) -> bool {
    pinned || payload.is_some_and(shared::ProjectPayload::gains_debit_receiver)
}

/// The payer side is owed and the debtor side owes; `reversed` for a gain under the rule, whose
/// payer side received money that belongs to the debtor side.
pub fn balance_delta(p: &DecryptedPayment, reversed: bool) -> f64 {
    let credit = if p.is_debt { -p.amount } else { p.amount };
    if reversed { -credit } else { credit }
}
