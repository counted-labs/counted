//! This crate contains all shared UI for the workspace.

pub mod auth;
pub mod badges;
pub mod categories;
pub mod charts;
pub mod common;
pub mod conversion;
pub mod crypto;
pub mod decrypted;
pub mod demo;
pub mod entity_ids;
pub mod expenses;
pub mod friends;
pub mod help;
pub mod hybrid;
pub mod v2_pair;
pub mod v2_json;
pub mod v2_rev;
pub mod v2_manifest;
pub mod v2_claims;
pub mod v2_shapes;
pub mod v2_identity;
pub mod v2_roster;
pub mod v2_sig;
pub mod v2_owed;
pub mod v2_keyring;
pub mod v2_history_pages;
pub mod i18n;
pub mod icons;
pub mod ids;
pub mod legal;
pub mod not_found;
pub mod participants;
pub mod payment_methods;
pub mod payments;
pub mod preferences;
pub mod privacy;
pub mod project_history;
pub mod projects;
pub mod recurring;
pub mod evening_reminder;
pub mod rotation;
pub mod rotation_flow;
pub mod held_writes;
pub mod server_fault;
pub mod manifest_read;
pub mod manifest_rows;
pub mod route;
pub mod santa;
pub mod unsubscribe;
pub mod welcome;
pub mod widgets;

#[cfg(any(all(test, not(target_arch = "wasm32")), fuzzing))]
pub mod fuzz;
#[cfg(any(test, fuzzing))]
pub mod fuzz_v2;
#[cfg(test)]
mod time_golden;
#[cfg(test)]
mod ids_golden;
