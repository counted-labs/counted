//! Every error message the API can return.
//!
//! Server functions return these constants and nothing else - never a formatted string, never a
//! driver or upstream error. The client matches on the value (see `ui::common::error_utils`), so an
//! inline literal on either side silently breaks that match.
//!
//! Internal detail is logged server-side and replaced by [`INTERNAL`] on the wire.

// -------- 400 --------
pub const INVALID_EMAIL: &str = "Invalid email";
/// Client-side only since the login proof replaced the password on the wire: the server cannot
/// see a length it is never sent.
pub const INVALID_PASSWORD: &str = "Invalid password";
pub const PASSWORD_TOO_SHORT: &str = "Password must be at least 8 characters";
pub const INVALID_KDF_SALT: &str = "Invalid kdf_salt";
pub const INVALID_LOGIN_PROOF: &str = "Invalid login proof";
/// A build predating the login proof sent a password instead. Nothing was read from it. Also a
/// request that moves the master key without the identity key on an account that has one, from a
/// build below F2a (SPEC 15.8.1 "Old builds", backlog 0.602).
pub const CLIENT_OUTDATED: &str = "This version of the app is outdated. Please update it.";
pub const INVALID_LINK: &str = "Invalid link";
pub const BATCH_TOO_LARGE: &str = "Batch size exceeds the maximum";
pub const MIXED_PROJECT_BATCH: &str = "All participants in a batch must belong to the same project";
/// Only a client bug sends one, so it has no message of its own.
pub const DUPLICATE_BATCH_ITEM: &str = "An item appears twice in the same batch";
pub const INVALID_PAYLOAD: &str = "Invalid encrypted payload";
pub const PAYERS_REQUIRED: &str = "payers cannot be empty";
pub const DEBTORS_REQUIRED: &str = "debtors cannot be empty";
/// The amounts themselves are encrypted, so the server can only reject what it can see: the same
/// participant twice on one side, an id from another project, or an implausible row count.
pub const DUPLICATE_PARTICIPANT: &str = "A participant appears twice on the same side";
pub const PARTICIPANT_NOT_IN_PROJECT: &str = "Participant does not belong to this project";
pub const TOO_MANY_PARTICIPANTS: &str = "Too many participants for this expense";
/// A payload longer than `MAX_PAYLOAD_LENGTH`: what bounds an expense once its participants
/// are inside the ciphertext.
pub const PAYLOAD_TOO_LARGE: &str = "Encrypted payload too large";
pub const INVALID_PUBLIC_KEY: &str = "Invalid public key";
pub const SELF_FRIEND_REQUEST: &str = "You cannot add yourself as a friend";
/// The invitee is not an accepted friend of the caller, or has no keypair to box a key to.
pub const NOT_A_FRIEND: &str = "Invitations can only be sent to friends";
pub const FRIEND_HAS_NO_KEY: &str = "This friend has not updated the app yet";
/// A materialization with no occurrence, more than `MAX_OCCURRENCES_PER_CALL`, one without a
/// `client_op_id`, or one filed under another project.
pub const INVALID_OCCURRENCES: &str = "Invalid recurring occurrences";
/// `due_through` is later than tomorrow on the server's clock: the client's clock is wrong.
pub const OCCURRENCE_IN_FUTURE: &str = "Recurring occurrence is in the future";
pub const PARTICIPANT_NOT_IN_RECURRING: &str = "Participant is not part of this recurring expense";
/// A signature the server checks that does not verify: `keys_sig` under the identity public key the
/// same request carries, over the account's encryption keys (SPEC 15.8.1, backlog 0.604). The bare
/// code, as the v2 codes travel.
pub const SIGNATURE_INVALID: &str = "SIGNATURE_INVALID";

// -------- 401 --------
pub const INVALID_CREDENTIALS: &str = "Invalid email or password";
pub const UNAUTHENTICATED: &str = "Not authenticated";

// -------- 403 --------
pub const EMAIL_NOT_VERIFIED: &str = "Email not verified";
/// An identity claim without a valid `claim_token`, i.e. without the project key. Membership itself
/// stays open to any holder of the UUID; only claiming a participant needs the key.
pub const CLAIM_PROOF_INVALID: &str = "Claiming an identity requires the project key";
pub const PROJECT_READ_ONLY: &str = "This project is read-only";
/// A project route without the claim token of a project that has a verifier, once enforced
/// (docs/plans/key-lifecycle.md §8.2): the id alone no longer opens it.
pub const PROJECT_KEY_REQUIRED: &str = "This project needs its key";
/// A route that moves an account off master-key epoch 0 before `MIN_APP_VERSION` reaches
/// `KEY_LIFECYCLE_FROM`: an older client would read blobs under the new key with the old one.
pub const KEY_LIFECYCLE_UNAVAILABLE: &str = "Not available until every app is updated";
/// The first write of an account identity key while `IDENTITY_KEYS` is off (backlog 0.790): no
/// account gains one until every store carries 3.9.0. The device writes none and tries at its next
/// sign-in or start. The bare code, as the v2 codes travel.
pub const IDENTITY_KEY_NOT_YET: &str = "IDENTITY_KEY_NOT_YET";
/// An admin action (granting the role, changing the key, removing a member) from an account that
/// does not administer the project.
pub const NOT_PROJECT_ADMIN: &str = "Only the group's admins can do this";
/// A token that was this project's before its key changed (docs/plans/key-lifecycle.md §8.3): the
/// device switches through a rotation box or its escrow, or asks for the new link.
pub const PROJECT_KEY_ROTATED: &str = "The group key changed";
/// The new password of a reset that has not taken effect yet (docs/plans/key-lifecycle.md §6.3).
pub const RESET_PENDING: &str = "This password works once the reset takes effect";
/// A move of the account's master-key epoch (a compromise rotation, a first password change or a
/// first recovery key at epoch 0) while a reset is pending, from a session policy Y does not trust,
/// with a password too young to cancel that reset (backlog 0.64), and the first write of an identity
/// key while a reset requested without one is pending (backlog 0.602). Nothing was written.
pub const RESET_BLOCKS_KEY_CHANGE: &str = "A pending reset blocks this key change";
/// A deletion while a reset or a recovery-key replacement is pending, or while a generation a
/// password change retired can still be restored with its key, made without the password or key
/// that would cancel that hold (backlog 0.68, 0.94). Nothing was written.
pub const DELETION_HELD: &str = "A pending reset or key change holds this deletion";
/// An account deleted while a reset was younger than 30 days: disabled until it is erased.
pub const ACCOUNT_DISABLED: &str = "This account is disabled and will be erased";
/// A recovery key that matches nothing the account has, or that is too young to cancel a pending
/// reset.
pub const RECOVERY_KEY_INVALID: &str = "This recovery key does not open this account";
/// The queued replacement key, still inside its 72 hours or due but held back with every key change
/// (SPEC 15.10.7, backlog 0.47, 0.136): until it takes effect it opens nothing.
pub const RECOVERY_KEY_HELD: &str = "This new recovery key is not in effect yet";

// -------- 404 --------
/// Sent when a project id resolves to no row. Shared so the client can recognise a deleted
/// project by value instead of matching on the driver's error text.
pub const PROJECT_NOT_FOUND: &str = "Project not found";
pub const EXPENSE_NOT_FOUND: &str = "Expense not found";
pub const USER_NOT_FOUND: &str = "User not found";
pub const FRIEND_REQUEST_NOT_FOUND: &str = "Friend request not found";
pub const INVITATION_NOT_FOUND: &str = "Invitation not found";
pub const TRICOUNT_NOT_FOUND: &str = "Tricount introuvable ou erreur API";
pub const RECURRING_NOT_FOUND: &str = "Recurring expense not found";
/// `REMINDER_HANDLE_KEY` unset: reminders without an account are off.
pub const REMINDER_HANDLES_OFF: &str = "Reminders without an account are off";

// -------- 409 --------
pub const TOO_MANY_MEMBERS: &str = "Too many members for this project";
pub const USER_HAS_PAYMENTS: &str =
    "User has existing payments in this project and cannot be removed";
/// A participant may back at most one account per project. Enforced by the partial unique index
/// `account_projects_identity_uniq`, never by a preceding `SELECT` - the constraint is what makes
/// two simultaneous claims impossible.
pub const IDENTITY_TAKEN: &str = "Identity already claimed by another account";
/// The claim tag is held by another account's row as `restaged` (an admin's removal commit swapped
/// it there): it yields only to that account's own write. The device keeps its identity and tries
/// again at its next sync (docs/plans/participant-tag.md §2.6, backlog 25.39).
pub const IDENTITY_RESTAGED: &str = "Identity held for another account until it syncs";
/// A project edit names a claim-secret hash other than the stored one: the secret moves only at a
/// removal's commit (docs/plans/participant-tag.md §2.5, backlog 25.30).
pub const CLAIM_SECRET_PINNED: &str = "The claim secret of this project is pinned";
/// `PUT /auth/payment-methods` with an `expected_iv` that no longer matches the stored blob:
/// another device saved in between, and the caller must reload before writing.
pub const PAYMENT_METHODS_STALE: &str = "Payment methods were changed elsewhere";
/// `PUT /auth/preferences` with an `expected_iv` that no longer matches the stored blob.
pub const PREFERENCES_STALE: &str = "Preferences were changed elsewhere";
/// `PUT /friends/pins` with an `expected_iv` that no longer matches the stored record.
pub const FRIEND_PINS_STALE: &str = "Friend pins were changed elsewhere";
/// A name edit or a name for friends made from a display name that is no longer the stored one.
pub const DISPLAY_NAME_STALE: &str = "Your name was changed elsewhere";
/// `PUT /auth/keypair/wrap` for a public key that is not the stored one.
pub const KEYPAIR_CHANGED: &str = "The account keypair is not the one presented";
/// `PUT /projects` with an `expected_iv` that no longer matches the stored payload, or a conversion
/// whose `expected_data_version` is behind.
pub const PROJECT_STALE: &str = "Project was changed elsewhere";
/// The caller's `expected_version` is behind: another member edited or materialized the rule
/// first. The caller resyncs; for a materialization, the winner's expenses come with it.
pub const RECURRING_STALE: &str = "Recurring expense was changed elsewhere";
pub const TOO_MANY_RECURRING: &str = "Too many recurring expenses for this project";
pub const USER_IN_RECURRING: &str =
    "User is part of a recurring expense in this project and cannot be removed";
/// The participant is an account's claimed identity. Deleting it would clear that claim, and the
/// delete route takes no session.
pub const USER_CLAIMED: &str = "User is claimed by an account and cannot be removed";
/// Granting the admin role to a participant no account claims: only account holders can be admins.
pub const USER_NOT_CLAIMED: &str = "This participant has no account";
/// Revoking the role from a participant whose account is not an admin.
pub const USER_NOT_ADMIN: &str = "This participant is not an admin";
/// A creator claim (D9) whose secret is not the project's, on a project that has none, or from an
/// account that holds no membership with the key.
pub const CREATOR_PROOF_INVALID: &str = "This device did not create the project";
/// A creator claim on a project that has an admin already: the proof only fills an empty role.
pub const PROJECT_HAS_ADMIN: &str = "The project has an admin already";
/// A write to a project whose key is being changed. The offline queue replays it after the switch.
pub const PROJECT_ROTATING: &str = "The group key is being changed";
/// A rotation that expired, was abandoned, or belongs to someone else.
pub const ROTATION_EXPIRED: &str = "This key change is no longer under way";
/// A commit whose re-encrypted rows do not match the project's rows.
pub const ROTATION_ROWS_CHANGED: &str = "The group changed during the key change";
/// An account-key write whose `amk_epoch` is not the account's: the device holds an older master
/// key, and the blob would be unreadable to every other device.
pub const ACCOUNT_KEY_CHANGED: &str = "The account key changed on another device";
/// A rotation that does not name exactly the account's escrow rows and friend labels: one was
/// added or removed while it was being built.
pub const ROTATION_INCOMPLETE: &str = "The account changed while its key was being rotated";
/// A compromise rotation while a rotation box the device did not drain is addressed to the account:
/// it arrived after the device listed them, and the new keypair would never open it.
pub const BOXES_PENDING: &str = "A new group key arrived while the account keys were being replaced";
/// A rotation commit with a box sealed to keys its recipient no longer has (SPEC 15.10.4): they
/// replaced them since the member list was read. Read it again and box the keys served now.
pub const BOX_KEY_UNKNOWN: &str = "A member's keys changed during the key change";
/// The new password of a reset whose account moved past its epoch since it was requested: the reset
/// was dropped, never applied, and the owner told (backlog 0.65). No route should leave one.
pub const RESET_DROPPED: &str = "This reset no longer applies";
/// A password that was this account's until a reset in the last 30 days: the reset can be undone.
pub const RESET_UNDOABLE: &str = "This password was replaced by a recent reset";
/// A creation under an id a stored row holds, or for a project, one a deleted project held (SPEC
/// 15.9.1).
pub const ID_TAKEN: &str = "This id is already in use";
/// A write or a delete whose `expected_rev` or entity id is not the stored row's, or a write that
/// would take `rev` past 2^63 - 1 (SPEC 15.9.3, 15.9.4): read the row again.
pub const STALE_REV: &str = "This was changed elsewhere";
/// A write without `expected_rev` once `MIN_APP_VERSION` reaches `EXPECTED_REV_FROM`.
pub const REV_REQUIRED: &str = "A newer version of the app is needed to save this change";
/// A v1 write of a listed slot, a key change or a claim change, from a build below F2b, in a
/// project that has a manifest (SPEC 15.5 "A manifested project below F2b"). The bare code, as the
/// v2 codes travel. The client holds the write (SPEC 15.9.5 Q4).
pub const FORMAT_NEWER: &str = "FORMAT_NEWER";
/// A first write of the account identity key while one is stored (SPEC 15.8.1, backlog 0.604): the
/// device that lost the race reads the stored key, its wrap and `keys_sig` back from `me()`.
pub const IDENTITY_KEY_STORED: &str = "IDENTITY_KEY_STORED";

/// A key, roster or account-key change while an operator holds them after a recovery (SPEC 15.10.7,
/// A4). Nothing was written; it goes through once the operator lifts the hold.
pub const PINNED_WRITES_FROZEN: &str = "Key changes are on hold while the server is checked";

// -------- 422 --------
/// An `Idempotency-Key` already recorded for another body (backlog 33.36). Only a client bug sends one,
/// so it has no message of its own.
pub const REQUEST_ID_REUSED: &str = "Request id already used for another request";

// -------- 429 --------
pub const RESEND_COOLDOWN: &str = "Veuillez attendre 60 secondes avant de renvoyer l'email.";
pub const TOO_MANY_FRIEND_REQUESTS: &str = "Too many friend requests";
pub const TOO_MANY_INVITATIONS: &str = "Too many pending invitations";
/// Never shown: push registration is silent, and the app simply tries again at its next boot.
pub const TOO_MANY_PUSH_CHALLENGES: &str = "Too many push verifications";

// -------- 503 --------
/// A key, roster or account-key change while no synchronous WAL receiver is named (SPEC 15.10.7,
/// A1). Nothing was written; sent with `Retry-After`. Never a phrase `is_network_error` matches.
pub const NOT_DURABLE: &str = "Key changes are paused for a moment";
/// The `Retry-After` a `NOT_DURABLE` answer carries, in seconds. The client reads no header, so it
/// waits this long.
pub const NOT_DURABLE_RETRY_AFTER_SECS: u32 = 60;

// -------- 500 --------
/// Everything a caller must not see: sqlx errors, upstream bodies, task joins. The detail goes to
/// stderr instead - see `api::utils::fail`.
pub const INTERNAL: &str = "Something went wrong. Please try again.";
