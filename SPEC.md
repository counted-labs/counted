# Counted - cryptographic specification

This document describes how the Counted client encrypts, distributes and stores data, what the
server can and cannot learn, and what is planned next. It is written for cryptographers and
security researchers who want to review the design against the code in this repository.

## 1. Scope, status and evidence

It covers the client: the web app (Rust compiled to WebAssembly, served at counted.fr) and the
Android and iOS apps (the same Rust crate in a WebView). Both run the same code from
[`packages/ui`](packages/ui) and [`packages/shared`](packages/shared).

- **Format v1** (sections 3 to 13) is what runs in production.
- **Format v2** (section 15) is a draft: no row is written or read in it. Four of its parts were
  built ahead of it and run on format v1: the key adoption rule (15.3); the typed plaintext of
  hybrid invitations (15.2, 9.1); from 3.4.0, an `eid` and a `slot` sealed inside every
  participant, expense, rule and history payload, a row served in the wrong list being refused
  (15.9.2); and from 3.4.1, a `rev` the server checks on the project, participant and expense rows
  (15.9.3), which orders honest writers and is not bound in the ciphertext.
- **What is planned** after v2, and which limitation each step closes: 14.6.
- **Key lifecycle**: the account master key, password change and recovery (7.5), project tokens
  (8.1), roles (8.4) and project key rotation (8.5, 8.6). Built from the client version named by
  `KEY_LIFECYCLE_FROM` in [`shared/src/lib.rs`](packages/shared/src/lib.rs) (mobile 3.2.9). The
  server turns it on only once it refuses older clients: until then it refuses every request that
  would move an account off master-key epoch 0 or start a rotation, and it does not require project
  tokens **[Not independently verified]**.

The server is not in this repository. Statements are therefore of three kinds:

- **Client code**: implemented in this repository, cited by path. What counted.fr serves can be
  rebuilt from it byte for byte ([README.md](README.md)).
- **Server behaviour**, marked **[Not independently verified]**: what the server is designed to do.
  Nobody outside can check it, and a hostile server would not do it.
- **Commitment**: an operational promise, listed in [SECURITY.md](SECURITY.md) section 5.

## 2. Threat model and trust

**Who is trusted with what.**

| Party | Holds | Can |
| --- | --- | --- |
| A project member (anyone holding the project key, signed in or not) | The key, from the share link, an invitation or escrow | Read, alter, add or delete every row of the project, under any participant's name. Nothing authenticates who wrote a row, an account holder's included: the author and actor fields are inside the payload and self-asserted |
| A project admin (an account member holding the role, section 8.4) | The key, and a role the server stores in clear | Change the key and remove members (8.5), grant and take the role. The server enforces the role **[Not independently verified]**; it gives no cryptographic power beyond the key, and no write to another member's claim label or payment-method copy (8.5) **[Not independently verified]**. One exception: during a rotation the admin can rewrite or set aside any history entry, since history is otherwise append-only, a rotation must re-encrypt it, and nothing tells a faithful reseal from a forged one until entries are signed |
| A former member | The key they held, and whatever they read or cached | Everything above, until an admin changes the key (8.5). After the switch: against an honest server, nothing (the old key's token is refused); against a hostile server alone, nothing written under the new key; **colluding with a hostile server**, get a key of their own adopted by a member device that has not switched yet, or boxed to by the admin (8.5, 8.6). A project with no admin cannot change its key (8.4): there a former member keeps everything above for as long as the project exists |
| Anyone holding a project id (a UUID), without the key | The id, which is in the share link | On a project with a verifier, once the server enforces project tokens (8.1): nothing, every request is refused. Otherwise: read the project's ciphertext, and write or delete its rows. Rows written without the key fail the AEAD check and are dropped by members' clients (section 5.5) |
| The server, passive | Every ciphertext and all metadata | Learn the metadata in section 12. Nothing else |
| The server, active | The above, and control over what it serves | Everything a UUID holder can do on every project. Also: serve old or missing rows, swap rows within a project (section 5.1), substitute public keys (section 9), make an account holder who accepts a forged invitation switch to a project key the server chose, in the cases left in section 9.1, withhold typed wraps from a device that has never opened one (section 7.3), withhold rotation boxes or serve a fresh device an escrow row from before a rotation (8.5), and serve altered JavaScript to web users |
| The publisher and the app stores | The release pipeline | Ship a client that exfiltrates keys. Detectable for the web bundle (if served to everyone) and for F-Droid builds, which are reproducible; not for App Store or Google Play installs, which cannot be compared with a build ([README.md](README.md)) |
| The network | TLS-protected traffic | Nothing beyond what TLS leaks (sizes, timing) |

**Goals.** A server that does not hold a project key cannot read the project's names, amounts,
dates or descriptions, nor who owes whom. One exception: in projects last saved by a client older
than mobile 3.2.5 or web v1.24.1 (2026-10-18) and not reopened since, the server still sees which participants are in each expense and
who entered it ([SECURITY.md](SECURITY.md) section 5.1). A server that does not hold an account's
password cannot read that account's display name, preferences, payment details or escrowed keys,
but it can guess the password offline at one Argon2id per guess (section 4), and a password set before
the 12-byte minimum may be 8 bytes long. A server cannot forge a row that a member accepts, **unless it holds the project
key**. Section 9.1 lists the cases in which an active server can still make an account holder's
device switch to a key the server chose, if its user accepts a forged invitation: on installs older
than 3.2.8 (14.4); on current clients only with a friend's public key substituted before
the device first saw that friend (section 9.2), which comparing codes detects, and only for a project the device holds no key for, or holds a key it has
never seen open and its user then confirms the switch (section 6). From then on the server reads that device's new writes to the project and can forge
rows that device accepts. It still cannot read the rows written under the genuine key. A key
rotation (8.5) cuts a former member off from the rows written after it, unless they collude with a
hostile server; it never takes back what they read.

**Not goals.** Integrity against members. Detecting withheld or rolled-back rows (section 5.1).
Protecting a device that is compromised while unlocked. Protecting web users against a server
that serves altered JavaScript to them alone: the reproducible build and the public monitor
([README.md](README.md)) detect a swap served to everyone, not one aimed at a single visitor.
Resistance to a quantum adversary, beyond what section 3.1 lists.

## 3. Primitives and randomness

| Use | Primitive | Implementation |
| --- | --- | --- |
| Symmetric encryption | XChaCha20-Poly1305 (the IETF AEAD construction with a 24-byte nonce) | `chacha20poly1305` 0.10.1 |
| Friend invitations, until `MIN_APP_VERSION` reaches 3.2.10 | X25519, then HChaCha20 to a key, then NaCl `crypto_secretbox` with XChaCha20 and Poly1305 (section 9) | `crypto_box` 0.9.1 (`ChaChaBox`), `crypto_secretbox` 0.1.1, `curve25519-dalek` 4.1.3 |
| Friend invitations, from 3.2.10 (section 9.1) | The rotation box below with the sender's static X25519 share as a third combiner input | the same as rotation boxes |
| Rotation boxes (section 8.6) | Ephemeral X25519 and ML-KEM-768 (FIPS 203) to the recipient's two public keys, HKDF-SHA256 over both shared secrets, then the XChaCha20-Poly1305 above | `curve25519-dalek` 4.1.3, `ml-kem` 0.3.4, `hkdf` 0.12.4 |
| Password hashing | Argon2id, version 0x13 | `argon2` 0.5.3 |
| Hashing | SHA-256 | `sha2` 0.10.9 |
| Composite signatures (15.11), built with no caller yet | ML-DSA-65 (FIPS 204) and Ed25519 (RFC 8032) as RFC 10073 `id-MLDSA65-Ed25519-SHA512`, keys from one seed through HKDF-SHA256 | `ml-dsa` 0.1.2, `ed25519-dalek` 2.2.0, `sha2` 0.10.9, `hkdf` 0.12.4 |
| Recovery-key derivation (section 7.5) | HKDF-SHA256 | `hkdf` 0.12.4 |
| Randomness | OS CSPRNG through `getrandom` 0.2 with the `js` feature: `crypto.getRandomValues` on wasm, the OS generator on Android and iOS | [`crypto.rs`](packages/ui/src/crypto.rs) `random_bytes`, which panics if no CSPRNG is available; the ML-KEM seed and encapsulation randomness come from the same `getrandom` ([`hybrid.rs`](packages/ui/src/hybrid.rs)) |
| Client ids, the recurring seed (section 10), the anonymous member id | UUID v4 (122 random bits) | `uuid` 1.24.1: on wasm, `crypto.getRandomValues` through uuid's own WebCrypto binding (its `js` feature, enabled in [`packages/shared/Cargo.toml`](packages/shared/Cargo.toml)); on Android and iOS, `getrandom` 0.4.3. It panics if no CSPRNG is available |

Versions are those pinned in [`Cargo.lock`](Cargo.lock).

XChaCha20-Poly1305 was chosen over AES-GCM because WebAssembly has no AES instructions. ChaCha20
uses no secret-dependent table lookups or branches. Whether the compiled code runs in constant time
also depends on the crate and the wasm engine, and nothing in this repository measures it.

### 3.1 Quantum adversary

A quantum computer breaks X25519, not the symmetric primitives (XChaCha20-Poly1305 under 256-bit
keys, Argon2id, SHA-256, HKDF-SHA256) nor ML-KEM-768. Rows encrypted under a project key or the
account key hold against it, except through two paths:

- Classical invitation boxes and the public keys they were made with are stored by the server: a
  future quantum adversary with the database or a backup recovers every project key sent in one,
  and through it every row of those projects written before the project's next rotation. They were
  written until `MIN_APP_VERSION` reached 3.2.10; hybrid invitations (9.1) are not exposed, and
  from 3.3.0 no build writes or opens a classical box (a 3.2.10 install the server never shows the
  floor to still does, 14.3). Rotation boxes (8.6) are not exposed either:
  their key needs the ML-KEM-768 shared secret as well as the X25519 one. An account member whose
  account has no ML-KEM key yet (no current client has started on it) gets no box, and the new key
  only through the new link.
- TLS carries the login proof and `kdf_salt`; an adversary who records a handshake now and breaks
  it later can run the offline password search of section 4. counted.fr offers the hybrid
  `X25519MLKEM768` key exchange first, so a browser that supports it (current Chrome, Edge and
  Firefox) is not exposed. Neither are the Android and iOS apps from mobile 3.2.8: their requests
  go through `reqwest` on `rustls`, which offers `X25519MLKEM768` first: from 3.6.0 the client
  is built on a TLS config of its own on aws-lc's provider (`tls_config` in
  [`packages/mobile/src/main.rs`](packages/mobile/src/main.rs)), so another provider installed
  process-wide first cannot turn it classical; before 3.6.0 it took the process-wide provider, which
  the app installs as aws-lc's before building its client (`install_tls_provider`). Mobile installs older than 3.2.8 use reqwest's fallback, ring, which offers no ML-KEM group, so
  they negotiate X25519 alone.
- The apps' Tricount import (from 3.6.0) goes from the phone to api.tricount.bunq.com on a
  `reqwest` client of its own, on the same `tls_config`, with no cookie jar and no default header
  ([`packages/mobile/src/tricount.rs`](packages/mobile/src/tricount.rs)); a test reads its ClientHello.
- The server's own outbound TLS carries the Tricount share link and registry it proxies for the web (12.2),
  mail and pushes. The server installs aws-lc's provider at boot, before any client exists
  (`api::server::tls::install_provider`, at the start of the server branch of [`packages/web/src/main.rs`](packages/web/src/main.rs)), and
  refuses to start if the installed provider does not put `X25519MLKEM768` first; every outbound
  client (`reqwest` for the Tricount import, Web Push, APNs and the exchange rates, `lettre` for
  mail) takes it, and a test reads each client's ClientHello. api.tricount.bunq.com, the mail
  relay and the Web Push services of Google and Mozilla negotiate it (2026-12-08). Apple's
  push hosts, web.push.apple.com and api.push.apple.com, negotiate it on some front ends and
  pick X25519 on others, so pushes through Apple stay partly on X25519 until Apple offers it
  everywhere; ec.europa.eu, whose exchange rates are public, picks X25519.

## 4. Keys and their encodings

| Key | How it is made | Where it lives |
| --- | --- | --- |
| Project key | 32 random bytes (`generate_key`) | In the share-link fragment; in the local store of every member device; escrowed under the account key for account holders (section 7) |
| Password key | `Argon2id(password, kdf_salt)`, m = 65536 KiB (64 MiB), t = 3, p = 1, 32-byte output (`derive_account_key_v1`) | Derived on the device at login. Never sent |
| Account master key ("account key" below) | At `amk_epoch` 0, the password key itself. From the first password change or recovery key, 32 random bytes, wrapped under the password key (7.5) | On the device for the session, in the local store as base64url (`credentials.rs` `remember_account_key`). Never sent in clear |
| Login proof | `Argon2id(password, login_salt)` with the same parameters and Argon2's secret input `K = "counted-login-v2"` (`derive_login_proof`) | Sent at registration, at email verification and at every login. The server stores `SHA-256(proof)` **[Not independently verified]** |
| X25519 keypair | `crypto_box::SecretKey` from 32 random bytes | Public key in clear on the server; private key wrapped under the account key (section 7) |
| ML-KEM-768 key | A 64-byte seed (`generate_kem_seed`), expanded by `ml-kem`'s `DecapsulationKey::from_seed` | Encapsulation key (1184 bytes) in clear on the server; seed wrapped under the account key (7.1) |
| Recovery key | 32 random bytes, shown once as 52 characters of the RFC 4648 base32 alphabet in 13 groups of four ([`recovery_key.rs`](packages/ui/src/auth/recovery_key.rs)) | With the user. The server stores a wrap under a key derived from it and a hash of a second derived secret (7.5) |
| Creator secret | 32 random bytes, for a project created without an account (8.4) | In the creating device's local store only. The server stores its SHA-256 until it is used |

- `kdf_salt` and `login_salt` are 16 random bytes each, generated by the client at registration and
  stored by the server, which returns them at login. The client refuses a salt that is not 16
  bytes, and an `auth_version` other than 2, before deriving anything
  ([`credentials.rs`](packages/ui/src/auth/credentials.rs) `checked`, `account_key_of`).
- **`K` is a public constant**, not a secret. It makes the login proof a different function of the
  password than the password key, so that the server does not receive the password key even if it
  serves `login_salt = kdf_salt`. It adds no secrecy.
- The server receives the proof, not the password. Anyone holding `login_salt` and
  `SHA-256(proof)`, or `kdf_salt` and any blob under the password key (`amk_wrap`, or at epoch 0
  any account blob; a database dump or a backup),
  and any server that receives proofs, can run an offline guessing attack at one Argon2id
  (64 MiB, t = 3) per guess. A guessed password yields the account key and every escrowed project
  key (section 7.4).
- Salts are served by the server at login. A hostile server can serve the same `login_salt` to many
  accounts and then test each password guess against all of their proofs at once.
- `login_salt` is kept for the account's life, a password change, a recovery and a reset included,
  so that the salt served for an address never changes: an address with no account is answered
  with a stable fake salt, and a real one that changed would tell that the address has an account.
  An offline search run against one dump therefore also covers later proofs of the same account.
- The proof is a bearer credential: whoever captures one can log in (sessions, ciphertext, account
  deletion) without learning the account key. Deleting the account takes the proof, not the session
  alone, from the key-lifecycle clients on (section 1); the session-only route is refused once the
  server's floor reaches them **[Not independently verified]**.
- **Key lifecycle** (7.5). The password can be changed: the master key is wrapped under the new
  password key, and the account first moves to a random master key if it was at epoch 0. "Someone
  may know my password" also replaces the master key and both halves of the keypair. A recovery key
  restores the master key with the emailed link. Whoever held a leaked password keeps the project
  keys they already opened, until each of those projects changes its key (8.5).
- A new password must be 12 to 128 **bytes** of UTF-8 (`password_error_key`, checked when a
  password is set; clients up to mobile 3.2.7 and web v1.24.3 accepted 8). Login checks no length,
  so older accounts keep their password until they change it. There is no strength check.
  A new password is **NFC-normalised** before derivation (`nfc` in
  [`credentials.rs`](packages/ui/src/auth/credentials.rs)). A sign-in derives from the NFC form
  and, only when the typed password is not NFC and that proof is refused, from the raw bytes, which
  is what passwords set by earlier clients were derived from (`password_forms`). Such a password,
  composed differently on two platforms, still derives two keys until it is changed.
- p = 1 because the WebAssembly build is single-threaded.

**Encodings.** A key, wherever it appears as text (fragment, local store, inside a wrap), is
**base64url without padding** (RFC 4648 section 5), 43 characters. `ct` and `iv` are **standard
base64 with padding** (RFC 4648 section 4), and so are, as exceptions, the key inside a rotation
box and the public keys of a directory entry (8.6), the `rotatedFrom` hashes (8.5) and the creator
secret and its verifier (8.4). The project token travels as base64url without padding (8.1).

## 5. Wire format v1

### 5.1 The encrypted pair

Every encrypted value is an `EncryptedPair` ([`shared/src/lib.rs`](packages/shared/src/lib.rs)):

```
ct = base64(XChaCha20-Poly1305-Encrypt(key, nonce, plaintext, aad = empty))   // ciphertext || 16-byte tag
iv = base64(nonce)                                                           // 24 random bytes
```

- A fresh random nonce is drawn for every encryption (`seal` in [`crypto.rs`](packages/ui/src/crypto.rs)).
  With 192-bit random nonces, the probability of a nonce collision after q encryptions under one key
  is about q² / 2^193.
- `open` rejects an IV that does not decode to exactly 24 bytes, and any tag failure.
- **No associated data is bound.** A ciphertext is not tied to its project, table, row or purpose.
  Within one project, a UUID holder or the server can duplicate a row (a copied expense is a
  complete, valid duplicate), swap two rows' payloads, serve a row's earlier ciphertext (an expense
  as it was before an edit), or leave a row out. None of this is detected. Swapping two participant
  rows reassigns who paid and who owes in every expense, since expenses name participants by row
  id. Swapping two members' payment-method copies (8.3) shows one member's IBAN under another's
  name. Across projects the key differs, and a moved row does not open. Account-key blobs: 7.3.
  From 3.4.0 a participant, expense, rule or history payload also seals its own `slot`, and a
  reader refuses a row whose `slot` is not that of the list it was served in (15.9.2, R1), so a
  blob moved from one of those lists to another no longer opens as the other kind. A row without a
  `slot` (written before 3.4.0 and not rewritten since), and any duplicate, swap, replay or
  omission within one list, stay as above.
- **The AEADs are not key-committing.** Several checks treat "the project row opens under K" (AEAD
  check passed and the plaintext parsed as `ProjectPayload`, `decrypt_project` in
  [`decrypted.rs`](packages/ui/src/decrypted.rs)) as evidence that K is the project's key: key
  adoption (section 6), the escrow pull (7.2), the invitation check (9.1), and the missing-key
  screen. The rotation switch (8.5) relies on it too, with a weaker parse: any JSON whose
  `rotatedFrom` names the held key. Ciphertexts that pass Poly1305 under two chosen keys are known to be easy to build (Len,
  Grubbs and Ristenpart, "Partitioning Oracle Attacks", USENIX Security 2021). Whether one can also
  parse as a `ProjectPayload` under both keys has not been analysed. In practice the active server
  does not need one: it can serve a row encrypted under its own key and offer that key (section
  9.1). Building a ciphertext that opens under two keys takes both keys, so a party that does not
  hold K cannot make a row that opens under K and under a key of its own; the party left is one
  that holds K, such as a former member colluding with the server, already listed in 14.3. This is
  an argument for reviewers to check, not an analysis. Partitioning oracles against the password
  key give the server nothing beyond the offline search it already has (section 4).
- The plaintext is UTF-8. Every value is JSON (`encrypt_json`), except the untyped key wraps of
  section 7.1, the untyped friend labels of section 9.3 and the invitation box of section 9.1, whose
  plaintexts are bare strings. Padded values (5.3) are JSON followed by spaces.

### 5.2 Payloads

Each row's sensitive fields are serialised as one JSON object and encrypted as one pair. The
payload structs in [`shared/src/lib.rs`](packages/shared/src/lib.rs) (`ProjectPayload`,
`UserPayload`, `ExpensePayload`, `HistoryPayload`, `PaymentPayload`, `Preferences`,
`PaymentMethods`) and in [`recurring/model.rs`](packages/ui/src/recurring/model.rs)
(`RecurringPayload`, `Template`) are the source of truth. They use `camelCase` keys. Optional
fields are omitted when absent (`skip_serializing_if`), except `Preferences.language`, which is
written as `null`.

`ProjectPayload`, `ExpensePayload`, `Preferences`, `RecurringPayload` and `Template` keep the keys
they do not know in a `#[serde(flatten)] extra` map and write them back, so an older client that
edits a row does not drop a field added by a newer one. `UserPayload`, `HistoryPayload` and
`ExpenseShare` have no such map before 3.4.0. From 3.4.0 four payloads carry an entity id and the
name of their slot (15.9.2).

### 5.3 Padding

`encrypt_padded_json` appends ASCII spaces to the JSON text until its length is
`max(256, next_power_of_two(len))` bytes (`pad_json` in [`shared/src/lib.rs`](packages/shared/src/lib.rs)).
JSON parsers ignore trailing whitespace, so reading needs no change.

A blob whose ciphertext the server caps (`encrypt_padded_json_within` in
[`crypto.rs`](packages/ui/src/crypto.rs)) is padded the same way, but never past the largest
plaintext whose ciphertext fits the cap: `floor(cap / 4) * 3 - 16` bytes, the cap counting base64
characters. The top bucket then holds every length from the previous power of two up to that
limit. A plaintext already over it is not padded, and the server refuses it as it would unpadded.
The caps are `MAX_PREFERENCES_LENGTH` (4096, top bucket 3056 bytes), `MAX_PAYMENT_METHODS_LENGTH`
(32768, top bucket 24560 bytes) and `MAX_FRIEND_LABEL_LENGTH` (1024, top bucket 752 bytes), in
[`shared/src/lib.rs`](packages/shared/src/lib.rs). The friend pins (9.2), capped at
`MAX_FRIEND_PINS_LENGTH` (1 MiB), start their power of two at 320 bytes per entry instead of 256.

Not every blob is padded; see the table below. The length leaks are in section 12. Clients up to
mobile 3.2.7 and web v1.24.3 wrote preferences, payment methods and friend labels unpadded, and
those blobs keep their exact length until they are saved again.

### 5.4 Ciphertext inventory

The last column gives examples. Every writer outside tests follows its row's padding rule.
"account" is the account master key (7.5).

| Blob | Key | JSON | Padded | Written in (examples) |
| --- | --- | --- | --- | --- |
| Project payload | project | `ProjectPayload` | yes | [`add_project_modal.rs`](packages/ui/src/projects/modals/add_project_modal.rs), [`edit_project_modal.rs`](packages/ui/src/expenses/modals/edit_project_modal.rs), [`decrypted.rs`](packages/ui/src/decrypted.rs) |
| Participant payload | project | `UserPayload` | yes | [`add_project_modal.rs`](packages/ui/src/projects/modals/add_project_modal.rs), [`edit_project_modal.rs`](packages/ui/src/expenses/modals/edit_project_modal.rs) |
| Expense payload (amount, date, name, payers, debtors, author) | project | `ExpensePayload` | yes | [`add_expense_modal.rs`](packages/ui/src/expenses/modals/add_expense_modal.rs), [`edit_expense_modal.rs`](packages/ui/src/expenses/modals/edit_expense_modal.rs) |
| Recurring rule (template, schedule, cursor, seed) | project | `RecurringPayload` | yes | [`recurring/requests.rs`](packages/ui/src/recurring/requests.rs) |
| History entry (summary, actor, action, entity) | project | `HistoryPayload` | yes | [`delete_expense_action.rs`](packages/ui/src/expenses/helpers/delete_expense_action.rs), [`edit_project_modal.rs`](packages/ui/src/expenses/modals/edit_project_modal.rs), [`recurring/requests.rs`](packages/ui/src/recurring/requests.rs) |
| Claim label (claimant's display name) | project | string | yes | `claim_label` in [`crypto.rs`](packages/ui/src/crypto.rs) |
| Shared payment methods, per project | project | `PaymentMethods` | yes, within the cap | `project_copies` in [`payment_methods.rs`](packages/ui/src/payment_methods.rs) |
| Display name | account | string | yes | [`register_page.rs`](packages/ui/src/auth/register_page.rs) |
| Preferences | account | `Preferences` | yes, within the cap | [`preferences.rs`](packages/ui/src/preferences.rs) |
| Payment methods | account | `PaymentMethods` | yes, within the cap | `save_payment_methods` in [`payment_methods.rs`](packages/ui/src/payment_methods.rs) |
| Friend-request label (an email address or a participant name) | account | string; bare text from older clients | the string within the cap; bare text **no** | `write_label` in [`friends_service.rs`](packages/ui/src/friends/friends_service.rs) |
| Friend pins (9.2) | HKDF of account, `counted-friend-pins-v1` | `FriendPins` | yes, from 320 bytes per entry, within the cap | `seal` in [`friend_pins.rs`](packages/ui/src/friends/friend_pins.rs) |
| Escrowed project key | account | `KeyWrap`, or bare fragment when untyped | no (fixed size) | `wrap_key` in [`crypto.rs`](packages/ui/src/crypto.rs) |
| Private key | account | `KeyWrap`, or bare fragment when untyped | no (fixed size) | `wrap_key` in [`crypto.rs`](packages/ui/src/crypto.rs) |
| ML-KEM seed | account | `KeyWrap` (`account-kem`) | no (fixed size) | `wrap_kem_seed` in [`crypto.rs`](packages/ui/src/crypto.rs) |
| Master-key wrap | password key | `KeyWrap` (`amk`) | no (fixed size) | `wrap_amk` in [`crypto.rs`](packages/ui/src/crypto.rs) |
| Recovery wrap | `rk_key` (7.5) | `KeyWrap` (`amk-recovery`) | no (fixed size) | `wrap_recovery` in [`crypto.rs`](packages/ui/src/crypto.rs) |
| Member-key directory entry (a member's two public keys) | project | `{"use":"member-key",..}` | no (fixed size) | `member_key_entry` in [`rotation.rs`](packages/ui/src/rotation.rs) |
| Invitation box (project key for a friend), until floor 3.2.10 | X25519 pair | bare fragment | no (fixed size) | `box_project_key` in [`crypto.rs`](packages/ui/src/crypto.rs) |
| Invitation box, from floor 3.2.10 | hybrid, sender-authenticated (9.1) | `{"use":"invite",..}` | no (fixed-length fields) | `box_for` in [`friends_service.rs`](packages/ui/src/friends/friends_service.rs) |
| Rotation box (new project key for a member who stays) | hybrid (8.6) | `{"use":"rotate",..}` | no | `seal_box` in [`rotation.rs`](packages/ui/src/rotation.rs) |
| Queued offline op: its label, and a project edit's name, description and emoji (local only, never sent; the queue also holds the finished requests of 15.9.5 with their payload and history pairs) | project | string, tuple | no | [`offline_queue.rs`](packages/ui/src/common/offline_queue.rs), [`edit_project_modal.rs`](packages/ui/src/expenses/modals/edit_project_modal.rs) |
| `PaymentPayload` (amount, direction), rows written by older clients only | project | `PaymentPayload` | no | no longer written |

### 5.5 Rows that do not open

An expense row that fails to decrypt is dropped from every figure, with its payments, and counted,
and the page says that some expenses are unreadable rather than showing partial totals as complete
([`project_data.rs`](packages/ui/src/expenses/helpers/project_data.rs)). A participant row that fails
to decrypt is left out of the participant names and is not counted. A project row that does
not open under the held key shows the missing-key screen. A key rotation does not re-encrypt rows
that fail to decrypt; it sets them aside (8.5).

A row that opens is still hostile input: a key holder controls the JSON every member's client
parses. Property tests feed arbitrary strings to the project, participant, expense, payment,
recurring-rule, history, payment-method and claim-label decoders. They also feed arbitrary rows,
with any `f64` amount, ids at the `i32` bounds, dates at the limits of `shared::time` (-9999 to 9999) and past them, junk types, and
participants carrying any claim label and payment-method copy, through what each page computes from them: the
expenses page (totals, balances, settlement), the charts, my spending and budgets, the recurring
rules (schedule, split, materialisation), the history and the exports. They check that nothing
panics and that totals stay finite. The strategies are in
[`hostile.rs`](packages/ui/src/common/hostile.rs); each page's test is a `hostile_payloads` module
next to its code. Not covered: the rendering itself and the locale formatting, which needs the UI
runtime.

The same checks run under libFuzzer ([`packages/ui/fuzz`](packages/ui/fuzz),
[`fuzz.rs`](packages/ui/src/fuzz.rs)): each page's property test calls an `exercise_hostile`
function that the fuzz target calls too. The `decoders` target feeds raw bytes as plaintext to
every decoder above, `Preferences`, both key-wrap uses and the share-link parser; the `pages` target
reads them as rows. Campaign of 2026-11-01, one hour per target: 1,245,755 inputs to `decoders`
and 71,455 to `pages`, no crash.

## 6. Key distribution

A share link is built from the project id and key, never read from the address bar
([`share_link.rs`](packages/ui/src/common/share_link.rs) `share_url`, `share_link_for`):

```
https://counted.fr/projects/<uuid>#<base64url(project_key)>
counted://projects/<uuid>#<base64url(project_key)>          (app deep link)
```

- Browsers do not send the fragment in HTTP requests or in `Referer`. It is readable by any script
  running in the page, and by every app, chat or clipboard tool the link passes through. The link is
  the key: whoever sees it can read the project.
- On the web, once the key is stored, `clear_hash` replaces the current session-history entry with
  the path alone ([`web_dom.rs`](packages/ui/src/common/web_dom.rs),
  [`use_project_store.rs`](packages/ui/src/expenses/hooks/use_project_store.rs)). Whether the browser
  had already written the full URL to its global history or a sync service is outside the app's
  control. A key that was refused (below) stays in the address bar.
- `parse_share_link` accepts only the project route, and is the only parser for links that arrive
  as deep links or are pasted into the app.
- The `counted://` scheme is not exclusive: any installed app can register it and receive the link,
  key included. Verified `https` app links do not have this problem.
- **Adopting a key** (`adoption`, `adopt_project_key` in
  [`membership.rs`](packages/ui/src/common/membership.rs)). "Opens" below means `decrypt_project`
  succeeds: AEAD check, then a parse as `ProjectPayload`.
  - A device that holds no key for the project takes the candidate, unchecked.
  - A held key that has opened the project on this device is never replaced, except by a key that
    passes the rotation rule of 8.5, whether it comes from a new link, an invitation, a rotation
    box or escrow. The device knows the held key has opened the project
    from `key_opened`, a flag set in its local store the first time the held key opens a project row
    the server returns, or because the held key opens the project row the device has cached (its own
    entry, or the cached projects list). The flag survives the caches being dropped and is reset
    only when the stored key changes.
  - A held key without that proof (a wrong link stored earlier, or a key pulled from escrow and
    never opened) is replaced only by a candidate that opens the cached project row, or, when
    nothing is cached, the row the server returns now (fetched with the candidate's claim token),
    and only once the user confirms (`adoption`, `answer_key_offer`): the device names the project
    the candidate opens and asks whether to use the new key. Cancel writes nothing, so the held
    key, its `key_opened` and its `chain_seen` stay as they were, and opening the same link again
    asks again. One opening asks once: a check that began before the answer, or that the same
    page runs again when the account or its key resolves, does not ask a declined swap again.
    A confirmation is dropped if the held key changed or opened the project while the
    question was up. A candidate whose served row names the held key in `rotatedFrom` (8.5)
    switches without the question. Offline with nothing cached, the held key stays and nothing is
    asked.

  Both rows are the server's word: the check stops a wrong link given to an honest server, and the
  question stops a hostile server that chose the candidate and serves a row encrypted under it,
  since nothing replaces the held key without a link or invitation the user opened and then a
  second, explicit yes. Installs older than 3.2.8 check every candidate against
  the served row only (section 9.1); clients built before 2026-11-06 replaced an unproven held key
  without asking.

## 7. Account-key blobs and key escrow

### 7.1 Wraps

A project key or the private key is stored under the account key as a wrap (`wrap_key`,
`open_wrap`, `unwrap_key` in [`crypto.rs`](packages/ui/src/crypto.rs)):

- **Untyped**: `encrypt(account_key, base64url(key))`. The plaintext says nothing about its purpose.
- **Typed**: `encrypt_json(account_key, KeyWrap)`, where `KeyWrap` serialises as
  `{"use":"escrow","project":"<uuid>","key":"<base64url>"}` for a project key, or
  `{"use":"account-sk","key":"<base64url>"}` for the private key.

`open_wrap(use)` decrypts. If the plaintext parses as a `KeyWrap`, it returns the key only if
`(use, project)` match the expected purpose. Otherwise it reads the plaintext as a bare fragment
and marks the result untyped. A JSON string (such as a typed friend label) parses as neither.

Three more uses exist only typed, each opened by its own function with no untyped fallback (7.5):

```
amk_wrap      = encrypt_json(password_key, {"use":"amk","account":"<uuid>","epoch":<n>,"key":"<base64url>"})   // open_amk
recovery_wrap = encrypt_json(rk_key, {"use":"amk-recovery","account":"<uuid>","key":"<base64url>"})          // open_recovery
kem_wrap      = encrypt_json(account_key, {"use":"account-kem","key":"<base64url of the 64-byte seed>"})      // open_kem_seed
```

`open_amk` returns the key only for the account and epoch the server serves, and `open_recovery`
only for the account.

From the F2a floor (15.10) the typed escrow wrap also names the epoch of the key it wraps,
`{"use":"escrow","project":"<uuid>","epoch":<n>,"key":"<base64url>"}`, which the switch rule
and the pin of 15.10.3 and 15.10.4 read; `KeyWrap` already carries an optional `epoch`, so every
reader the floor admits parses it. A wrap that names no epoch, written before the floor, is a
candidate only for an empty slot (7.2).

### 7.2 Escrow

For an account holder, each project key is pushed to the server as a wrap on the membership row,
so that a new device can fetch it ([`membership.rs`](packages/ui/src/common/membership.rs)
`ensure_membership`). Escrow is not optional for an account holder. The membership write also
carries the claim token (section 8.1). The server stores the wrap and the claim label only if the
token matches the project's verifier; otherwise it drops both. If the write also claims a
participant, the claim is refused (the single-project write fails with 403, the batch keeps the
membership without the participant). Without a claim the membership is recorded if the account
already holds the project, or the token matches, or the project has no verifier;
otherwise a new membership is refused (403, or dropped from the batch) **[Not independently
verified]**.

When pulling (`apply_pull` in [`account_sync.rs`](packages/ui/src/common/account_sync.rs)), a device:

- ignores a wrap for a project it already holds a key for (after that project's key changed, a
  typed escrow row is instead a candidate for the switch of 8.5);
- refuses a key equal to the account's own private key;
- refuses an untyped wrap once a previous pull has opened a typed one for this account (7.3);
- if it has a cached copy of the project row, keeps the key only if it decrypts that row. **A fresh
  device has no cached row, so it adopts the escrowed key without this check.** The server cannot
  create a wrap without the account key: on a fresh device it can only substitute another genuine
  untyped blob under the same account key (7.3).

### 7.3 Typed wraps and their downgrade window

Mobile clients older than 3.2.6, and web builds served before the same release, read only untyped
wraps; the server refuses those mobile clients **[Not independently verified]**. Current clients
write every wrap typed, the private key's included at keypair creation (`wrap_key` in
[`crypto.rs`](packages/ui/src/crypto.rs)), and re-wrap an untyped private key or escrow row typed
at session start and on the projects page (`typed_rewrap` in
[`credentials.rs`](packages/ui/src/auth/credentials.rs), `to_push` in
[`account_sync.rs`](packages/ui/src/common/account_sync.rs)). `Account.typed_wraps`, which the
server set, is gone since 3.3.0. Clients up to mobile 3.2.7 and web v1.24.3 wrote typed wraps only
while the server reported it true.

A device records each account for which it has opened a typed wrap
(`LocalStorageState.typed_wrap_accounts`), in an escrow pull or at session start when the private
key it is served is typed, and refuses untyped wraps for it from then on.
Untyped rows served in the same response as the first typed one are still accepted
(`apply_pull` decides `raw_ok` once, before the loop). This is deliberate. While accounts migrate,
one response legitimately holds typed rows next to untyped rows that no device has re-wrapped yet,
and refusing those would leave their projects without a key on a new device. Closing the window
would also gain nothing against a hostile server: it chooses what each response holds, and can
leave the typed rows out of the response in which it serves an untyped one.

Residual: a device that has never opened a typed wrap for an account accepts untyped ones. A
hostile server can keep a device in that state, a new one for instance, by never serving it a
typed wrap (dropping re-wrap writes, serving untyped blobs it kept from before). Under an untyped
wrap, a server can serve one account-key blob in another's slot: an escrow row of one project as
another's (stopped by the cached-row check only when a row is cached), or a friend label as a key.
That last swap is stopped for labels written as JSON strings (section 9.3). A label written as
bare text opens as a key if it happens to be a valid 43-character fragment, which a co-member
choosing a participant's name can arrange.

Display name, preferences, payment methods and friend labels carry no type at all. A server can
serve one in another's slot. The client then shows the wrong content or fails to parse it.

### 7.4 What escrow costs

Escrow is mandatory for account holders. An escrowed project key changes only when its project's
key does (8.5), and a password change leaves it under the same master key (7.5). Without escrow,
the database and a user's password reveal that account's display name, preferences and payment
methods. With escrow they also reveal every project key the account holds, and so every project's
content. Escrow is the only key-recovery path for a lost device, and anonymous members (no account)
have none. A recovery key (7.5) covers a forgotten password; without one, a reset starts the
account over and its escrowed keys are lost to it.

### 7.5 Master key, password change and recovery

[`account_key.rs`](packages/ui/src/auth/account_key.rs),
[`account_rotation.rs`](packages/ui/src/auth/account_rotation.rs),
[`recovery_key.rs`](packages/ui/src/auth/recovery_key.rs). Off on the server until its client
floor allows (section 1).

- **Epochs.** At `amk_epoch` 0 the master key is the password key. From epoch 1, `amk_wrap` holds a
  random master key under the password key (7.1). A device opens it only for the account and
  epoch served, and uses it only if it opens the private key whose public half is served
  (`master_key`). It pins the highest epoch it has opened for the account and refuses a lower one:
  a lower one is the account fault of 15.10.7 A5, never a changed key, so a sign-in or a password
  change on that device says so, keeps no key and sends nothing; a device with no pin cannot tell
  (backlog 0.116). A recovery with the key, a reset request and a reset's undo, which write a new
  epoch, say so too on that device, before anything is sent (backlog 0.118). The owner's way back
  is the fault's own: another device, a fresh install or an erased one holds no pin and goes
  through as before, and a signed-in device keeps its keys and resumes once the server catches up;
  after 24 hours its banner points to Erase this device (15.10.7 A5, backlog 0.119).
  Only a holder of the password key can write a wrap that opens, so one that opens to a master key
  opening no served private key is a server fault (15.8.1), never a changed key: sign-in says so
  and keeps no key, and a device catching up keeps the key it holds, signed in, in the account
  fault state (backlog 0.74). There a routine password change says so and sends nothing, and a
  compromise rotation goes through: it writes a fresh keypair and reads the old private key only to
  drain the rotation boxes; it drops those it cannot open, as any box that does not open, and their
  projects wait for a new link (backlog 0.117). After 24 hours the fault's banner offers that
  rotation, through the password sheet's own confirmation (15.10.7 A5, backlog 0.123). A wrap that
  does not open is the changed key.
  At epoch 0 a sign-in makes no such check: a served public key that is not the private key's is
  caught by the keypair check wherever a key is used (`own_keys`, `my_private_key`) and shown as a
  warning, and a session restored from the cookie runs no key check at all beyond the epoch.
  Every write of a blob under the master key names the epoch it was made under; the server refuses
  a stale one with 409 `ACCOUNT_KEY_CHANGED` **[Not independently verified]**, and the device then
  catches up with the wrap served or asks for the password again.
- **Password change.** The request carries the current proof, a new proof over the same
  `login_salt`, a new `kdf_salt` and the master key wrapped under the new password key. At epoch 0
  the account first moves to a fresh master key: every account blob is decrypted and the same
  bytes sealed under it, and the request must cover exactly the escrow rows and friend labels the
  server lists; a blob that does not open is sent as missing and cleared. Past epoch 0 only
  `amk_wrap` changes. The keypair is kept, so friend codes do not change. Other sessions are
  deleted **[Not independently verified]**.
- **Compromise rotation** ("Someone may know my password"): a password change that always moves to
  a fresh master key, with a fresh X25519 key and ML-KEM-768 key. Friends see this account's code
  change (9.2), and pending invitations are dropped **[Not independently verified]**. Whoever had
  the password keeps the project keys they opened; only each project's key rotation (8.5), or from
  the F2a floor the forward switches committed with it (15.10.5), cuts them off from later rows.
  **The recovery key in it** (decided by the owner on 2026-12-09, backlog 33.44; from the F2a
  build): the flow asks for the recovery key, typed, pasted or opened from its saved file, with "I
  don't have it" beside. Typed, the new master key is wrapped again under that same key
  (`recovery_wrap` under its `rk_key`), so no new recovery key is made and nothing waits 72 hours;
  from the F2b floor the same key signs the revocations of 15.8.4. A new recovery key is made only
  when the user says the recovery key itself leaked, or when the account has none, and it is shown
  and confirmed as saved before the commit is sent, never after: a commit whose answer is lost is
  settled by reading what landed (backlog 33.31), so no outcome leaves the account with a recovery
  key its user never saw. Without a recovery key a compromise rotation still runs, and from the F2b
  floor its memberships take the re-join of 15.8.4 (R4). During an operator freeze (15.10.7, A4) the
  password change goes through at once, past epoch 0 only `amk_wrap` changing and the other sessions
  deleted (at epoch 0 the move to epoch 1 is a pinned fact and waits for the thaw: decided by the
  owner on 2026-12-09, backlog 0.48), and the device finishes the key rotation on its own once the freeze ends; the account
  shows "Password changed", and Security "Securing...", until then.
- **Recovery key.** With the account id (its 16 bytes) as salt, so that one search does not cover
  every account:

  ```
  rk_key            = HKDF-SHA256(salt = account_id, ikm = recovery_key, info = "counted-recovery-v1")       // 32 bytes
  auth              = HKDF-SHA256(salt = account_id, ikm = recovery_key, info = "counted-recovery-auth-v1")  // 32 bytes
  recovery_wrap     = the amk-recovery wrap of 7.1, under rk_key
  recovery_verifier = SHA-256(auth)                                                                          // stored by the server
  ```

  Setting a key needs the password's proof (at epoch 0 the account first moves to a fresh master
  key, as above). Replacing one with the current key typed takes effect at once (decided by the
  owner on 2026-12-09), and from the F2b floor is written in each roster under the current key's
  recovery signing key (15.8.4); replacing one with the password's proof alone takes effect 72 hours
  later, the current key's `auth` cancelling the replacement, and moves no roster's recovery signing
  key (15.8.4). From the F2a build a device computes the recovery signing key whenever a recovery key
  is saved, typed or opened from its file (15.8.4). Recovering takes the emailed link and `auth`; the server then serves the wrap,
  and the client sets a new password over the same master key **[Not independently verified]**.
  The wrap carries no epoch, so a wrap kept from an earlier generation still opens.
- **Reset without the recovery key** gives the account new keys, 72 hours after the request.
  Only the proof of a password, or a recovery key, in place at least 72 hours when it was requested
  cancels it (the age rule; the server dates a password to the end of the day it was set, so 72 to 96
  hours in effect, backlog 25.43), and a request that would move `amk_epoch` meanwhile cancels it the same
  way or is refused (A3). The request names the `amk_epoch` its wrap is typed for, minus one, and is
  refused if that is no longer the account's. A second request while one is pending replaces the
  queued keys and restarts the 72 hours, but keeps the first's request time and the credentials that
  may cancel it (backlog 0.96). While it is pending, while a recovery-key replacement
  is pending, or while a generation a compromise rotation or an epoch-0 change retired can still be
  restored with its recovery key, deleting the account is refused with 403 `DELETION_HELD` unless
  the request also carries what would cancel that hold: the reset's age-rule password or key, a key
  recovering accepts, the oldest such generation's key (backlog 0.68, 0.94); a deletion carrying the
  reset's age-rule password or key cancels the reset in its own transaction (backlog 0.97). What it supersedes is kept 30 days and served only after the old password's proof **[Not
  independently verified]**. The new keys open none of the old escrow rows: a project comes back
  from a device that still holds its key, or from a share link; from the F2b floor a project whose
  roster holds a membership of the account comes back by the re-join of 15.8.4 (R4), on its own
  where the account is the project's only account member.
- **What a routine password change does not do**: change the master key. An old password together
  with an old copy of `amk_wrap` (a backup, for instance) still yields the current master key and
  every blob under it. A compromise rotation is what replaces it.

## 8. Project keys: derived values, roles and rotation

### 8.1 Claim token and verifier

To claim a participant as their identity, to escrow the key, to rewrite a project's history, and
from the key-lifecycle clients on (section 1) for every request about a project, a client proves it
holds the project key:

```
claim_token    = SHA-256("counted-claim-v1" || project_key)       // 16 ASCII bytes, then 32 bytes
claim_verifier = SHA-256(claim_token)                             // stored by the server
```

The client sends the token. The server hashes it and compares it with the verifier **[Not
independently verified]**. A project created by a current client sends its verifier at creation. A
project created before verifiers existed has none until one of its admins (8.4) presents a token,
which becomes the verifier; a project without an admin keeps none. Until then claims and escrow are
unchecked **[Not independently verified]**. Neither value reveals the key. Once the server has seen
a token, which happens on every membership write and, below, on every request, it can present it
itself: a claim proves key possession to an honest server only.

**The key as the capability.** Key-lifecycle clients send the token with every request about a
project: in the `x-project-token` header, base64url without padding, never in the query string;
the batch routes carry one token per project in their body
([`project_token.rs`](packages/ui/src/common/project_token.rs)). Once the server enforces it, a
project with a verifier answers only to its token: 403 `PROJECT_KEY_REQUIRED` without it, and a
batch leaves the project out. Projects without a verifier stay open to anyone holding the id.
Leaving a project, creating one and the invitee's own invitation routes need no token **[Not
independently verified]**. From format v2 a leave carries the tombstones of the leaver's claim
label, payment-method copy and badge copy and the project's manifest, and so needs the token too
(15.2, backlog 0.145 (b)).

**After a key rotation** (8.5) the server keeps every earlier verifier. A request whose token
matches one of them answers 403 `PROJECT_KEY_ROTATED`, which sends the device looking for the new
key, and the projects list's batch sync answers such a project with `rotated` set and nothing else
(`ProjectSync.rotated` in [`shared/src/lib.rs`](packages/shared/src/lib.rs)) **[Not independently
verified]**. The server thus tells requests from holders of an older key apart from requests with
no key at all.

### 8.2 Claim label

When an account claims a participant, its display name is decrypted under the account key and
re-encrypted, padded, under the project key, so that the other members can see who claimed it
(`claim_label`). Anyone holding the project key can read it. A UUID holder without the key learns
only that the participant is claimed, and the label's padded length.

### 8.3 Shared payment methods

A user's payment methods (IBAN, wallet handles) are encrypted under the account key. The ones the
user marks as shared are copied, padded within the cap (5.3), under the key of every project where the device
holds the key and an identity (`project_copies`). Any project key holder can read the copy.

The copies have one write path: a save replaces all of them, and the client
sends `expected_iv`, the nonce of the account blob it started from, which the server must still
hold **[Not independently verified]**. Because every encryption draws a fresh nonce, the IV serves as
a compare-and-swap token (unordered, not a version number). Unsharing asks the server to delete copies. A dishonest server can keep serving
an old copy, and members cannot tell. A key rotation (8.5) re-seals only the rotating admin's own
copy and clears the others, which their owners' devices write back under the new key.

### 8.4 Project roles and proof of creator

Only an admin can change a project's key or remove a member (8.5). The role is a clear column on
the membership row, `admin` or `member`, and the server checks it on the role and rotation routes
**[Not independently verified]**. It is in clear because the server must act on it when the last
admin leaves, and the server already knows who belongs to each project.

- **Who.** The account that creates a project is its admin. An admin can make another account
  member admin, take the role from another admin, or give it up. Members without an account cannot
  hold it: they have no identity a server check can bind to.
- **Who may invite.** Any account member, admin or not, may invite: share the link or invite a
  friend, the server checking only that the account holds the project. From v2 an invitation
  carries a vouch, and only an admin's vouch can grant admin (15.8.3; decided by the owner on
  2026-12-13, backlog 37.50 (a)).
- **Succession.** When the last admin's membership goes (leaving, account deletion, a reset, a
  removal) or the last admin gives the role up, the account member who joined first among those
  holding the key (an escrowed key or a claimed participant) becomes admin, in the same database
  transaction. With no such member the project has no admin **[Not independently verified]**.
- **Proof of creator.** A project created without an account gets a creator secret: 32 random
  bytes from the creating device, kept in its local store as standard base64, never in a link, an
  escrow row or a synced payload ([`creator_proof.rs`](packages/ui/src/common/creator_proof.rs)).
  The project is created with

  ```
  creator_verifier = base64(SHA-256(creator_secret))      // CreatableProject.creator_verifier
  ```

  When that device signs in, it writes its escrowed membership, then sends the secret with its
  session and the project token. The server makes the account admin only while the project has no
  admin and only for a membership that holds the key, then deletes the verifier, so the secret
  works once **[Not independently verified]**. The demo and projects created signed in carry none.
  A cleared store loses the secret. `ProjectDto.has_creator_proof` tells other devices that only
  the creator can still become admin.
- **Projects without an admin** (created without an account by a client before the key lifecycle,
  or whose last key-holding account member left) cannot change their key. Removing someone there
  only hides the participant (`removed` inside its payload), and the app says that this does not
  revoke access.
- **The role is not cryptographic.** Any key holder can still write any row (section 2), and a
  hostile server can grant or withhold the role as it likes. It cannot use the role to rotate a key
  it does not hold (8.5).

### 8.5 Key rotation

An admin's device replaces the project key K1 by a fresh K2, re-encrypts every row under it, and
switches the project in one transaction ([`rotation.rs`](packages/ui/src/rotation.rs),
[`rotation_flow.rs`](packages/ui/src/rotation_flow.rs); routes in
[`rotation_controller.rs`](packages/api/src/projects/rotation_controller.rs)). The server refuses a
rotation until it refuses older clients and enforces project tokens **[Not independently
verified]**: an older client could not follow it, and without tokens K1 would keep reading the
project by id.

1. **Freeze.** The admin starts a rotation (session, K1's token, role). For one hour, or until the
   commit or an abort, every write to the project's rows answers 409 `PROJECT_ROTATING`;
   membership rows are not frozen. One rotation at a time per project; read-only and demo
   projects are refused **[Not independently verified]**. Without the freeze, a member being
   removed, who holds K1 and a valid token until the commit, could keep writing rows and make every
   commit fail. The app asks whoever is refused to try again in a moment. The admin's device draws
   the rotation's random id: a start whose answer was lost is aborted by it, and a start sent again
   with it by the same admin is answered with the live rotation, its staged rows dropped and its
   hour not extended, while any other start still gets 409 **[Not independently verified]**.
2. **Staged rewrite.** The device reads every row in pages of `ROTATION_PAGE` (200), set by set
   (`ROTATION_TABLES`: the project row, participants, expenses, payments, recurring rules,
   history, and the admin's own claim label and payment-method copy), and uploads them
   re-encrypted. Another member's label or copy has one writer, that member's account: the server
   refuses to stage it **[Not independently verified]**, the commit clears it, and the member's
   device writes it back under K2. The project row
   must open under K1, or the rotation stops there: a wrong key never reaches the commit. Every
   other row is decrypted to bytes and the same bytes are sealed under K2 with a fresh nonce
   (`reseal`), so padding, fields this client does not know and plaintext that does not parse
   survive byte for byte. Two rows are rewritten instead:
   - the project payload, which gets `rotatedFrom` (below) and is padded again;
   - in a removal, the removed participant's row, which gets `"removed": true` and is padded again
     (`reseal_removed`), every other field kept.

   A row whose AEAD tag fails under K1 is junk written by an id holder (5.5) and opens under no key
   a member holds. It is not re-encrypted. A participant, expense, payment, recurring or history row
   is listed as set aside (`quarantine`) and stays as it is, unreadable under K2 as it was under K1;
   the server keeps the list 30 days **[Not independently verified]**. The admin's own claim label
   or payment-method copy is left out and the commit clears it. There is no threshold: a cap would let
   the person being removed block the rotation with a few rows of random bytes.
3. **Commit**, one transaction **[Not independently verified]**. The staged and set-aside ids must
   be exactly the live ids, set by set (for claim labels and copies, the admin's own staged one must
   still exist). Then the ciphertexts are swapped; the memberships listed in `remove` are deleted, here
   and not earlier, since a member removed before the switch could rejoin with K1's still-valid
   token; the old verifier joins the previous verifiers, and the new one,
   `SHA-256(claim_token(K2))`, and `key_epoch + 1` are set; the admin's escrow of K2 and own
   directory entry (8.6) are stored, and every other member's escrow row and directory entry,
   both K1 ciphertext, cleared; pending invitations, which box K1, and older rotation boxes are
   deleted; the new boxes are stored for accounts still members; the history entry, under K2 with
   its actor inside the payload, is written. The members who stay get a push of a new kind, "a
   project's key changed". On iOS the push kind reaches Apple in clear.

From then on, a request with K1's token gets 403 `PROJECT_KEY_ROTATED` (8.1).

**`rotatedFrom`.** The new project payload carries one hash per earlier key, newest first, each
in standard base64:

```
rotatedFrom = [ base64(SHA-256("counted-rotated-from-v1" || K_n)), ..., base64(SHA-256("counted-rotated-from-v1" || K_1)) ]
```

Hashes, not keys: a member who joins later gets nothing that opens an earlier epoch's rows in a
backup. Not the claim token either, which the server sees.

**Which key a device switches to** (`may_switch`). A device holding K1 takes a rotation's K2 only if
K2 differs from K1, K2 opens the project row the server serves, that row's `rotatedFrom`
contains the hash of K1, and that chain is longer than any the device has opened for the project
(`chain_seen`, kept in its local store from every project row its key opens and reset with the
key). The chain has one hash per rotation and sits inside the ciphertext, so its length is the
key epoch as the row itself states it, which the clear `key_epoch` column is not: a box or escrow
row kept from an epoch the device has moved past does not roll it back. That holds only while
every key change writes `rotatedFrom`: a forward switch (15.10) writes none, and a staged rewrite
after one adds no hash (15.10.6), so from a project's first forward switch the chain no longer
counts the epochs, and the device's pin comes only from sealed epochs (15.10.3): a keyring's
`epoch`, a box's `key_epoch`, the epoch an escrow wrap binds and the `kep` of a project payload,
never the chain's length. The candidates are the account's own escrow row for the project (typed
wraps only), the rotation boxes addressed to the account (8.6), and a new share link or invitation
(section 6). **A box never fills an empty slot**: a device that holds no key for the project takes
nothing from one, since otherwise a hostile server could box any account a key for any project. A
fresh device of the account fills its empty slot from escrow, as in 7.2. A device that switches
moves K1 to a list of previous keys with its epoch, drops its cached rows, re-seals its queued
writes under K2 (`rekey_value`: every `{ct, iv}` pair in a queued op that opens under K1), and, if
the key came from a box, escrows K2 and deletes the box. The client does not follow 15.9.5 rule
Q2 yet: it writes back the copy of the queue it holds in memory, which can put K1 pairs back on
disk, so the replay checks each queued op again immediately before its request, with the
current key's token: a pair under a previous key is re-sealed, and an op with a pair that opens
under no key the device holds, or for a project it holds no key for, is not sent.

A hostile server alone cannot build a row that passes this rule: it needs the hash of K1, which
only holders of K1 or of a later key can compute or read. A former member alone cannot get one
served by an honest server, which holds K2's verifier. **Together they can**: a K1 holder and a
hostile server can serve a row under a key of their choosing that names H(K1), with a box or a
link, to a device that has not switched yet. Devices already on K2 are safe. The same holds for a
fresh device served an escrow row, or a box, from before an earlier rotation, which a server can
keep, and for a device that was offline across two rotations and is served the first one's row and
box: `chain_seen` protects only a device that has opened the later epoch (the first-sight rollback
of 15.7). A K1-only former member cannot roll a device on K2 back, since H(K2) is inside K3's
ciphertext.

**From floor F2a** a project's key can also move forward (15.10). A removal keeps this rewrite, with
the changes of 15.10.6: `kep` written as the new epoch in every JSON-object payload, the epoch
stored on each v1 row the commit swaps, the keyring head of the new epoch written with `live` at
that epoch in a project that has one, before the F2b floor the directory entries of the members it
boxes to resealed under the new key rather than cleared and their versions compared (from it, one
box per registered box key, 15.10.4), and the switch rule of 15.10.4 in place of the one above for a
project with a keyring. From the same floor a device that switches writes `kep` as the new epoch in
every queued pair it reseals (15.10.4).

**Devices the new key does not reach** (no box, no escrow, or none that passes the rule) keep K1, so
that a new link's row can name it, delete their cached rows of the project, and show only that its
key changed. The projects list keeps such a project as a row with no name.

**What a rotation does not do.** A former member keeps everything they read or cached: deleting
the cached rows on their device is the app's courtesy, not a guarantee. Anonymous members, and
account members whose directory entry does not check, get K2 only through the new link, which the
admin sends them outside the app.

### 8.6 Rotation boxes and the member-key directory

**The directory.** Each account member's client writes, on its own membership row and once per key
epoch and per keypair, an entry under the project key (`member_key_entry` in
[`rotation.rs`](packages/ui/src/rotation.rs), from a project open):

```
member_key = encrypt_json(K, {"use":"member-key","account":"<account uuid>","x25519":"<base64>","kem":"<base64>"})
```

The two public keys in the entry are **derived from the private halves the device holds** (the
X25519 private key and the ML-KEM seed the account key opens, `own_keys` in
[`friends_service.rs`](packages/ui/src/friends/friends_service.rs)), never copied from the
`Account` the server serves, and the entry is written only while each served half equals the
derived one. A device served substituted public halves writes no entry, vouches for nothing and
shows a warning; it opens no box with the served keys either (the same check gates `open_box`).
Without this a server could have a member's own device vouch, under K1, for keys the server
holds, and get the next key boxed to itself with no former member's help.

At a rotation the admin's device fetches the account members with their account ids, the public
keys the server serves for them and their entries; the server serves this list to admins only
**[Not independently verified]**. The device boxes K2 to a member only if the entry opens under K1,
says `member-key`, names that member's account, and both keys are byte-equal to the `public_key`
and `kem_public_key` served (`recipient_keys`). A server that substitutes a member's keys must
therefore forge an entry under K1, which it cannot do alone; a K1 holder colluding with it can, and
then reads K2 (8.5). Every member whose entry checks gets a box: the client offers no list to leave
one out, and does not prefer a pinned friend key.

Each box names the `box_key_hash` of 15.10.4 over the two keys it is sealed to. The commit refuses
with 409 `BOX_KEY_UNKNOWN` a box whose hash is not that of its recipient's served keys at the commit,
holding back a key replacement until the commit ends **[Not independently verified]**: a member who
replaced their keys after the list was fetched would never open it. The device fetches the list
again and boxes anew. The same answer meets a member who joined between the commit's lock on the
members' accounts and its lock on the project, who would otherwise get no box. Builds before this
one name no hash and are not checked.

**The box** ([`hybrid.rs`](packages/ui/src/hybrid.rs)), sealed to the recipient's X25519 key `pk_x`
and ML-KEM-768 encapsulation key `ek`:

```
e         = 32 random bytes;  E = X25519(e, 9)
ss_x      = X25519(e, pk_x)                                   // RFC 7748; refused if pk_x has small order
(c, ss_k) = ML-KEM-768.Encaps(ek, m)                          // m: 32 random bytes
k         = HKDF-SHA256(salt = none, ikm = ss_k || ss_x,
                        info = "counted-hybrid-v1" || E || pk_x || SHA-256(c) || SHA-256(ek) || context)   // 32 bytes
ct        = XChaCha20-Poly1305-Encrypt(k, nonce, plaintext, aad = context)                                // nonce: 24 random bytes
box       = { ephemeral: E, kemCt: c, nonce, ct }
```

`E`, `pk_x` and the two digests are 32 bytes each and the context comes last, so the info string is
unambiguous. The key depends on both shared secrets, both ciphertexts and both recipient keys: a box
sealed to a substituted half, or with either ciphertext altered, does not open, and the box stays
secret as long as either X25519 or ML-KEM-768 holds. Opening also refuses an ephemeral key of small
order. **The sender is not authenticated**: the box binds no sender key and anyone can seal to a
recipient. What makes a box acceptable is its content and the switch rule of 8.5.

This is the shape of X-Wing and of the TLS 1.3 hybrid key schedule (both secrets into one KDF)
rather than X-Wing itself, for three reasons: the two public keys are separate account fields (the
X25519 key predates the ML-KEM key and is also the invitation and fingerprint key of section 9),
so there is no single X-Wing public key to encapsulate to; the client already depends on SHA-256
and HKDF and on nothing from the SHA-3 family; and the KDF here binds the ML-KEM ciphertext and
both recipient keys explicitly instead of relying on ML-KEM's own ciphertext binding. A reviewer
who sees a reason to prefer X-Wing's combiner is asked to say so (section 18).

For a rotation, `context = "counted-rotate-v1"` and the plaintext is the JSON

```
{"use":"rotate","project":"<uuid>","to":"<account uuid>","key_epoch":<n>,"key":"<base64 of K2>"}
```

The recipient opens it only if every field matches: `use`, the project, its own account, and the
`project_id` and `key_epoch` the server serves with the box (`open_box`). The key still has to pass
the switch rule. The recipient uses its ML-KEM seed only if the encapsulation key it expands to is
the one the server serves for the account, and its X25519 private key only if it matches the
served public key (as in 9.1).

From floor F2a a forward switch adds to this section (15.10.4): before the F2b floor, the switching
device reseals under the new key the directory entry of every member it boxes to, and every key
change compares the directory versions of the entries it reseals or clears; from the F2b floor no
key change reads the directory, every member is boxed to the box key of its signed box-key record,
and a box can go to a link-only member's device, with `to` naming the device instead of an account
and the box served only against the device's fetch secret.

## 9. Friends and boxed invitations

### 9.1 The box

An account holder can send a project key to a friend's account, in one of two boxes. Which one is
the floor's choice (`HYBRID_INVITATIONS_FROM` in [`packages/shared/src/lib.rs`](packages/shared/src/lib.rs)):
a 3.2.9 reader required the classical `key`, so the server accepted only the classical box until
`MIN_APP_VERSION` reached 3.2.10, and only the hybrid one from then on. From 3.3.0 the server takes
the hybrid box only, whatever `MIN_APP_VERSION` says, refuses to start below 3.2.10 and always
reports `Account.hybrid_invitations` (`hybrid_only`; the table's CHECK holds exactly one
well-formed form per row), and a client, web included, writes and opens the hybrid box only,
whatever the server reports, so a server cannot turn it back. A 3.2.10 install pins the floor once
it sees `Account.hybrid_invitations`, sends a hybrid box or opens one, and before that writes and
opens classical boxes on the server's word (14.3).
A friend whose account has no ML-KEM key yet gets no invitation, and the sender is told that
friend has to open Counted once; never a classical box in its place.

**Hybrid box** (from 3.2.10; `seal_auth`/`open_auth` in [`hybrid.rs`](packages/ui/src/hybrid.rs)).
Sender static `sk_s`/`pk_s`; recipient `pk_r` and `ek_r`, both the keys this device pinned (9.2):

```
e random;  E = X25519(e, 9)
ss_e      = X25519(e, pk_r)
ss_s      = X25519(sk_s, pk_r)                         // what authenticates the sender
(c, ss_k) = ML-KEM-768.Encaps(ek_r)
k         = HKDF-SHA256(salt = none, ikm = ss_k || ss_e || ss_s,
                        info = "counted-hybrid-auth-v1" || E || pk_s || pk_r || SHA-256(c) || SHA-256(ek_r) || context)
ct        = XChaCha20-Poly1305(k, nonce, plaintext, aad = context)        // context = "counted-invite-v1"
plaintext = {"use":"invite","project":"<uuid>","from":"<sender account>","to":"<recipient account>","key":"<base64url>"}
```

It is HPKE Auth mode's shape. The recipient matches the served `from_public_key` against its
friends as for the classical box, opens with its own X25519 key and ML-KEM seed (both checked
against the halves the server serves), and accepts only if `from` is that friend's account id, `to`
its own and `project` the invitation's (`open_invitation`). Every X25519 input goes through the
small-order check, `pk_s` at open included. Properties:

- **Confidentiality** holds if either X25519 or ML-KEM-768 does: a quantum adversary with the
  database also needs the recipient's ML-KEM seed.
- **Sender authentication** stays classical: a server without `sk_s` or `sk_r` cannot make a box
  that opens under `pk_s`, but a quantum adversary recovering both static X25519 keys could.
  Key-compromise impersonation remains (`sk_r` alone forges a box to its holder).
- **Reflection** fails before any field is read: a sender reopening its own box computes
  `X25519(sk_s, E)` and holds no seed for `ek_r`. `from`/`to`/`project` close re-serving to another
  recipient or under another project.
- The plaintext has fixed-length fields, so it is not padded. The server checks the box's lengths
  (32, 1088, 24, a ciphertext of 16 to 512 bytes), and the same check now covers rotation boxes.

**Classical box** (until 3.2.10):

```
shared   = u([clamp(sender_private) mod l] * recipient_public)     // l: order of the prime subgroup
k        = HChaCha20(shared, 0^16)
box      = crypto_secretbox_XChaCha20Poly1305(k, nonce, base64url(project_key))
```

`shared` is the Montgomery ladder of `crypto_box` 0.9.1, which reduces the clamped scalar mod l
(`SecretKey::from_bytes`). On public keys in the prime-order subgroup, which every key the app
generates is, this equals RFC 7748 X25519. On low-order, mixed-order or twist points it differs.

`crypto_secretbox` derives a subkey with HChaCha20 from the first 16 nonce bytes and runs ChaCha20
(the original 64-bit-nonce variant) with the last 8. It takes the Poly1305 key from keystream bytes
0-31, encrypts the plaintext with the keystream from byte 32 on, and outputs `tag || ciphertext`.
The Poly1305 tag covers the ciphertext only. **This is not the IETF
XChaCha20-Poly1305 AEAD of section 5**, and `crypto_box` 0.9 refuses associated data. The box goes
on the wire as an `EncryptedPair` with a 24-byte random nonce.

Properties of the classical box, and of both where they say so:

- **Authenticated, not sealed** (both boxes): the invitation comes with a sender public key
  (`ProjectInvitation.from_public_key`) and a `from_email`, both served by the server. The recipient
  opens the box only if that key is byte-equal to the public key of one of its friends, as its
  friends list serves it: the key whose code it can compare (9.2). It then shows that friend's email,
  not the served one (`open_invitation`, `load_invitations` in
  [`friends_service.rs`](packages/ui/src/friends/friends_service.rs)). An invitation from any other
  key can only be declined. The invitation names no sender account, so the key is matched against
  every friend, and the sender shown is the friend whose key it is. When two accounts stop being friends,
  the server deletes the pending invitations between them **[Not independently verified]**.
- **Reflection**: the static-static key is symmetric (the box key of A to B equals that of B to A),
  so a box A sent to B can be served back to A as a box from B, and under any project id, since
  the box binds neither direction nor project. A then recovers a key it sent itself.
- **Static-static Diffie-Hellman**: no forward secrecy, and key-compromise impersonation (anyone
  holding the recipient's private key can forge a box from any sender to that recipient).
- **Small-order public keys are refused** before boxing or opening (`has_small_order` in
  [`crypto.rs`](packages/ui/src/crypto.rs)): a key P for which [8]P is the identity, which the
  Montgomery ladder of `curve25519-dalek` returns as u = 0. This covers every encoding on
  libsodium's list, including those with the ignored top bit set, which a test checks. Such a key
  would yield one of at most 8 shared secrets and leak the sender's reduced private scalar mod 8.
  Other points on the twist are not refused: X25519 maps them to a shared secret on the twist, which `crypto_box`
  uses as is. Serving one is a form of the key substitution of 9.2, and fingerprints catch it the
  same way. Installs older than 3.2.8 check only the length.
- Before showing Accept, the client checks that the unboxed key decrypts the project row, when the
  server returns one (`opened_invitation` in [`friends_service.rs`](packages/ui/src/friends/friends_service.rs)).
  Accepting stores the key through `adopt_project_key` (section 6). The project row is served by
  the server, so this check catches a sender's mistake, not a hostile server.
- **Key replacement through a forged invitation.** To make a device use a key K' of its choosing
  for a project P, an active server must box K' under a key whose private half it holds, and serve a
  project row of P encrypted under K'. If the user taps Accept, the device stores K' as P's key. From
  then on it shows the server's version of P and encrypts its new rows of P under K', which the
  server reads and the other members drop as unreadable. Rows written under the genuine key stay
  unreadable to the server. On current clients this needs both of:
  - a friend's public key replaced by the server's in the recipient's friends list, which a comparison
    of codes (9.2) detects, since a box opens only with a friend's key; and
  - a project the device holds no key for, or holds a key it has never seen open (section 6), and
    in that second case a separate yes after Accept: the device asks whether to replace the key it
    holds, naming the project, and Cancel keeps it. A held key that has opened P is replaced only
    by a key whose served row names it in `rotatedFrom` (8.5), which the server cannot build
    without a holder of that key.

  Installs older than 3.2.8 open a box with whatever sender key the server serves
  and check a candidate against the served row only, so on them a server can replace a held,
  genuine key with no substitution that codes would show. Clients built before 2026-11-06 replaced
  a held key that had never opened P without asking. Accepting an invitation for a project whose
  held key is kept, by the rule or by Cancel, leaves that key in place; the invitation is deleted
  all the same.
- The client uses its own private key only if the server's copy of its public key matches it
  (`my_private_key`). This stops a server from giving two accounts each other's keys so that their
  codes match.

### 9.2 Fingerprints

An active server can serve a public key it controls in place of a friend's and read the box. To
detect this, each friend's code is shown next to them and the account's own code at the top. Two
people compare them out of band (`key_fingerprint`).

**Until the F2a build**, and for a friend whose identity key no device of this account has pinned,
the code covers the X25519 key alone:

```
code = base32(SHA-256(public_key)[0..10])     // 80 bits, RFC 4648 alphabet A-Z 2-7, most significant bit first,
                                              // 16 characters in four groups of four
```

Faking that code means finding an X25519 key whose code matches a given one: a preimage search on an
80-bit truncation of SHA-256, about 2^80 work against one target, about 2^80 / N against any one
of N targets. A code over both encryption keys was rejected, because the server picks both
substitutes, which turns forging into a birthday search at half the bits.

**From the F2a build** (decided by the owner on 2026-12-09, backlog 0.31), the code is a hash of the
account identity key (15.8.1) alone, and that key signs the account's X25519 key and ML-KEM-768 key,
so one code covers all three:

```
keys_stmt = field("counted/v2/account-keys") || field(account id) || field(X25519 public key)
            || field(ML-KEM-768 encapsulation key) || field(ext)
keys_sig  = the composite signature over keys_stmt by the account identity key, context account-keys
code      = base32(SHA-256(field("counted/v2/friend-code") || field(identity public key))[0..16])
```

The code is 128 bits, 26 base32 characters (decided by the owner on 2026-12-09, backlog 0.38). It is
compared mainly by scanning its QR form, reading it aloud being the fallback. Its shape and its QR
were decided by the owner on 2026-12-13 (backlog 37.49 (b)), pinned in 16 ("Identity key"):

```
digest(key) = SHA-256(field("counted/v2/friend-code") || field(identity public key))
text        = the 26 characters in groups of 5, 5, 5, 5 and 6, joined by "-"   // XXXXX-XXXXX-XXXXX-XXXXX-XXXXXX
qr          = "counted-fc1:" || b64url(min(d_own, d_friend) || max(d_own, d_friend))
              // d_own, d_friend: the full 32-byte digests of the two identity keys, ordered by their bytes
```

The text, in groups of five as Signal and WhatsApp group their digits, joined by hyphens, differs
visibly from the 16-character code in four groups of four with spaces, so that a user who compares
can tell the new form from a changed key. The QR carries both parties' full digests, as the QR
codes of Signal's safety number, WhatsApp and Matrix carry both parties' keys or fingerprints: one
scan compares 256 bits of each and both pins at once, the scanning device checking that it holds
the friend's identity key and that the friend holds its own.
The QR is the same seen from either side, so it is shown only on the friend's row, never with the
account's own code, and the app never offers it for sharing: a screenshot of it links two friends,
which is why Signal took identifiers out of its QR in 2016. The friends list serves,
for each friend, the identity public key, both encryption keys and `keys_sig`; a device takes the
encryption keys only if `keys_sig` verifies under the friend's pinned identity key. One key behind
the code answers the birthday argument above: the server picks a single substitute, and forging
needs a second preimage of a given key's code, about 2^128 work. A device shows the new shape for a
friend once it has pinned that friend's identity key, so F2a and F2b builds show the same code for
the same friend.

**A formula change is not a key change.** Moving from the old code to the new one flags no friend,
counts nothing, moves no pin and takes no key off: the keys pinned before stay pinned, and the
identity key is pinned on first sight as below. A real change is told by key:

- a new identity key, which only a compromise rotation or a reset makes (7.5), changes the code: it
  is taken off that friend on this device as below, until "The code matches";
- new encryption keys under the same pinned identity key, their `keys_sig` verifying, are taken
  with no prompt, but for a friend marked "Verified" (below).

Each device pins a friend's keys the first time the friends list serves them
(`LocalStorageState.friend_keys`, `pin_keys` in
[`friends_service.rs`](packages/ui/src/friends/friends_service.rs); `friend_kem_keys` for the ML-KEM
key; the identity key from the F2a build). A keypair changes only through a compromise rotation
(7.5), and only a verified account can log in to become a friend **[Not independently verified]**,
so a changed key is either that or a substitution. A key that differs from the pin, under the rule
above, is taken off that friend on this device: nothing is boxed to it, no box opens with it, and
the row says the code changed and shows the new one. Once the two people have compared it out of
band, "The code matches" pins the new key (`trust_key`); removing the friend and adding them again
does the same.

**Synced pins** (decided by the owner on 2026-12-09, backlog 37.32). The pins are also one record of
the account, so that a code compared on one device protects every other one, and a new device takes
a friend's keys on the word of the account's other devices rather than the server's
([`friend_pins.rs`](packages/ui/src/friends/friend_pins.rs)):

```
pins_key = HKDF-SHA256(salt = account id (16 bytes), ikm = account master key, info = "counted-friend-pins-v1")
record   = XChaCha20-Poly1305(pins_key, JSON {"friends": {<friend account id>: {"gen", "x25519", "kem", "verified"}}})
```

`x25519` and `kem` are the base64url SHA-256 of the pinned keys; an entry with no `x25519` is a
friend removed. The JSON is padded as in 5.3, but to at least 320 bytes per entry, so its length
follows how many friends the record holds and never what their entries say; fields a build does not know are written back
untouched, so the identity key of the F2a build joins the entry without a new record. The record
is its own blob, apart from the preferences, under its own HKDF label, so the server cannot file
another account blob in its slot. The server stores it in `accounts.friend_pins_ct`/`_iv`, serves
it with the friends list and replaces it only over the nonce the writer read (`PUT
/friends/pins`, `expected_iv`); a master-key rotation reseals it and a reset clears it with the
other account blobs (7.5). Every device that holds the master key applies these rules each time
the friends list is served, in this order:

1. **Adopt first.** An entry with a higher `gen` than the device last merged is taken in before
   any served key is checked: a pin becomes the friend's synced pin, a removal leaves the friend
   without one. A removal never takes off a key the device pinned, since the server could replay
   an older record that holds one: the device keeps its pin, the friend shows as changed on that
   friends list, and rule 3 writes the pin back. A friend with no pin on this device takes a served
   key only if its hash is the synced one; any other key is taken off the friend as a changed key.
2. **The device's own pin wins.** A synced pin that differs from it is never adopted over it, and
   it is never written over the synced one either: the friend shows as changed, with nothing boxed
   to it and no box opened from it, until "The code matches" on that device, which makes that
   device's pin the record's.
3. **Union.** A friend pinned on the device that the record lacks, or holds as removed from before
   the friendship was made again, is added, and so is an ML-KEM pin the entry lacks under the same
   X25519 pin. Such a first-sight pin yields to an entry another device wrote first.
4. **Deliberate changes win.** "The code matches", a removal and the Verified mark are written at
   the next `gen` over whatever the record holds by then.
5. **Concurrent writes.** A write refused because the stored nonce moved is merged with what landed
   and sent again, for as long as the stored record keeps changing; refused over the same record,
   the device waits for the next friends list. An entry the device saw that the record has lost or
   holds at a lower `gen` is written back.
6. **Every friends list writes** (decided by the owner on 2026-12-09, backlog 37.36). The device
   writes the record each time the friends list is served, resealed under a fresh nonce whether or
   not rules 1 to 5 changed anything, so a write does not tell the server that a code was compared
   or a Verified mark switched. A write that fails is not retried before the next friends list.
7. A record that does not open under the device's key is neither trusted nor written over.

**Verified**, the strong path, opt-in. After comparing a code out of band, a user can mark the
friend "Verified" on this device. A real key change of a Verified friend, identity or encryption
key, shows "compare again" and boxes nothing to the new key until the code matches; for any other
friend only an identity-key change does. The mark is carried in the synced pins (`verified`), so it
holds on every device of the account; the server sees only that the record was written, as it is
   at every friends list (rule 6).

Limits: a key substituted before any device of the account first sees the friend is pinned as is,
on every device, which only a code comparison catches. The server can withhold the synced record or
serve an older one: a new device then pins on first sight as before, and a device that saw a later
entry writes it back. Until format v2 the record binds no associated data (14.2). A device that
holds no master key keeps its own pins only. Until a
friend's identity key is pinned, the code does not cover the ML-KEM key: one substituted before
first sight, or pinned through "The code matches" after a change, leaves that friend's invitations
at X25519 strength, never below the classical box.

### 9.3 Friend-request labels

When sending a friend request, the client stores a label (the address typed, or the participant's
name) under the account key, as a JSON string padded within the cap (5.3), so it can never open as
a bare key fragment (section 7.3). Labels written by clients before 3.2.6, and by later clients up
to mobile 3.2.7 and web v1.24.3 while the server reported `typed_wraps` false, are bare text,
unpadded.

## 10. Recurring rules

A rule's payload holds a random `seed` (UUID v4). Each occurrence it materialises is an expense
whose `client_op_id` is

```
id = SHA-256(seed_bytes || "YYYY-MM-DD")[0..16], with the UUID version nibble set to 8 and the variant bits to 10
```

([`recurring/schedule.rs`](packages/ui/src/recurring/schedule.rs) `occurrence_id`). The id is
deterministic, so that a unique index refuses a second write of the same occurrence from two
devices. Without the seed, the server cannot test candidate dates against stored ids.

A materialisation request (`MaterializeRecurringRequest`) names the rule and carries its new
occurrences and `due_through`, the date up to which they are written, in clear. The server therefore
links each occurrence expense to its rule, which the `recurring_id` inside the expense ciphertext
does not hide, and the number of occurrences written per call over time reveals the rule's cadence.

## 11. On the device

- **Keys at rest are not encrypted on the web.** Project keys and the account key sit in the local
  store as base64url, next to the cache of encrypted rows, in `localStorage`
  ([`local_storage.rs`](packages/ui/src/common/local_storage.rs)). Anyone who can copy that storage
  can read every project the browser holds, and so can a browser extension with access to
  counted.fr. The creator secrets (8.4) and, after a rotation, each project's previous keys (8.5)
  sit there in clear too. So did the mobile store until 3.3.1.
- **On mobile from 3.3.1, every store file is sealed** ([`store_seal.rs`](packages/ui/src/common/store_seal.rs)):
  the local store, the offline queue, the theme, the exchange-rate cache and the session cookie jar
  are `CNTS` + version + a 24-byte nonce + XChaCha20-Poly1305, associated data
  `counted/store/v1/<store>`, under a 32-byte store key per install. Android keeps that key wrapped
  by an AES-256-GCM key that never leaves the Keystore (StrongBox when present), associated data
  `counted/store-key/v1`; iOS keeps it as a Keychain item, `AfterFirstUnlockThisDeviceOnly`, never
  synchronised. A plain store is adopted only on the launch that makes the key, a sealed file on
  disk forbids making one, and a key that cannot be used blocks the app on a screen that offers to
  try again or to reset, never an empty session that would write over the store. This makes a copy
  of the files alone unreadable. It does not stop code running as the app (root can use the
  Keystore as the app's user), someone holding the unlocked phone, or rolling one store back to an
  older sealed copy of itself. The push token files stay plain: the push service reads them where
  Rust may not run.
- The mobile store is excluded from backups: on Android from cloud backup and device-to-device
  transfer, through `allowBackup="false"` and [`data_extraction_rules.xml`](packages/mobile/android-res/xml/data_extraction_rules.xml)
  (patched into the manifest by [`android.mk`](packages/mobile/android.mk)); on iOS from iCloud and
  computer backups, with `NSURLIsExcludedFromBackupKey` on the data directory
  ([`main.rs`](packages/mobile/src/main.rs)).
- Signing out removes the account key. Project keys and caches stay, unless the user chooses
  "Sign out and erase this device".
- **Decryption cache.** `decrypt` keeps the plaintexts it has opened in memory, keyed by
  `SHA-256(key || iv || ":" || ct)`, where `iv` and `ct` are the base64 strings. Only plaintext that
  passed the AEAD check is stored. The cache is emptied at logout (`forget_decrypted`) and when it
  reaches 30,000 entries. `encrypt` never fills it.
- **No zeroisation.** The app's keys are plain `[u8; 32]` values and are never wiped. The
  dependencies wipe their own internal copies on drop: the `chacha20poly1305` cipher's key,
  `crypto_box`'s reduced scalar, shared secret and box key, `crypto_secretbox`'s key. `argon2` is
  built without its `zeroize` feature, so its 64 MiB working memory is not wiped. They are persisted as
  strings and, on the web, pass through the JavaScript heap, so wiping the wasm copy would not
  remove them. On the web, the Content Security Policy is the control between an injected script
  and the keys.

## 12. What the server learns

### 12.1 From the ciphertext

XChaCha20 is a stream cipher, so `len(ciphertext) = len(plaintext) + 16`, exactly.

- **Padded blobs** reveal their bucket: 256, 512, 1024... bytes of JSON. A project with many budgets
  can land a bucket above an ordinary group's.
- **Blobs padded within a cap** reveal their bucket, except that the top bucket runs up to the cap
  (5.3): preferences (which grow with the groups counted in personal tracking), payment methods,
  typed friend labels and the synced friend pins (9.2), whose bucket grows with the friends the
  account has pinned or removed. Written by clients up to mobile 3.2.7 and web v1.24.3, and not saved since,
  they reveal their exact length: for payment methods, an IBAN's length is fixed per country, so one
  shared IBAN hints at the country of the bank account. Bare-text friend labels from older clients are not
  padded: they give the exact length of an address or name.
- Inside a bucket, optional fields still shift the total, which can move a payload to the next
  bucket: an expense with a description or category, or one entered in a foreign currency (three
  extra keys).
- An expense payload names each payer and debtor as a share of about 40 bytes of JSON, so its bucket
  bounds how many people take part in it.
- Rows written before padding was introduced, and not saved since, keep their exact length.

A length gives no amount, name or currency directly. It narrows them: name and label lengths, share
counts, the presence of optional fields, the exact length of legacy unpadded rows.

### 12.2 In clear

Ids, timestamps, memberships, account emails, the friend graph, invitations, push tokens, the
size and timing of every write, the operation each request performs (its route: create, edit or
delete, and of what), which projects one device syncs together, and, through
`EditableProject.notify_closed`, that an edit closed a project. The labelled list is
[SECURITY.md](SECURITY.md) section 5.1. The request types in
[`shared/src/lib.rs`](packages/shared/src/lib.rs) show every field a client sends: whatever is not an
`EncryptedPair` reaches the server in clear. The public route list is in the `*_controller.rs` files
of [`packages/api/src`](packages/api/src).

The key lifecycle adds, in clear: each account's master-key epoch, whether it has a recovery key
and when it was set or is being replaced, when its password last changed, and that and when it was
reset or rotated its keys after a compromise; its ML-KEM public key; each project's key epoch and
earlier verifiers, which tell a request with an older key from one with none (8.1); which accounts
administer each project, in which order accounts joined it (no time; joins stored before the join
sequence keep theirs until those times are dropped), and each promotion and succession; for each
rotation, which account rotated, which memberships it removed and which accounts got a box, so who
stays and who was removed; which members wrote a directory entry, and so roughly which client they
run; co-members' account ids and public keys, served to admins; the ids of rows set aside at a
rotation, for 30 days; which projects were created without an account by a key-lifecycle client
(their creator verifier), and which account claims the role with it; and, through Apple's push
service, that one of an account's projects changed its key.

A Tricount import from the web is fetched by the server on the browser's behalf and passes through
it **in clear**, before the browser encrypts it. The Android and iOS apps from 3.6.0 fetch it
themselves and send the server nothing of it; bunq then sees the phone's IP address.

## 13. Server-side cryptography

**[Not independently verified]**. This explains the dependencies a reviewer will find in
[`packages/api/Cargo.toml`](packages/api/Cargo.toml) under the `server` feature.

- Login: `SHA-256(proof)` compared in constant time (`subtle`). For an address with no verified account,
  `login-salt` answers `HMAC-SHA256(pepper, email)` truncated to 16 bytes, so that the answer does
  not reveal whether the account exists (`hmac`).
- Friend requests by email store `HMAC-SHA256(pepper, "friend-email\0" || origin || "\0" || email)`
  of the lowercased address, not the address. Requests written before this keyed hash existed hold
  an unkeyed SHA-256 of the address until that address next logs in or verifies, when they are
  rehashed (unless the requester already holds a keyed request to that address), or until a daily
  job deletes every request not accepted within 30 days.
- Sessions: the server stores the first 16 bytes of SHA-256 of the cookie; verification tokens and
  password-reset links are stored as SHA-256.
- Key lifecycle: a presented project token is hashed with SHA-256 and compared with the project's
  verifier and its previous verifiers (8.1), the recovery `auth` with `recovery_verifier` (7.5), and
  the creator secret with `creator_verifier` (8.4).
- Push: Web Push payload encryption (RFC 8291: ECDH P-256, HKDF, AES-128-GCM; `hkdf`, `aes-gcm`,
  `ring`) and ES256 JWTs for APNs and VAPID (`ring`). A push carries only which kind of event
  happened.
- Tricount import from the web: an RSA key pair that the Tricount API requires to register a
  client (`rsa`, minted per import, never used to decrypt). The apps from 3.6.0 mint the same key
  on the phone for their own fetch.

## 14. Known limitations

Each entry is short; the detail is in the section it cites. They are grouped by what would change
them.

### 14.1 Accepted by design

- **Members are not authenticated** (section 2). Any key holder, signed in or not, can write or edit
  any row under any participant's name: the routes take no session (the `*_controller.rs` files),
  and the author, payers and actor are unsigned payload fields. Claiming a participant does not bind
  rows to the claimant.
- **The project id is a capability** (section 2) on a project without a verifier, and on every
  project until the server enforces project tokens (8.1): a UUID holder can read the ciphertext and
  delete the rows.
- **No forward secrecy**: a project key changes only at a rotation and the master key only at a
  compromise rotation; classical invitation boxes are static-static, and hybrid invitation and
  rotation boxes use an ephemeral sender share but the recipient's static keys. Ephemeral
  recipient keys would add little while escrow is mandatory: the account key that opens the
  recipient's private halves (7.1) also opens every project key escrowed under it (7.2), so
  whoever learns one learns the other (an argument, not an analysis).
- **Roles are in clear and enforced by the server only** (8.4).
- **A rotation does not take back what a former member read or saved** (8.5).
- **Escrow is mandatory** for account holders (7.4): the database and a guessed password reveal
  every project key the account holds.
- **Keys at rest are not encrypted on the web** (section 11), and the account key stays on the
  device for the session. On mobile they are sealed from 3.3.1 against a copy of the files only.
- **Keys in memory are not wiped** (section 11): the app's own copies are plain arrays, and
  Argon2's working memory is not cleared.

### 14.2 Fixed by format v2 (section 15)

- **No associated data** (5.1): rows within a project can be duplicated, swapped or replayed. v2
  binds each ciphertext to its slot, and the mutable ones to a revision (15.4). A device that has
  never seen the newer revision, and a row left out, stay undetected (15.7). From 3.4.0 a row
  moved between the participant, expense, rule and history lists is already refused (15.9.2);
  within one list nothing has changed yet.
- **Account-key blobs are interchangeable** (7.3): untyped wraps, display name, preferences, payment
  methods and friend labels can be served in another's slot. v2 leaves the same first-sight gap as
  typed wraps: a device that has never verified the account's format entry accepts v1 (15.5, 15.7).
- **The AEADs are not key-committing** (5.1), while key adoption, escrow and invitations treat "opens
  under K" as proof of K. Fixed by the key commitment of 15.8, adopted for v2 and not built.

### 14.3 Open

- **Projects without an admin cannot change their key** (8.4): one created without an account
  before the key lifecycle, or left with no key-holding account member, stays exposed to a leaked
  key or a former member for as long as it exists. From the F2b floor any account member may switch
  a project's key forward (15.10.5), which takes every project with an account member out of this
  case; a link-only member may not switch until closed projects (14.6), so a project with no
  account member stays in it.
- **A former member colluding with the server** can get a key of their own adopted by a device that
  has not switched yet, or boxed to through a forged directory entry (8.5, 8.6). Key commitment
  (15.8) would not change this: the forged row really opens under the forged key. It follows from
  members not being authenticated (14.1): any K1 holder can write what an admin writes. Planned to
  close with signed rotations (14.6).
- **Anonymous members have no recovery**: a lost device leaves only the share link, and after a
  rotation only the new link reaches them.
- **A friend key substituted before any device of the account first sees that friend** is pinned
  as is, on every device through the synced pins (9.2); only a code comparison catches it. A server
  that withholds the synced record, or serves one older than a new device's friends, puts that
  device back on first sight. Through such a key a forged invitation can make the device adopt a key
  the server chose for a project it holds no key for, or, if its user confirms the switch, one it holds
  an unproven key for (9.1).
- **Classical invitation boxes fall to a quantum adversary** (3.1), and with them every project key
  sent in one, until that project rotates; they were written until the 3.2.10 floor. Hybrid
  invitation boxes and rotation boxes do not (9.1, 8.6). An accepted invitation leaves no row, so
  no one can tell which projects got one, and such a project stays exposed until an admin changes
  its key.
- **The hybrid floor is the server's word for 3.2.10 installs** (9.1): a server can withhold
  `Account.hybrid_invitations` from a fresh or erased 3.2.10 install, which then writes classical
  boxes the server stores, and other 3.2.10 installs open them. 3.3.0 and the web build that ships
  with it write and open only the hybrid box. counted.fr admits no 3.2.10 install since
  `MIN_APP_VERSION` reached 3.4.0 (2026-12-04); a server that does not apply the floor keeps the
  gap open for an install that never updates (14.4).
  A classical invitation still pending when a recipient updates to 3.3.0 can only be declined.
- **Invitations carry no key epoch** (9.1): a server can serve an old invitation again after the
  project rotated, and a device holding no key for that project adopts the old key, as with a
  classical invitation or an old share link.
- **The gain rule is not yet the same on every device** (15.9.6): until `MIN_APP_VERSION` reaches the
  build that writes `gainsDebitReceiver`, an older build a server admits, a 3.4.1 device that has
  never seen the key, or a member who writes it early can leave two members' devices counting a gain
  with opposite signs, so that one settles the wrong way.
- **A friend's ML-KEM key is not covered by codes** (9.2) until that friend's identity key is
  served and pinned, from the F2a build: one substituted before first sight leaves that friend's
  hybrid invitations at X25519 strength. From then the code covers the identity key, which signs both
  encryption keys; an identity key substituted before any device of the account first sees the
  friend is pinned as is, which only a code comparison catches.
- **Web code delivery** (section 2): a server can serve altered JavaScript to one visitor without
  detection. No shipping browser can refuse code that was not publicly logged; the WAICT drafts
  would let one, and only an opt-in extension does today. What the build does close: the HTML
  document is the one root of trust. Every script carries `integrity` (sha384), the loader fetches
  the wasm with one, and `Integrity-Policy: blocked-destinations=(script)` makes the browser refuse
  any script without integrity metadata, so altered code needs an altered document. The same
  server renders that document per request, so this narrows what a verifier must check; it does
  not stop the server.

### 14.4 Legacy clients and legacy data

- **Mobile installs older than 3.2.8 negotiate X25519 alone over TLS** (3.1): a recorded login can be
  broken later to start the offline password search.
- **Installs older than 3.2.8** open an invitation with any key the server serves,
  check a candidate key against the served row only, and accept small-order public keys (6, 9.1).
  The version floor (3.4.0 since 2026-12-04) refuses them, but the attacker here is the server, which
  need not apply it: an install that never updates stays exposed. On the web a hostile server can
  serve an old build anyway (14.1).
- **Data written by older clients keeps its old form**: participant links in clear until the project
  is reopened (section 2), untyped wraps until re-wrapped (7.3), unpadded account blobs and
  bare-text friend labels until saved again (5.3, 9.3), and passwords of 8 to 11 bytes, or not
  NFC-normalised, until changed (section 4).
- **Clients before the key lifecycle** cannot follow a key rotation, open a master-key wrap or send
  project tokens. The server keeps all of it off until it refuses them (section 1).

### 14.5 Assurance gaps

- **Fuzzing is recent and short**: two hours of one CPU so far (5.5).
- **Constant time is not measured** for the compiled ciphers (section 3).
- **The ML-KEM implementation is unaudited**: `ml-kem` 0.3.4's README says it "has never been
  independently audited". The combiner of 8.6 bounds what a flaw in it alone would cost: the X25519
  half still has to break for a box to open.
- **Server behaviour cannot be checked** from outside (section 1).
- **No independent audit** ([SECURITY.md](SECURITY.md) section 6).

### 14.6 What is planned

Planned, not built. Neither the order nor the content is a promise, and each step gets its own
section here before it ships, with what the server newly learns.

| Step | Closes |
| --- | --- |
| Format v2 (section 15): a first floor that reads it, a second that writes it, then conversion | No associated data, interchangeable account-key blobs, no key commitment (14.2) |
| In the same v2 reader: per-member Ed25519 + ML-DSA-65 composite signatures on every write, an account identity key certifying device keys, and a signed roster of members, roles and rotations, with signed rotation boxes and invitations | Unauthenticated members and roles enforced by the server only (14.1); the former member colluding with the server (14.3), since every key change must then be a signed rotation entry, by a roster member for a switch and by a roster admin for a removal (15.10.4); the admin's rewrite of history at a rotation (section 2) |
| From floor F2a: forward key epochs, a keyring per project, and a compromise rotation committed with every project switch it can make (15.10) | Whoever had a leaked password keeps reading each project until that project's key rotation (7.5) |
| A per-project manifest (15.8), then signed roster heads | Withheld and deleted rows (15.7), for a device that has seen a later state |
| OPAQUE registration (RFC 9807), in its own plan after v2, the master key wrapped under its `export_key`; then passkey-only accounts with a recovery key | Offline password guessing from a database dump alone (section 4), provided the OPRF seed is kept outside the database. Not guessing by a hostile server, which holds that seed |
| Closed projects, and roster head codes to compare (their derivation: backlog 25.15), with a server-signed log head decided with them (owner, 2026-12-09) | A leaked share link; a server showing two devices different rosters; a server that withholds a revocation or rewinds without the devices ahead to see it (15.10.9) |
| Assurance, once v2 and signatures are written: an independent audit, ProVerif and CryptoVerif models of the rotation and invitation flows, longer fuzzing, constant-time measurement | 14.5 |

What stays below the strongest messaging apps even then: no ratchet inside a key epoch, no
deniability for signed rows (a ledger needs attribution more), a web build that cannot refuse code
served to one visitor until browsers can, group membership visible to the server, and trust on
first sight for whoever never compares a code.

## 15. Format v2 (draft, not built)

v2 binds every ciphertext to the slot it belongs to among the blobs under the same key, so that a
moved or swapped blob fails the AEAD check. It makes rows refer to each other by ids the
ciphertext binds, and adds a revision counter the server enforces. The symmetric cipher does not
change.

**Precedence** (review 2026-12-09). 15.9 freezes what 3.4.x already writes: nothing else in this
section changes it, and v2 only adds to it. 15.1 to 15.8, with the notation below, give the bytes of
every v2 structure, those 15.10 uses included. 15.10 gives the rules of key epochs, the keyring, the
boxes and restores, and takes its bytes from 15.1 to 15.8. Where two of them disagree, the earlier in
this order holds, and the disagreement is a defect to correct, not a choice.

**Notation**, for 15.1 to 15.8 and for every structure of 15.10 that cites `field`:

- `||` concatenates bytes. `u8(n)`, `u16_be(n)`, `u32_be(n)` and `u64_be(n)` are unsigned big-endian
  integers of 1, 2, 4 and 8 bytes. A key epoch, `amk_epoch`, a box-key index and a keyring page's a
  and `live` are `u32_be` from 0 to 2^31 - 1, the range of the `i32` the code holds epochs in
  (`key_epoch` in `BoxedKey`, [`rotation.rs`](packages/ui/src/rotation.rs); `epoch` in `KeyWrap`
  and `open_amk`, [`crypto.rs`](packages/ui/src/crypto.rs)). `rev`, a roster sequence and an author sequence are
  `u64_be` up to 2^63 - 1, the range of 15.9.3, and the manifest's `mepoch` a `u64_be` from 1 to
  2^63 - 1 (15.8.2; review 2026-12-09) and its `count` a `u64_be` from 0 to 2^63 - 1. A format number and an extension type are `u16_be`
  from 1 to 65,535. A reader refuses a value outside its range as malformed.
- `field(x) = u32_be(len(x)) || x`, the length in bytes. A signed message or an AAD is a fixed
  sequence of fields, and its first field, the domain label, fixes how many follow and what each
  holds. A reader of a message parses it field by field and refuses it as malformed when a length
  runs past the end, when bytes remain after the last field, when a field the layout gives a fixed
  size has another, or when the label is not the one it expects. A field the layout marks as
  possibly empty is `field("")`, four zero bytes, when it has nothing: no field is ever left out.
  An AAD is never parsed: the reader builds it from what it expects and the AEAD compares.
- A UUID inside a message or an AAD is its 16 bytes in RFC 9562 order. In a JSON plaintext that
  v2 introduces it is the 36-character hyphenated form in lower case, and a reader takes no other
  form (`parse_canonical` in [`entity.rs`](packages/shared/src/entity.rs)); a JSON plaintext built
  before v2 keeps its own readers (15.2, 15.3). No id is ever the nil UUID: a writer never puts it
  where an id goes, and a reader refuses it as malformed (review 2026-12-09).
- A member reference, `member_ref`, is 17 bytes: `u8(1) || account id` for an account member,
  `u8(2) || device id` for a link-only member's device, the id its roster member entry names
  (15.10.4), a UUID v4 the device draws, never nil (review 2026-12-09).
- A list of fixed-size items is their concatenation in strictly ascending byte order of each item's
  key part, no key twice: the whole item for `member_ref`s and 32-byte hashes, the `member_ref` for a
  genesis's 18-byte memberships, the `box_key_hash` for a rotation entry's 64-byte boxes (15.8.3). A
  reader refuses as malformed a list out of order, with a key twice, or whose length is not a
  multiple of the item size (review 2026-12-09).
- Labels are ASCII byte strings with no terminator. Text inside a plaintext is UTF-8 as typed:
  nothing in 15.1 to 15.8 normalises Unicode, and every comparison is byte for byte. Passwords alone
  are NFC-normalised (section 4).
- `b64` is standard base64 with padding (RFC 4648 section 4) and `b64url` base64url without padding
  (section 5), each canonical: the decoder refuses a character outside the alphabet, padding that is
  missing, present in `b64url` or not at the end, and unused bits that are not zero, as the `STANDARD`
  and `URL_SAFE_NO_PAD` engines of `base64` 0.22 do (`open`, `key_from_fragment` in
  [`crypto.rs`](packages/ui/src/crypto.rs)). A key in text is `b64url`, 43 characters (section 4).
  Hex, in section 16 only, is lower case.
- A JSON plaintext that v2 introduces has its keys in the order given, no whitespace, no key named
  twice, integers in plain decimal with no sign, exponent, fraction or leading zero (a money amount
  alone may take a `-`, 15.2.1), and no padding unless said. Every JSON integer lies from
  -(2^53 - 1) to 2^53 - 1, the range of I-JSON (RFC 7493 §2.2), RFC 8785 Appendix B and Matrix
  canonical JSON, exact in a JavaScript number; each key takes its own range inside it (15.2.1), and
  a value the binary form ranges further, as `rev`, is ranged to 2^53 - 1 where a JSON plaintext
  carries it (decided by the owner on 2026-12-11, backlog 0.140 (c)). No JSON number is ever a fraction: a
  money amount is an integer count of hundredths and an exchange rate a decimal string (15.2.1;
  decided by the owner on 2026-12-11, backlog 0.128 (b)), as Matrix canonical JSON permits no float
  and RFC 8785, Appendix D, keeps money out of doubles. A reader refuses a missing key, a key named
  twice, a value of another type, any key the layout does not list but `ext` where the layout allows
  it (15.5.2), and a key a layout marks `?` that is present with `""`, `[]` or `{}` (15.2.1; decided
  by the owner on 2026-12-13, backlog 37.45 (a)). A string is written as
  RFC 8785 §3.2.2.2 and Matrix canonical JSON write it, which is what `serde_json` writes (decided by
  the owner on 2026-12-11, backlog 0.139 (a)): `"` as `\"`, `\` as `\\`, U+0008, U+000C, U+000A,
  U+000D and U+0009 as `\b`, `\f`, `\n`, `\r` and `\t`, every other character from U+0000 to U+001F
  as `\u00` and two lower-case hex digits, and every other character, U+007F, `/`, U+2028 and U+2029
  included, as its raw UTF-8, so a v1 string keeps its bytes at conversion. These are the only
  escapes: a reader refuses `\/`, a `\u` of any other character, upper-case hex and every surrogate
  pair, so a lone surrogate cannot be spelled; nothing normalises Unicode (RFC 8785 §3.1). Its reader
  is strict and byte-canonical (review 2026-12-09): it re-serialises what it parsed in the writer's
  form, the padding apart where the layout pads, whose length it checks as well (15.2.1), and refuses the plaintext unless the bytes are equal, or refuses directly anything off that form (keys
  out of order, whitespace, an escape the writer does not write, `-0`, `1e0`, a fraction). Key names
  are compared after unescaping, so an escaped spelling of a key is that key, named twice if the
  plain one is there too. `null` is a value of another type, never an absent key. This holds for
  every JSON plaintext v2 introduces in 15.1 to 15.10, the identity wrap (15.8.1), the keyring page
  (15.10.2) and the gap fill (15.10.4) included.
- `SHA-256(label || field(..))` puts its label bare in front, as 15.10 does; HMAC-SHA256 is RFC 2104.
  The bare labels form a prefix-free set, no label being a prefix of another, which keeps each hash
  input parseable one way; a label added later goes inside `field()` (review 2026-12-09).
- Every signed message of 15.1 to 15.8 ends with the extension map `field(ext)` of 15.5.2, each
  entry's flags byte 0, 1 (critical) or 2 (must understand to read); the
  cannot-open notice of 15.10.4 keeps the bytes given there, with none. Every composite signature
  is that of 15.11, `ctx = "counted/" || context`, with the context label each structure names.

### 15.1 Marker

```
ct     = "v2:" || b64(body)
iv     = "v2:" || b64(nonce)                                      // nonce: 24 bytes from the CSPRNG of section 3
body   = u32_be(epoch) || commit || c                              // a slot under a project key (15.10.1)
body   = commit || c                                               // a slot under any other key
commit = SHA-256("counted/v2/commit" || K || nonce)                // 32 bytes (15.8)
c      = XChaCha20-Poly1305-Encrypt(K, nonce, plaintext, aad = AAD)   // ciphertext || 16-byte tag; AAD of 15.2
```

The marker is the three ASCII bytes `v2:` (`V2_MARKER` in [`lib.rs`](packages/shared/src/lib.rs)).
`:` is outside both base64 alphabets, so a v2 pair is never read as v1: a v1 reader fails to decode
`ct` first (`open` in [`crypto.rs`](packages/ui/src/crypto.rs)), and a server before F2a answers 400
`INVALID_PAYLOAD` (`decode_pair` in [`utils.rs`](packages/api/src/server/utils.rs)). `epoch` is the
key epoch of 15.10.1 and K the key 15.10.3 picks for it; under any other key K is the slot's key
(15.2). The slot fixes the key, the layout of `body` and the AAD, and the reader knows it from where
the pair is served before it opens anything. K and the nonce enter the commitment bare: both have a
fixed length.

**Writer.** A fresh nonce for every seal, as in v1, and the marker on both halves. The plaintext and
its padding are those of the slot's v1 blob (5.3, 5.4) unless 15.2 says otherwise.

**Reader**, in this order. Each failure makes the pair unreadable (5.5), and nothing after it runs:

1. `ct` and `iv` both begin with the marker: a v2 pair. Neither: a v1 pair, read as 5.1 says, unless
   the slot exists only in v2 (`sig`, `roster-sealed`, `keyring`, `keyring-fill`, `identity-key`,
   `recovery-record`, `device-list`) or the device has
   pinned a format entry at 2 for the project or the account the slot belongs to (15.5), which
   makes it unreadable; `amk-recovery` follows its own slot pin instead (15.2.1, backlog 0.132). The marker on one half only: unreadable. Both, in a slot that is never v2
   (15.2): unreadable (review 2026-12-09).
2. The text after each marker decodes as canonical `b64`.
3. The nonce is 24 bytes.
4. `body` holds at least 52 bytes (4 + 32 + 16) under a project key, 48 (32 + 16) otherwise.
5. Under a project key, the epoch's top bit is 0, and 15.10.3 picks a key for it. An epoch above the
   device's is a key to follow, neither opened nor unreadable (15.10.3).
6. `commit` equals the commitment recomputed under that key and the decoded nonce, compared in
   constant time. Nothing is decrypted otherwise.
7. `c` opens under that key, the nonce and the AAD the reader builds (15.2).
8. The plaintext passes the slot's reader: UTF-8 JSON for most slots, the fixed layout of 15.4.1
   for `sig`.

**Server.** It stores both halves as text, as it does v1, and refuses a pair with the marker on
one half only with 400 `INVALID_PAYLOAD`. Every table that holds pairs gets a column `fmt SMALLINT
NOT NULL DEFAULT 1`, which takes 2 for a row whose pairs carry the marker; a row whose pairs
disagree is refused the same way. `fmt` is the server's word: no device decision rests on it. A
bound in bytes compares the decoded `body`, epoch and commitment included (`MAX_PAYLOAD_LENGTH`,
`decode_within` in [`utils.rs`](packages/api/src/server/utils.rs); the keyring rule of 15.10.2). A
cap in base64 characters gives a v2 `ct` room for the marker and the bytes in front of `c`: 51
characters more than the v1 `ct` of the same plaintext under a project key (36 bytes, exactly 48
characters), 47 under any other key (32 bytes, 40 or 44 characters).

The built caps do not leave that room: `V2_CT_OVERHEAD` is 47 ([`lib.rs`](packages/shared/src/lib.rs)),
the commitment alone, and a payment-method copy, under a project key, is checked with it
(`payment_methods_payload_is_bounded` in [`auth/mod.rs`](packages/api/src/server/auth/mod.rs)): a
copy at the top bucket needs 51. `MAX_WRAPPED_KEY_LENGTH` (256 characters) holds a v2 escrow wrap
carrying its epoch and `min` (15.3) only up to a seven-digit epoch. Decided by the owner on
2026-12-09 (backlog 0.24): the F2a server takes one overhead of 51 for every capped blob and raises
the wrapped-key cap to the largest v2 escrow wrap; no client writes a v2 pair before then.

### 15.2 Associated data

```
AAD    = field(label) || prefix || field(id_1) || ... || field(id_n) || field(u64_be(rev))
label  = "counted/v2/" || slot                                    // ASCII
prefix = field(project id) || field(u32_be(epoch))                // a slot under a project key (15.10.1)
prefix = nothing                                                   // a slot under any other key
```

`field(u64_be(rev))` is present exactly in the slots whose `rev` column says yes, and the ids are
those of the table, in its order. The label comes first and fixes how many fields follow and what each
holds (for `sig`, with the signed slot after the prefix), and every field carries its length, so the
encoding is injective across all slots. Every project-key slot binds its
project id and key epoch; under any other key the key scopes the blob to its account (5.1), and an
id is bound only where it tells apart the blobs under one key, or where the key does not scope it.
Project and account ids are drawn by the client before its first encryption (15.9.1, 15.8), so
every id below is known before the seal.

| Slot | Key | Ids after the prefix, in order | `rev` | Plaintext |
| --- | --- | --- | --- | --- |
| `project` | project | none (one project row per key) | yes | `ProjectPayload`, padded |
| `participant` | project | the row's entity id | yes | `UserPayload`, padded |
| `expense` | project | the row's entity id | yes | `ExpensePayload`, padded |
| `rule` | project | the row's entity id | yes: the rule's `version` column | `RecurringPayload`, padded |
| `history` | project | the entry's own entity id | no | `HistoryPayload`, padded |
| `claim-label` | project | the claimed participant's entity id, the claimant's account id | yes | a JSON string, padded |
| `payment-copy` | project | the claimed participant's entity id, the claimant's account id | yes: that of the account's `payment-methods` blob written in the same request (the copies are derived from it) | `PaymentMethods`, padded within the cap |
| `badge-copy` | project | the claimed participant's entity id, the holder's account id | yes | the holder's badge copy, `account_projects.distinctions_ct` under v1 |
| `member-key` | project | the member's account id | yes | `{"use":"member-key",..}` (8.6) |
| `sig` | project | the signed blob's slot, as ASCII, then that blob's ids | that blob's, when its slot has one | 15.4.1 |
| `roster-sealed` | project | the entry's `roster_hash` (15.8.3) | no | 15.8.3 |
| `keyring` | project | `u32_be(a)`, `prev` (32 bytes, or empty on the first page), `u32_be(live)` | no | 15.10.2 |
| `keyring-fill` | project | `u32_be(e)` | no | 15.10.4 |
| `escrow` | account | the project id, `u32_be(epoch)` of the wrapped key | no | 15.3 |
| `account-sk` | account | the account id | no | `KeyWrap` `account-sk` (7.1) |
| `account-kem` | account | the account id | no | `KeyWrap` `account-kem` (7.1) |
| `identity-key` | account | the account id | no | 15.8.1 |
| `display-name` | account | none (one per account) | no | a JSON string, padded |
| `preferences` | account | none | yes | `Preferences`, padded within the cap |
| `payment-methods` | account | none | yes | `PaymentMethods`, padded within the cap |
| `friend-label` | account | the friend request's id | no | a JSON string, padded within the cap |
| `friend-pins` | account | none | yes | `FriendPins` (9.2), padded from 320 bytes per entry within the cap |
| `recovery-record` | account | none | yes | 15.2.1, padded |
| `device-list` | account | none | yes | 15.2.1, padded |
| `amk` | password key | the account id, `u32_be(amk_epoch)` | no | `KeyWrap` `amk` (7.1) |
| `amk-recovery` | `rk_key` (7.5) | the account id | no | `KeyWrap` `amk-recovery` (7.1) |

- **"account" is the master key** (7.5), whose blobs no password change reseals: none of them binds
  `amk_epoch`, which moves at every password change while the key stays. `amk` binds it, as
  `open_amk` checks it in the plaintext; `amk-recovery` does not, as its plaintext does not, so that
  a wrap kept from an earlier generation still opens (7.5, `wrap_recovery` in
  [`crypto.rs`](packages/ui/src/crypto.rs)). `account-sk` and `account-kem`, the two halves of one
  keypair, bind the account id; `identity-key` too.
- **Reserved.** `amk-opaque` and `amk-passkey`: no build writes or reads them, and their ids are
  fixed with OPAQUE and passkeys (14.6). A slot added later takes a label of its own and never one
  of these.
- **Never v2**: the legacy `payments` rows (`PaymentPayload`, no longer written), the offline queue
  (local only, 15.9.5), the invitation and rotation boxes, which keep the hybrid construction of 8.6
  and 9.1 with its own context, and the cannot-open notice, signed and not sealed (15.10.4).
- **The membership row's blobs** (decided by the owner on 2026-12-13, backlog 0.145 (b), after an
  industry benchmark of that day, in docs/research/reviews/, not in this mirror). In v2
  `claim-label`, `payment-copy` and `badge-copy` are rows the project keeps, one per slot and ids,
  apart from the membership row (`account_projects`) that holds them under v1, so no membership
  change deletes one: each is listed in the manifest (15.8.2) and ends only by its tombstone in its
  own slot (15.2.1), as an MLS member's leaf leaves only by a Commit (RFC 9420 §12.1.3) and a TUF
  snapshot keeps every file it listed (§5.5). Who writes that tombstone:
  - a leave: the leaver's device, the blobs' one writer, in the leave request with the manifest it
    swaps, so a leave needs the project key and its token (8.1);
  - an unclaim, or payment methods no longer shared: the account's own device, in place of the delete
    of 8.3;
  - a removal: its commit, for the removed member's three, the other members' being restaged at m
    with their signatures, as badge copies are (15.10.6), where 8.5 clears them;
  - a reset or an account deletion, which leave no device of the account to write: the commit of the
    project's next key change, for each account the server reports gone (15.10.4, 15.10.6), the blobs
    staying readable until then to the members who could read them (15.7).

  A tombstone in these slots counts when its version is signed by the account its AAD names, or by
  the device that commits a key change, in that commit: the one-writer rule (8.5; 15.2.1, claims step
  5) is relaxed for that tombstone alone. `PUT /api/v1/auth/payment-methods` (8.3), which writes a
  copy in every project the account holds, carries a manifest swap for each project it writes into
  (15.8.2). Two points it leaves open: whether such a tombstone is terminal, as an expense's, when
  the same account claims the same participant again, or when a server that reports a current member
  gone has a key changer tombstone that member's blobs (backlog 0.151); and how their manifest
  entries name the participant, whose link to the claiming account the claim tag keeps from the
  server (backlog 25.18, 0.152).
- **Entity ids.** The entity id is 16 bytes the client draws before its first encryption of the row,
  or derives (15.9.1). Expenses carry it as `client_op_id`, which v2 makes mandatory; the other
  tables carry the columns of 15.9.1. The friend request's id becomes a UUID v4 the client draws
  before it seals the label.
- **References between rows.** In v2 every reference from one row to another (an expense's payers,
  debtors and author, a history entry's actor and entity, a rule's template) is the referenced row's
  entity id, and server row ids become transport only (R6 of 15.9.2). Without this, swapping two
  participant rows together with their entity ids would still reassign every share.

The v2 payload shapes are 15.2.1 (decided by the owner on 2026-12-09, backlog 0.29): the rows with
their merge groups and references by entity id, the history `target` and `changed`, the tombstone,
the keys of a member entry's sealed part, `claimTagSecret` and the reading of claims through the
claim tag (backlog 25.18), the writer's sealed device time (backlog 25.28), the account's recovery
record (backlog 0.69, 0.71, 0.125, 0.126), the own-device list (backlog 25.17, 0.103), what the
account and a reset request carry, and who converts each slot. Until the F2b floor the claim tag's
provenance state (own, converted or restaged, backlog 25.39) and the secret's stored hash are the
server's word; from it a claim counts only through a claim label its own account signed, and the
secret's hash sits in the removal's signed rotation entry (decided by the owner on 2026-12-11,
backlog 25.46 (a), 25.47 (b)). An
earlier identity key that a device lists after a reset without the recovery key is the server's word
until key transparency (backlog 25.8). A counter-signature of the verifier hash by the new recovery
key's `rsk_0` may come later as an additive entry of the extension map (15.5.2).

**Invitation boxes cannot take AAD** (section 9.1): a box keeps its hybrid construction and binds
its context through the KDF. Built from floor 3.2.10:

- The invitation as served names no sender account: it carries the sender's email and X25519
  public key (`from_email`, `from_public_key` of `ProjectInvitation` in
  [`lib.rs`](packages/shared/src/lib.rs)). The recipient takes as the sender the friend whose pinned
  public key is that key, and opens the box only with it; no such friend, no box (`open_invitation`
  in [`friends_service.rs`](packages/ui/src/friends/friends_service.rs); review 2026-12-09).
- The plaintext is
  `{"use":"invite","project":"<uuid>","from":"<account uuid>","to":"<account uuid>","key":"<b64url>"}`,
  keys in this order, no whitespace, unpadded: `serde_json` of `InviteKey` in the same file. It opens
  only if `use` is `invite`, `project` the invitation's project, `from` the friend whose key opened it
  and `to` the recipient's own account, compared as 16 bytes, so the built reader takes any form of
  UUID that `uuid` parses; the writer writes the canonical one. `key` decodes as canonical `b64url`
  to 32 bytes. This defeats reflection (9.1). From the F2b floor a writer appends `"min":<n>` after
  `key` (15.5.2); the built reader ignores it.
- An invitation for a project the device already holds is shown as "already a member" and never
  adopted.

#### 15.2.1 Payload shapes

Decided by the owner on 2026-12-09 (backlog 0.29), written on 2026-12-10 from that decision and those
of backlog 0.99, 0.100, 0.103, 0.125, 0.126, 25.18 (with 25.29 to 25.31, 25.38 and 25.39) and 25.28.
[`v2_shapes.rs`](packages/ui/src/v2_shapes.rs) reads and writes each plaintext below, the claims' reading apart, and no
build calls it yet (section 16, "Payload shapes"). Every plaintext below is a JSON plaintext v2 introduces, read by the strict,
byte-canonical reader of the notation. A slot this subsection does not name keeps the plaintext of its
v1 blob (15.1, Writer), less `kep` (15.10.1), with its built reader: the claim label, the payment-method
copy, the badge copy, the member-key entry, the account blobs and the wraps. The nine byte choices
left open on 2026-12-10 were decided by the owner on 2026-12-11 (backlog 0.127 to 0.132, 25.46 to
25.48), after a benchmark against established mechanisms
(docs/research/reviews/industry-benchmark-2026-12-10c.md, not in this mirror); each is written where
it applies and listed at the end, "Decided at the freeze". Two readings found on 2026-12-13 were
decided by the owner that day, after an industry benchmark (docs/research/reviews/, not in this
mirror), and are written below: every object of a row payload may end with its own `ext` (backlog
37.44 (c)), and a present `?` key never holds an empty value (backlog 37.45 (a)); and two more
the same way: a category id is checked by its form only, while `expenseType` is closed to its three
values (backlog 37.46 (b)), spelled as v1 writes them (backlog 37.47 (a)).

In the layouts, `?` after a value marks a key that is absent when it has nothing; every other key is
present. A present `?` key never holds an empty string, list or object (`""`, `[]`, `{}`): the reader
refuses one as malformed, and a writer, the conversion included, leaves the key out instead, so one
value has one encoding (decided by the owner on 2026-12-13, backlog 37.45 (a)), as DER encodes no
default value (X.690 §11.5), Protobuf writes no empty implicit-presence field and RFC 8949 §4.2.2
asks a deterministic encoding to require a tag present or require it absent, never allow either. A
key every layout lists without `?` may hold an empty value: a name, a summary, a list of shares.
`<uuid>` and every entity id are the form of the notation. An object keyed by ids has its keys
strictly ascending by their bytes. A list called strictly ascending is a JSON array ordered by the
bytes of each item's key (an entity id's 16 bytes, a hash's or a key's own bytes), no key twice, as
the notation orders binary lists.

**What a v2 row payload carries.**

- **No `eid`, `slot` or `kep`.** The AAD binds the slot, the entity id and the key epoch (15.2,
  15.10.1), and a reader takes a row's entity id from its AAD alone (the F2a plan, §3.3). None of the
  three is a key of any layout below, so a payload naming one is refused; the conversion drops them.
- **No server row id.** Every reference to another row is that row's entity id, resolved only to the
  bound row with that id (R6 of 15.9.2).
- **One top-level key per merge group** of the F2a plan, §3.1 (`groups` in
  [`merge.rs`](packages/shared/src/merge.rs):76-110). A group of one key is that key and its value; a
  group of several keys is an object named after the group, its keys in the order given. The
  payload's top-level `ext`, last, is a group of its own for a merge, but not for its flags (below).
  A group is what a merge compares and what a history entry's `changed` names.
- **Every object may end with an `ext`** (decided by the owner on 2026-12-13, backlog 37.44 (c)).
  Every object of a row payload whose keys its layout names, at any depth, may end with an `ext` of
  its own (15.5.2), so no part of a row is closed to an extension after the freeze: the payload, a
  group's object (`name`, `money`, `template`, `schedule`), and each object inside one, a category
  entry, `budgets`, an expense share, a rule's `payers` and `debtors` and each of their entries, a
  schedule's `rule` and `ends`, a history entry's `target`. Protobuf, TUF and COSE leave every layer
  extensible; a reader as strict as this one can be extended only where an `ext` was frozen in. Three
  kinds of object take none: an object keyed by ids (`monthly`, `budgetsCustom`, `defaultShares`),
  whose keys are ids, its extension going in the `ext` of the object that holds it; an entry of an
  `ext`, whose form 15.5.2 fixes; and the tombstone, whose plaintext is fixed below (backlog 37.54,
  open). An occurrence of a rule copies each side entry's `ext` onto the share it builds, a side
  entry having a share's form, so a share extension survives a recurring expense.
- **Extensions.** A reader skips an unknown non-critical entry of any `ext`, and every writer keeps it
  byte for byte, whether or not it changes the group it sits in, as W5 of 15.9.2 keeps unknown keys
  today. An unknown entry with flags 1 inside a group makes that group of that row read-only, the
  rest of the row and the project editable, and one with flags 2 hides that group of that row from
  the reader (15.5.2; decided by the owner on 2026-12-11, backlog 0.131 (b)). An unknown entry in the
  payload's top-level `ext` reaches the whole row, the row being what carries that `ext`: flags 1
  makes every group of the row read-only, and flags 2 hides the whole row, which then counts in no
  balance, as a row whose `money` group is hidden (decided by the owner on 2026-12-11, backlog 37.41
  (b)). Both keep X.509's scope, the object that carries the extension and no other (RFC 5280 §4.2),
  as JOSE `crit` (RFC 7515 §4.1.11) and COSE `crit` (RFC 9052 §3.1) fail the object that lists it; a
  group's own `ext` stays scoped to that group, and the `ext` of an object inside a group (a share, a
  side or its entry, a schedule's `rule` or `ends`, a category entry, `budgets`) acts on that group
  as the group's own does, as a share's acts on `money`. A history entry has no groups: its `target`'s
  `ext` reaches the whole entry, as its top-level one does. `group_effect` in
  [`v2_json.rs`](packages/ui/src/v2_json.rs) gives a group's effect from both maps.
- **Numbers** (decided by the owner on 2026-12-11, backlog 0.128 (b)). A money amount, `<amount>`
  below (`amount`, `sourceAmount`, a budget), is an integer count of hundredths of its currency's
  unit, for every currency, since stored JPY expenses carry cents (backlog 7.1): from -10^14 to
  10^14, `MAX_AMOUNT` in hundredths (`lib.rs`:50), a `-` allowed before a non-zero amount, as
  `is_valid_amount` accepts the negative amounts older builds wrote and the JSON import keeps
  (`lib.rs`:54-56). A writer takes it with `to_cents` (`lib.rs`:36-38), so a typed sub-cent amount,
  which `parse_plain` keeps (`expense_form_helpers.rs`:190-192), moves to its cent. An exchange rate,
  `<rate>` below (`rate`, `rateAck`), is a JSON string holding the decimal Rust's `f64` `Display`
  writes, the shortest plain decimal that reads back to the same double (`"12"`, `"0.5"`,
  `"0.0000001"`), and passes `is_valid_rate` (`lib.rs`:250-252); the reader refuses it unless it parses
  as an `f64` that `Display` writes back to the same bytes. Every other number is an integer of the
  notation, in the range its key gives (the notation, this list and the layouts below; decided by
  the owner on 2026-12-11, backlog 0.140 (c)), every range inside 0 to 2^53 - 1.
  Analogue: Matrix canonical JSON, "Float values are not permitted", and RFC 8785,
  Appendix D, which keeps money out of doubles. A date is `YYYY-MM-DD`, as the v1 payloads write it
  (`Date` in [`time.rs`](packages/shared/src/time.rs)).
- **Device time.** The writer's sealed device time, `at`, is an integer count of seconds since
  1970-01-01T00:00:00Z UTC, leap seconds ignored (decided by the owner on 2026-12-11, backlog 25.48
  (a)), as MLS `Lifetime` (RFC 9420 §7.2), the JWT NumericDate (RFC 7519 §2) and X.509 GeneralizedTime
  count whole seconds. It is from 0 to 2^53 - 1 (`TIMES`; backlog 0.140 (c)), about 285 million
  years, as Matrix canonical JSON keeps its millisecond timestamps inside that range; MLS's `uint64`
  is binary and the JWT names no range.
- Padding is `pad_json`'s for every slot the table of 15.2 pads ([`lib.rs`](packages/shared/src/lib.rs)):
  spaces after the JSON, to `max(len, 256)` rounded up to a power of two, `len` the length of the
  bytes before them. A reader refuses as malformed a plaintext of that slot whose length is not
  exactly that, longer or shorter (decided by the owner on 2026-12-11, backlog 37.42 (b);
  `read_padded` in [`v2_json.rs`](packages/ui/src/v2_json.rs)), so one value has one sealed
  encoding, one signed `payload` (15.4.1) and one version hash; a slot padded within the cap keeps
  its own rule (15.2). TLS 1.3, MLS (RFC 9420 §6.3.1) and Signal leave the length free, but none
  signs its padded plaintext; the length is here a function of the content, as Padmé's.

**The project** (`project`), from `ProjectPayload` (`lib.rs`:321) and the keys builds put in its
`extra` map:

```
{"name":{"name":<string>,"description":<string>?,"ext":[...]?},
 "currency":<string>,
 "status":"ongoing"|"closed"|"archived",
 "emoji":<string>?,
 "kind":"personal"?,
 "budgets":{"monthly":{<category id>:<amount>,...},"alert":<bool>,"ext":[...]?}?,
 "budgetsCustom":{<custom category id>:<amount>,...}?,
 "categories":[<category entry>,...]?,
 "gainsDebitReceiver":"created"|true?,
 "defaultShares":{<participant entity id>:<integer>,...}?,
 "importing":true?,
 "rotatedFrom":[<b64>,...]?,
 "claimTagSecret":<b64url of 32 bytes>?,
 "ext":[...]?}
```

- `status` is always present: a v1 payload without it takes the served column at conversion
  (`lib.rs`:326-328). `emoji` passes the allow-list (`lib.rs`:418-427). `kind` has the one value 3.4.x
  writes ([`personal_cards.rs`](packages/ui/src/projects/personal_cards.rs):68).
- `budgets` is the `Budgets` struct (`lib.rs`:496-502), present only with a `monthly` entry, keyed by
  built-in category ids; `budgetsCustom` keys custom category ids to amounts above zero
  (`lib.rs`:439-452). `categories` holds at most 30 entries, each in one of the three forms
  [`custom.rs`](packages/ui/src/categories/custom.rs):300-384 writes, keys in this order: a custom
  category `{"id":"c-"+8 hex digits,"name":<string>,"emoji":<string>?,"parent":<built-in id>}`, an
  override `{"id":<built-in id>,"name":<string>?,"emoji":<string>?,"hidden":true?}`, and a deletion
  `{"id":<string>,"parent":<built-in id>,"deleted":true}`, each with an `"ext":[...]?` last (backlog
  37.44 (c)), in the order the user gave them.
- `gainsDebitReceiver` has the meaning of 15.9.6, as `lib.rs`:344 and :382 write it.
- `defaultShares` replaces the v1 keys `defaultShares:<row id>` (`lib.rs`:346-352), keyed by the
  participant's entity id, each count from 2 to 99; a count of 1 is no entry.
- `importing` is there only while an import runs
  ([`import_write.rs`](packages/ui/src/projects/import_write.rs):28, :168, :184).
- `rotatedFrom` is the chain of 8.5 as v1 wrote it, standard base64 ([`rotation.rs`](packages/ui/src/rotation.rs):14-34),
  the one `b64` value of a v2 payload; no v2 writer adds a hash (15.10.6).
- `claimTagSecret` is the secret of backlog 25.18 ([participant-tag.md](docs/plans/participant-tag.md)
  §2.1, not in this mirror), written by a v1 build into `extra` from its slice S1 and kept by the
  conversion. It changes only in a removal's commit (15.10.6, backlog 25.30), whose rotation entry
  signs its `claim_secret_hash` (15.8.3; decided by the owner on 2026-12-11, backlog 25.47 (b)), as
  MLS group state moves only by signed Commits (RFC 9420 §6.1) and a TUF snapshot signs the versions
  it vouches for.
- Groups: `name`, `currency`, `status`, `emoji`, `kind`, `budgets`, `budgetsCustom`, `categories` and
  `gainsDebitReceiver` as `merge.rs`:100-110; `defaultShares`, `importing`, `rotatedFrom` and
  `claimTagSecret` each one group, as `merge.rs` treats a key it does not list. The default shares of
  every participant are one group, where each v1 key was one.

**A participant** (`participant`): `{"name":<string>,"removed":true?,"ext":[...]?}`, one group,
`participant` (`merge.rs`:98), from `UserPayload` (`lib.rs`:506).

**An expense** (`expense`), from `ExpensePayload` (`lib.rs`:541) and `ExpenseShare` (`lib.rs`:521):

```
{"money":{"amount":<amount>,"expenseType":"expense"|"transfer"|"gain",
          "payers":[{"pid":<participant entity id>,"amount":<amount>,"ext":[...]?},...],
          "debtors":[{"pid":<participant entity id>,"amount":<amount>,"ext":[...]?},...],
          "sourceCurrency":<string>?,"sourceAmount":<amount>?,"rate":<rate>?,"estimate":true?,
          "ext":[...]?},
 "name":<string>,
 "date":"YYYY-MM-DD",
 "description":<string>?,
 "category":<string>?,
 "author":<participant entity id>?,
 "recurring":<rule entity id>?,
 "at":<the writer's device time>,
 "ext":[...]?}
```

- `payers` and `debtors` replace `shares`: a v1 share with `isDebt` false is a payer. Each list is
  strictly ascending by `pid`, a participant at most once on a side.
- `author` replaces `authorId` and `recurring` replaces `recurringId`, a rule's id, which is its entity
  id (15.9.1). `category` is a category id, built-in or custom.
- **Category ids by form, `expenseType` closed** (decided by the owner on 2026-12-13, backlog 37.46
  (b) and 37.47 (a)). A category id, here, in a rule's template, as a `budgets` key, an override's
  `id` or a `parent`, is checked by its form only: a built-in id any non-empty string, a custom one
  `c-` and 8 lower-case hex digits. A reader does not check it against its own lists, so an id a
  later build adds shows as Other on an older device, as v1 shows it: a category is display.
  `expenseType`, here and in a rule's template, decides what an amount means, so it is one of
  `expense`, `transfer` and `gain`, v1's bytes (`ExpenseType::as_str`, `lib.rs`:2097), which the
  conversion copies unchanged; any other value, `Expense` included, is refused as malformed. A later
  kind of expense is written with a flags-2 entry in the `ext` of the group that holds it (`money`,
  or a rule's `template`), `expenseType` holding one of the three, so an older device hides that
  group and leaves the row out of balances (15.5.2) rather than counting it by rules that are not
  the writer's. JOSE and COSE `crit` (RFC 7515 §4.1.11, RFC 9052 §3.1) and MLS (RFC 9420 §13) fail
  what they do not understand; ProtoJSON warns against renaming an enum value at a format change,
  and every other closed value set of these layouts is lower case.
- `at` is the writer's device time at the creation (backlog 25.28), which no edit changes. The time
  shown for the expense is that clock, sealed and unverified.
- Groups: `money`, `name`, `date`, `description`, `category`, `author` and `recurring` as
  `merge.rs`:78-87, then `at`.

**A rule** (`rule`), from `RecurringPayload`, `Template`, `Side` and `Rule`
([`model.rs`](packages/ui/src/recurring/model.rs):26-100):

```
{"template":{"name":<string>,"expenseType":"expense"|"transfer"|"gain","category":<string>?,"amount":<amount>,
             "payers":{"exact":<bool>,"entries":[{"pid":<participant entity id>,"amount":<amount>,"ext":[...]?},...],"ext":[...]?},
             "debtors":{"exact":<bool>,"entries":[{"pid":<participant entity id>,"amount":<amount>,"ext":[...]?},...],"ext":[...]?},
             "sourceCurrency":<string>?,"sourceAmount":<amount>?,"rate":<rate>?,"rateAck":<rate>?,
             "variable":<bool>,"ext":[...]?},
 "schedule":{"rule":{"freq":"weekly"|"monthly"|"yearly","interval":<integer>,"anchor":"YYYY-MM-DD",
                     "ends":{"kind":"never"}|{"kind":"on","value":"YYYY-MM-DD"}|{"kind":"after","value":<integer>},
                     "ext":[...]?},
             "next":<integer>,"ext":[...]?},
 "paused":<bool>,
 "seed":<uuid>,
 "author":<participant entity id>?,
 "ext":[...]?}
```

- `entries` replace the `[row id, amount]` pairs of `Side` (`model.rs`:37-40), strictly ascending by
  `pid`, each in the form of an expense share. Each form of `ends` takes an `"ext":[...]?` last too
  (backlog 37.44 (c)). The keys v1 writes as `null` (`sourceCurrency`, `sourceAmount`, `rate`,
  `rateAck`) are absent.
- Ranges (backlog 0.140 (c)), each the `u32` that [`model.rs`](packages/ui/src/recurring/model.rs)
  holds the value in, so a v1 rule converts without a value lost: `interval` from 1 to 2^32 - 1
  (`Rule.interval`), 0 having no meaning; a v1 rule with 0, which no build writes (`view.rs`:28 takes
  `max(1)`), converts with 1, which every build already reads it as (`schedule.rs`:13,
  `labels.rs`:25). `ends.value` after a count from 0 to 2^32 - 1 (`Ends::After`), 0 a rule that ends
  before its first occurrence, as `schedule.rs`:25 reads it. `next`, the index of the first occurrence
  not yet written, from 0 to 2^32 - 1 (`RecurringPayload.next`). The repeat picker offers less (an
  interval to 99, a count to 999, `repeat_picker.rs`:192 and :255), a bound of the form and not of
  the format.
- Groups: `template`, `schedule`, `paused`, `seed` and `author` as `merge.rs`:89-96; `next` merges as
  the larger value (the F2a plan, §3.1).

**A history entry** (`history`), from `HistoryPayload` (`lib.rs`:300):

```
{"summary":<string>,
 "actor":<participant entity id>?,
 "action":"created"|"updated"|"deleted"?,
 "target":{"slot":"project"|"participant"|"expense"|"rule","eid":<entity id>?,"rev":<integer>?,"ext":[...]?}?,
 "changed":[<group name>,...]?,
 "at":<the writer's device time>,
 "ext":[...]?}
```

- `actor` replaces `actorUserId`: who the entry says acted, a claim; from the F2b floor its `sig` pair
  says who wrote it (15.4.1).
- `action` and `target` are both present or both absent, absent for an entry about no row. `target`
  replaces `entity` and `entityId` (`lib.rs`:1984-1997): `eid` is the row's entity id, absent exactly
  for `project`; `rev` is the `rev` the described write produced, a tombstone's for a delete, and is
  absent only in an entry converted from v1, which recorded none. This JSON copy of `rev` is from 1
  to 2^53 - 1 (`TARGET_REVS`; decided by the owner on 2026-12-11, backlog 0.140 (c)), so a
  JavaScript reader of an export reads it exactly; the row's own `rev` keeps the range of 15.4 in
  its binary forms, and passes 2^53 - 1 only after 2^37 writes at the largest step 15.4 allows.
- `changed` is present exactly with `updated`: the groups the write changed, at least one, in the
  order of the slot's layout above.
- `at` is the writer's device time (backlog 25.28). A history entry is never edited and has no groups.

**The tombstone.** From the F2b floor a delete of an expense or a rule is a signed write (15.4.1) in
the row's own slot, under its ids, at stored `rev` + 1, of the plaintext `{"deleted":true}`, padded
(the F2a plan, §3.1). So is the end of a claim label, a payment-method copy or a badge copy (15.2,
backlog 0.145 (b)), padded as its slot pads, a copy's at the `rev` of the `payment-methods` blob
written in the same request. A participant is never deleted (`removed`, `lib.rs`:537). A tombstone is
terminal: a device that holds a verified tombstone of a row reads as unreadable any version of it at a
higher `rev` and any whose `parent` is the tombstone's version hash, and an edit that meets one parks
with "Discard" as its only action. The server keeps the tombstone pair in the row's place while the
project lives, answers a later write of the row as it answers a write of a gone row (404), and the
manifest lists it (15.8.2). It carries no time; its history entry does.

**A member entry's sealed part** (`roster-sealed`, 15.8.3):

```
{"salt":"<b64url of 32 random bytes>",
 "name":<string>,
 "pcert":"<b64url of pcert>"?,"pcertSig":"<b64url of 3,373 bytes>"?,
 "rpk":"<b64url of 1,984 bytes>"?,"generation":<integer>?,
 "ext":[...]?}
```

- `name` is an account member's display name (its `display-name` blob) when the entry is written, or
  the name a link-only device's user typed, possibly empty. The name shown on a claim stays its claim
  label.
- `pcert` and `pcertSig` (15.8.1) are present exactly for an account member; `rpk` and `generation`
  exactly when the entry's `c_P` is not empty, `generation` a `u32` value of the notation, and a
  device takes them only if `c_P` equals `SHA-256(field("counted/v2/rpk-commit") || field(project id)
  || field(rpk))` ([`recovery_sign.rs`](packages/shared/src/recovery_sign.rs):34-36). No claimed
  participant (backlog 25.18 D7 (a)). No badge: the sealed part carries the name only, and badges stay
  in `badge-copy`, written by their holder (decided by the owner on 2026-12-11, backlog 0.130 (a)),
  as a Signal group `Member` holds `userId`, role and `profileKey` while badges are a profile field.
- **A member the genesis names** (decided by the owner on 2026-12-10, backlog 0.99 (a)): its first
  member entry, which continues its genesis instance (15.8.3), carries `c_P` and the sealed `rpk` when
  its device holds one, as an entry that starts an instance does. It is the one entry that binds `c_P`
  without starting an instance; every later one moves it only as 15.8.4 says.

**Claims: from a claim tag to a participant and an account.** Backlog 25.18 replaces
`account_projects.user_id` by a claim tag (participant-tag.md §2.1, §2.5; D1 (a)), from its slice S2:

```
claim_tag         = HMAC-SHA256(claimTagSecret, field("counted/claim-tag") || field(project id)
                                || field(u32_be(participant row id)))
claim_secret_hash = SHA-256(field("counted/claim-tag-secret") || field(claimTagSecret))
```

Each claim the server serves with the roster (`claimTag`, the 32 bytes in `b64`; `member`, the
claimant's `member_ref` in `b64url`; `claimTagBy`; `admin`; and the `claim-label`, `payment-copy` and
`badge-copy` pairs it has) is read in this order:

1. The device takes `claimTagSecret` from the project payload only as the secret pin allows (the
   stored `claim_secret_hash` and the device's own pin, participant-tag.md §2.5, backlog 25.30), and
   computes the tag of every served participant row over its row id. Row ids are transport and bound
   by nothing (R6 of 15.9.2), so a matching tag says which participant the server presents the claim
   for, no more. A claim whose tag matches no participant claims nothing.
2. `member` is `u8(1) || account id`; any other kind refuses the claim. With the participant's entity
   id E, bound by its AAD, and that account id A, the three pairs open with the ids (E, A) of 15.2 or
   are unreadable: a server that moves row ids between participants, or names another account, makes
   the pairs of each claim it moved fail, and never shows them under another participant or account.
3. From slice S6 a badge copy's distinction signs the project id and the tag computed for E under a
   new context label (backlog 25.18 D3 (a)); until then the participant row id
   (`distinction_message`, `lib.rs`:3340).
4. `claimTagBy` is `own`, `converted` or `restaged` (backlog 25.29 (a), 25.39 (a); participant-tag.md
   §2.6). An `own` tag is the account's claim, which its own device maps and through which alone a
   removal resolves the account; a `converted` or `restaged` one is only preselected in the picker of a
   device with no local identity, one tap writing it as its own (backlog 25.38 (a)). Until the F2b
   floor the state and the stored hash are the server's word.
5. **What F2b signs of them** (decided by the owner on 2026-12-11). From the F2b floor the three claim
   pairs are signed blobs (15.4.1), and:
   - a claim counts only through a claim-label version signed (15.4.1) by the account its AAD names,
     that account's own statement that it claims E (backlog 25.46 (a)): the tag is then only the
     server's index and `claimTagBy` advisory, every claim write carries a label, and a claim without
     a verified label shows no payment copy, as an MLS leaf is signed by its own member (RFC 9420
     §7.2);
   - a project version whose `claimTagSecret` differs from its parent's counts only if its
     `claim_secret_hash` equals the one the newest verified removal entry signs (15.8.3, backlog 25.47
     (b)), and that signed hash takes the place of the stored one in step 1, so a device with no pin
     checks the secret against the roster, not the served hash. A project with no removal yet keeps
     its first secret on first sight.

**The recovery record** (`recovery-record`), the account's sealed `rpk` record of 15.8.4 (backlog
0.37, 0.69, 0.71), under the master key, v2 only, with the AAD `field("counted/v2/recovery-record") ||
field(u64_be(rev))`:

```
{"current":{"generation":<integer>,"rpk":"<b64url of 1,984 bytes>","verifierHash":"<b64url of 32 bytes>"}?,
 "pending":{"rpk":"<b64url of 1,984 bytes>","verifierHash":"<b64url of 32 bytes>"}?,
 "replacedIdentityKeys":["<b64url of 1,984 bytes>",...],
 "replacedRpks":["<b64url of 1,984 bytes>",...],
 "signature":"<b64url of 3,373 bytes>",
 "ext":[...]?}

verifier_hash = SHA-256(field("counted/v2/recovery-verifier") || field(recovery_verifier))     // 7.5
S             = field("counted/v2/recovery-state") || field(account id) || field(current)
                || field(pending) || field(replaced identity keys) || field(replaced rpks) || field(ext)
current       = u32_be(generation) || rpk || verifier_hash, 2,020 bytes, or empty
pending       = rpk || verifier_hash, 2,016 bytes, or empty
signature     = the composite signature over S by the account identity key, context recovery-state
```

The two lists are strictly ascending, in JSON and as the concatenations S takes; `ext` enters S in its
binary form.

- **It replaces a local copy.** 0.37 keeps `rpk` on the device that computed it, a v1 pair under an
  HKDF key labelled `counted-held-rpk-v1` holding `use`, `account`, `generation`, `rpk` and `checked`
  ([`held_rpk.rs`](packages/ui/src/auth/held_rpk.rs):17-29). That copy stays a local cache, not part
  of the format; the record's own slot takes the place of its label.
- **Only checked keys.** The record has no `checked`: a device writes an `rpk` into it only for a key
  it made and showed as saved, a key typed that opens the account's recovery wrap to the master key
  the device holds (backlog 0.99 (a), below), or the key that opened the wrap in a recovery (7.5). A
  typed key that opens nothing is never written.
- **Current and pending.** `current` is the key in effect, its `verifierHash` over the account's
  `recovery_verifier`; `pending` is the key a replacement made with the password alone waits 72 hours
  to put in effect (7.5), with its `rpk_0`. A device that finds the served current hash equal to the
  pending one writes the record again with `pending` as `current`, generation 0, and the earlier
  `rpk` in `replacedRpks`; a replacement with the old key typed, in effect at once, does the same in
  one write. After a revocation (R2, 15.8.4) the compromise commit writes generation g + 1 with
  `rpk_{g+1}` and moves `rpk_g` to `replacedRpks`. An account without a recovery key has no
  `current`.
- **Earlier keys** (decided by the owner on 2026-12-10, backlog 0.126 (a)). The device that replaces
  the account identity key, in a compromise rotation's commit, adds the replaced public key to
  `replacedIdentityKeys`; a reset adds the one the server served before it, which is the server's word
  until key transparency (backlog 25.8). `replacedRpks` holds every `rpk` a replacement or a revocation
  retired from the record. Nothing removes an entry, as Keybase keeps revoked keys in its sigchain;
  the two lists are what backlog 25.17 reads to show **Previous key**.
- **The signature** (decided by the owner on 2026-12-10, backlog 0.125 (a)) covers the whole record and
  verifies under the account identity key the device pinned (15.8.1), or on first sight the one the
  server serves. A record that does not open or does not verify counts no `rpk` and changes nothing.
  A compromise rotation reseals the record under the new master key and signs it again under the new
  identity key in its commit, as 15.5.1 does for the account's format entry. A counter-signature of
  `current` by that key's `rsk_0` may follow the freeze as a non-critical entry of `ext`.
- **When an `rpk` counts.** It is used to bind `c_P` in a new member entry (15.8.4), and as the local
  truth backlog 25.17 checks, only while its `verifierHash` equals the hash the server serves for the
  key in effect (backlog 0.100 (b)); a revocation is never verified with it (15.8.4).
- **Written** as a v2 pair from the first build that writes it (backlog 0.69, 0.71), at the earliest
  from the F2a floor since it needs the account identity key; it has no v1 form and nothing converts
  it, as the identity wrap (15.8.1). The server stores it with the account, replaced over
  `expected_rev`; `retire_generation` and `restore_generation` copy it and a reset replaces it, as they
  do the friend pins ([`account_key_repository.rs`](packages/api/src/server/auth/account_key_repository.rs):103-139,
  [`recovery_repository.rs`](packages/api/src/server/auth/recovery_repository.rs):473-514, :640-683).
  Its row in docs/e2ee.md, with its write time, is backlog 0.105, owed before 0.69.

**Served with the account** (`Account`, `lib.rs`:739-805), the wrap from the build of backlog 0.70,
the hashes from that of 0.71; before 0.70 the recovery wrap was served only after the reset link and
the recovery `auth` ([`recovery.rs`](packages/api/src/server/auth/recovery.rs):145-160):

- `recoveryVerifierHash` and `recoveryPendingVerifierHash`, `verifier_hash` above over
  `accounts.recovery_verifier` and `.recovery_pending_verifier`, 32 bytes each in the encoding
  `Account` gives its byte fields (`public_key`, `lib.rs`:711), absent when the column is empty;
- `recoveryWrap`, the `amk-recovery` pair of the key in effect as stored (7.1, 7.5), never a pending
  replacement's, to the account's own session only, absent without a recovery key, so that a typed
  key is checked by opening it (backlog 0.99 (a)). A stolen session gets a wrap under `rk_key`, an
  HKDF output of the recovery key's 256 random bits, which no search opens; it already gets
  `amk_wrap`, under the password.

The server derives both hashes from columns it holds and already holds the wrap; the hashes' row in
docs/e2ee.md ships with 0.71.

**The own-device list** (`device-list`, reserved here; backlog 25.17 D1 (a), D2 (a), 0.103 (a)), under
the master key, v2 only, a slot of its own so that the server cannot file another account blob in it,
with the AAD `field("counted/v2/device-list") || field(u64_be(rev))`:

```
{"devices":[{"id":<uuid>,"key":"<b64url of 1,984 bytes>","label":<string>,"added":"YYYY-MM-DD",
             "certs":["<b64url of 32 bytes>",...],"signature":"<b64url of 3,373 bytes>","ext":[...]?},...],
 "ext":[...]?}
```

- `devices` is strictly ascending by `id`, a UUID v4 the install draws once. `key` is the public half of
  the install's list key, a composite key of 15.11 whose seed the install draws at random and keeps in
  its own store only, outside the master key (0.103 (a)). `label` is at most 64 bytes of UTF-8 the
  install writes for itself, its platform and browser or model (D4 (a)); `added` the day its entry was
  first written, by its clock. The record is padded by `pad_json`, so its length follows how many
  devices and certificates the account has, which its roster entries tell anyway.
- `certs` lists the `cert_hash` (15.8.1) of every `device` roster entry its install wrote, strictly
  ascending. One `signature` per entry (decided by the owner on 2026-12-11, backlog 0.127 (b)), the
  composite signature by the install's list key, context `device-list`, over
  `field("counted/v2/device-list-entry") || field(account id) || field(id) || field(key) ||
  field(label) || field(added) || field(cert_hash list) || field(ext)`: `id` its 16 bytes, `label` its
  UTF-8 bytes, `added` its 10 ASCII bytes, the list the concatenation of the notation and `ext` the
  entry's own in binary form. The install signs again at each addition. An entry whose signature
  does not verify under its `key` counts none of its hashes, label or date. Analogue: a TUF targets
  role signs one list of hashes, and each iCloud Keychain device signs the circle as a whole; one
  signature per hash would take about 2.25 MB in `b64url` for an install in 500 projects, past the
  1 MiB cap, and leave the label to any master-key holder.
- An install writes the record in the same request as each `device` entry it writes, over
  `expected_rev`, adopting then adding as the friend pins do (9.2, rules 1, 3 and 5), and never changes
  another install's entry. A compromise rotation writes it anew in its commit with the rotating
  install's entry alone; a reset's request carries the resetting install's entry alone; a routine
  password change leaves it. `retire_generation`, `restore_generation` and a reset treat it as the
  recovery record. A stale entry stays until the next compromise rotation (D7 (a)). Its row in
  docs/e2ee.md and its preflight invariant ship with 25.17 S3.

The synced friend pins (9.2) take the slot `friend-pins` in the table of 15.2, their plaintext that of
9.2, `rev` in place of `expected_iv`.

**A reset request** (`RequestReset`, `lib.rs`:1059-1078, built with a fresh master key and keypairs in
[`recovery_flow.rs`](packages/ui/src/auth/recovery_flow.rs):168-189) carries none of the account's v2
key material today. From the F2a floor it also carries, under the new master key: `identityWrap`, the
`identity-key` pair of a fresh seed (15.8.1), and `identityPublicKey`; `accountFormat`, the account's
format entry F and its signature under that key (15.5.1); `recoveryRecord`, with neither `current`
nor `pending` (a reset leaves no recovery key, `recovery_repository.rs`:500-502) and with
`replacedIdentityKeys` holding the identity public key the server served before the reset, which
`RecoveryStart` (`lib.rs`:1008) then serves; and `deviceList`, the resetting install's entry alone.
`apply_reset` puts them in place with the keypair, a second request replaces them with the queued
keys (backlog 0.96), and an undone reset brings the retired ones back. The blobs with `rev` carry
`rev` 1 under the new master key, whose pins start empty (15.4; decided by the owner on 2026-12-11,
backlog 0.129 (a)).

**Who converts each slot** (15.5 step 3, backlog 37.24):

| Slot | Converted by | `rev` written | Signature (15.4.1) |
| --- | --- | --- | --- |
| `project`, `participant`, `expense`, `rule` | any member's device, in the project's batches, the project row last | stored `rev` + 1 (a rule: its `version` + 1) | kind 2 |
| `history` | the same | none | kind 2 |
| `claim-label`, `badge-copy`, `member-key` | the claimant's, holder's or member's own device, at its first sync of the project after it pins `format {2}` | 1 | kind 1 |
| `payment-copy` | its account's own device, with the conversion of `payment-methods` at login | that blob's, 1 | kind 1 |
| `escrow`, `account-sk`, `account-kem`, `display-name`, `friend-label`, `friend-pins`, `payment-methods`, `preferences` (last), `amk` | the account's own device, at login | 1 where the slot has `rev` | none |
| `amk-recovery` | the account's own device, the next time the recovery key is typed, saved or replaced (below) | none | none |
| `identity-key`, `recovery-record`, `device-list`, `sig`, `roster-sealed`, `keyring`, `keyring-fill` | nothing: never v1 | | |

A converter never writes another account's blob, each of these having one writer (8.5): until its
owner's device converts it, a claim label, payment copy, badge copy or member-key entry left v1 in a
project pinned at format 2 is unreadable (15.1, step 1), and the participant shows claimed with no
name or payment method, as after a v1 key change clears them (8.3, 8.5). A converted row maps the v1
keys as above: row ids to the entity ids of bound rows (a row with none gets one the converter draws,
15.5), `shares` to `payers` and `debtors`, `authorId`, `actorUserId`, `entity` and `entityId` to
`author`, `actor` and `target`, `defaultShares:<row id>` to `defaultShares`, `null` values dropped,
a value that would be `""`, `[]` or `{}` under a `?` key dropped (backlog 37.45 (a)), `eid`, `slot`
and `kep` dropped; and the `at` of an expense or a history entry is the row's served
`created_at` truncated to the second (review 2026-12-10 R4.1), which the migration of backlog 25.28
rounds to the day only for rows already converted (backlog 25.49). Every v1 amount becomes `to_cents`
of it and every rate the `Display` form of its `f64`: the app calls an expense consistent when the
`to_cents` of its shares sum to that of its amount (`sums_to_total`, `lib.rs`:43-46;
`payments_are_inconsistent`, [`decrypted.rs`](packages/ui/src/decrypted.rs):285-293), so every row
keeps its verdict by construction (backlog 0.128 (b)). A key no v1 build writes has no v2 form and
is dropped.

**`amk-recovery`** (decided by the owner on 2026-12-11, backlog 0.132 (a)). Its key comes from the
recovery key, which no device keeps (15.8.4), so no login converts it. It stays outside the
account's format pin, read as v1 or v2, until the recovery key is next typed, saved or replaced,
when the device seals it as v2; a device that has opened or written a v2 `amk-recovery` pins that
slot at 2 and reads a v1 one there as unreadable from then on. Analogue: LUKS2, whose
`luksConvertKey` converts a keyslot only with that keyslot's passphrase.

**Decided at the freeze** (by the owner on 2026-12-11), each written above where it applies:

- **0.127 (b)**: one list-key signature per own-device list entry, over its id, key, label, date and
  hash list, as a TUF targets role signs one list of hashes.
- **0.128 (b)**: money amounts in integer hundredths for every currency, converted with `to_cents`;
  rates as decimal strings in `f64` `Display` form; no fraction in any v2 JSON, as Matrix canonical
  JSON permits no float.
- **0.129 (a)**: account-blob `rev` pins kept per master key, a reset writing `rev` 1, and a device
  keeping the pins of every master key it has held (15.4), as TUF drops its pins at a key rotation
  (§5.3 step 11) and MLS ReInit restarts at epoch 1 (RFC 9420 §11.2).
- **0.130 (a)**: a member entry's sealed part carries the name only, badges staying in `badge-copy`,
  as Signal keeps badges out of its group `Member`.
- **0.131 (b)**: an unknown critical `ext` entry inside a row group makes that group read-only, and
  flags 2, must understand to read, hides it (15.5.2), with X.509's scope (RFC 5280 §4.2) and the
  meaning of JOSE, COSE and MLS for flags 2.
- **0.132 (a)**: `amk-recovery` outside the account's format pin until the recovery key is next
  typed, then pinned at 2 once a device has seen a v2 wrap, as LUKS2 converts each keyslot with its
  own passphrase.
- **25.46 (a)**: from F2b a claim counts only through a claim label signed by the account its AAD
  names, as an MLS leaf is signed by its member (RFC 9420 §7.2).
- **25.47 (b)**: a removal's rotation entry signs `claim_secret_hash` (15.8.3), as MLS state moves
  only by signed Commits and a TUF snapshot signs what it vouches for.
- **25.48 (a)**: `at` in integer seconds since the epoch, as MLS `Lifetime`, the JWT NumericDate and
  X.509 GeneralizedTime count them.

Their vectors are owed in section 16. These four have theirs there, under "Canonical JSON" and
"Extension map":

- **0.139 (a)**: strings written with the escapes of RFC 8785 §3.2.2.2 and Matrix canonical JSON
  only, lower-case hex, everything else raw UTF-8, no Unicode normalisation (the 15 notation).
- **0.140 (c)**: a range per key, every one inside I-JSON's 2^53 - 1 (RFC 7493 §2.2, RFC 8785
  Appendix B, Matrix): `at` from 0, a rule's `interval` from 1, `ends.value` and `next` from 0, the
  last three to 2^32 - 1, and a history entry's `target.rev` from 1 to 2^53 - 1.
- **37.41 (b)**: an unknown flags-1 or flags-2 entry in a row payload's top-level `ext` makes the
  whole row read-only or hidden, as X.509, JOSE `crit` and COSE `crit` fail the object that carries
  it.
- **37.42 (b)**: a padded plaintext is refused unless its length is exactly `pad_json`'s for its
  content, a deterministic length as Padmé's, under the signature that covers the padding (15.4.1).

Decided by the owner on 2026-12-13, with theirs under "Payload shapes":

- **37.44 (c)**: every object of a row payload whose keys its layout names may end with an `ext`
  of its own, a rule's side entries included, as Protobuf, TUF and COSE leave every layer
  extensible; an inner object's `ext` acts on the group that holds it.
- **37.45 (a)**: a present `?` key never holds `""`, `[]` or `{}`, refused by the reader and
  dropped by the conversion, as DER, Protobuf implicit presence and RFC 8949 §4.2.2 keep one
  encoding per value.
- **37.46 (b)**: category ids checked by form only; `expenseType` closed to its three values, a new
  kind arriving with a flags-2 entry, as JOSE and COSE `crit` and MLS fail what they do not
  understand.
- **37.47 (a)**: `expenseType` spelled `expense`, `transfer`, `gain`, v1's bytes, as Git's SHA-256
  transition changes only what must change and ProtoJSON warns against renaming enum values.

### 15.3 Key adoption

Built ahead of v2, as it does not depend on the format: a held key that has opened the project on
the device is never replaced (section 6), except under the rotation rule (8.5). A held key that
never has is replaced by a candidate that opens the cached row, or the served row when nothing is
cached, only once the user confirms the switch (2026-11-06), which keeps a wrong link correctable
without letting a served row decide; this answers the question formerly in 15.8. The server
learns nothing new from it: the question is local, and the candidate's claim token it sees on the
check is the one it already saw when a held key refused a new link. In v2 "opens" adds the
commitment: a project row opens under K when steps 1 to 8 of 15.1 pass and the plaintext parses as
the project payload, so a row built to pass the tag under two keys opens under one only.

What a device keeps of an adoption (`key_opened`, `chain_seen`, the pins of 15.10.3) stays in its
local store and is not part of the format. The candidates it is offered are, byte for byte:

- **A link**: `<base64url(project key)>` after the `#` of section 6, 43 characters. From the F2b
  floor a writer appends `.` and `min` in plain decimal (15.5.2), `.` being outside the `b64url`
  alphabet; a reader from F2a takes `min` 1 when there is none, and refuses a link whose suffix is not
  such a number. Builds before F2a refuse a link with the suffix, and no writer sends one before the
  floor admits only readers of it.
- **The escrow wrap** (7.1), `serde_json` of `KeyWrap`, keys in the order of the struct (`use`,
  `project`, `account`, `epoch`, `key`), an absent one omitted, no whitespace, unpadded (`wrap_key`
  in [`crypto.rs`](packages/ui/src/crypto.rs)): `{"use":"escrow","project":"<uuid>","key":"<b64url>"}`
  up to the F2a floor; `{"use":"escrow","project":"<uuid>","epoch":<n>,"key":"<b64url>"}` from it;
  and from the F2b floor `"min":<n>` after `key`. As a v2 pair in the `escrow` slot its AAD binds the
  project id and the epoch. The built reader (`open_wrap`) checks `use` and `project` only, decodes
  `key` to 32 bytes, refuses a key named twice (`serde`'s derive does) and ignores a key it does not
  know. A reader from F2a also requires `account` absent and `epoch`, when present, an integer from 0
  to 2^31 - 1 (`KeyWrap` holds an `i32` and parses a negative one; this rule refuses it), and in v2
  `project` and `epoch` present and equal to the AAD's. A v1 wrap without `epoch` is a candidate only
  for an empty slot (7.2).
- **The rotation box plaintext** (8.6, 15.10.4),
  `{"use":"rotate","project":"<uuid>","to":"<recipient>","key_epoch":<m>,"key":"<b64 of K_m>"}`,
  `serde_json` of `BoxedKey` in [`rotation.rs`](packages/ui/src/rotation.rs), the key in `b64` with
  padding, the exception of section 4; from the F2b floor `to` may be `device:<id>` (15.10.4) and a
  writer appends `"min":<n>` after `key`.
- **The invitation plaintext** of 15.2.

### 15.4 Revision

`rev` is present in the slots whose `rev` column in 15.2 says yes: `project`, `participant`,
`expense`, `rule`, `claim-label`, `payment-copy`, `badge-copy`, `member-key`, `preferences`,
`payment-methods`, `friend-pins`, `recovery-record` and `device-list`, the blobs whose content can
change. It is absent from `history`, `escrow`,
`account-sk`, `account-kem`, `identity-key`, `display-name`, `friend-label`, `amk` and
`amk-recovery`, which are written once and replaced only under a new key or new ids, from the
keyring pages and gap fills, which 15.10 orders, and from `roster-sealed`, which its entry orders.
`sig` takes the `rev` of the blob it signs.

It is a 64-bit integer from 1 to 2^63 - 1, **in clear** on the row, bound in the AAD as `u64_be`,
and on the wire a JSON integer. A v2 write names `expected_rev`, the stored `rev` it read and built
on, and carries its own `rev`. The server applies it only if `expected_rev` equals the stored `rev`
and stored < `rev` <= stored + 2^16, and stores that `rev`; otherwise it changes nothing. A stale
`expected_rev` gets 409 `STALE_REV` (15.9.3); a `rev` outside the range with a current
`expected_rev` gets 400 `INVALID_PAYLOAD`. A creation names no `expected_rev` and carries `rev` 1,
any other value refused the same way; a rule created in v2 also starts at 1, where a v1 rule starts
its `version` at 0 (15.9.3). An honest writer writes stored + 1; the jump exists only for the exact
re-upload and the superseding edit after a lost write (the F2a plan, §3.2 and §3.4), and
freezing a row at the top would take 2^47 writes. A payment-method copy carries the new `rev` of
the account's `payment-methods` blob written in the same request, which the server checks instead;
account blobs, which keep `expected_iv` under v1, name `expected_rev` in v2.

**What a device keeps.** For each (project, slot, ids) it has opened, the highest `rev` and the
version hash (15.4.1) of the version at it; for each account blob, the same per account. A served
version at a lower `rev` is unreadable (5.5): a rollback. At an equal `rev`, the same version hash
is the same version, and another is a fork: the served version is unreadable, the device keeps the
version it pinned if it has it, and shows the fork. A higher `rev` is accepted whatever its parent.
A slot without `rev` pins its version hash per ids, and another hash there is a fork. The pins go
with the project, as those of 15.10.3, and with the account's local data.

**Which hash a pin holds** (decided by the owner on 2026-12-13, backlog 37.43 (c)). A pin is of a v2
version: a v1 version is never pinned, its `rev` bound by nothing (15.9.3), and its hash of M_u
(15.4.1) serves only its manifest entry (15.8.2). A version of a slot of 15.4.1 pins the hash of its
signed M; every blob of the account, with `rev` or without, pins
`HMAC-SHA256(k_pin, version_hash)` over its M_u (15.4.1), never the bare hash. A blob goes from
unsigned to signed only by its conversion from v1 (15.5 step 3), which writes it at stored `rev` + 1,
or at 1 for a slot with no v1 `rev`, with `parent` zero, so no `rev` of a row ever has two hashes:
the device, which held no pin for the v1 version, takes the converted version as its first pin of
the blob. An account blob is never signed and keeps its keyed pin. A compromise rotation's reseal
keeps every M_u (15.4.1), so a carried-over pin still matches the resealed blob at its `rev`: the
device checks it under the older master key's `k_pin`, kept for that until every pin is carried,
and writes it again under the new key's. `roster-sealed`, `keyring` and `keyring-fill`, the
project-key slots with no `sig` pair, pin the bare version hash of their M_u, on every device alike,
a link-only device included, which holds no master key (decided by the owner on 2026-12-13, backlog
0.146 (a), after an industry benchmark of that day, in docs/research/reviews/, not in this mirror):
a sealed part opens with 32 random bytes of `salt` (15.8.3), a gap fill holds a 32-byte key and a
keyring page the keys of earlier epochs (15.10.2, 15.10.4), so no plaintext of the three is a
dictionary target; a page that lists gap markers only holds nothing the server does not store in
clear beside it, and the server already holds `sealed`, a bare hash of the same sealed part. Git,
TUF, CT and Apple's CKKS manifest name such content by a bare hash; `k_pin` answers the low-entropy
blobs of the account (a display name, a friend label) and keeps them.

**Account blobs across master keys** (decided by the owner on 2026-12-11, backlog 0.129 (a)). The
pins of account blobs are kept per account and master key. A reset writes its blobs at `rev` 1 under
its new master key, whose pins start empty; a compromise rotation reseals every blob at its `rev`,
and a device that follows it carries the old key's pins to the new one. A device keeps the pins of
every master key it has held, not only the current one, so an undone reset that brings back the
older blobs at their `rev` is still checked against that key's pins, and a rollback of them refused.
Analogue: TUF drops its version pins when the keys rotate (specification §5.3, step 11), and an MLS
group made by ReInit starts again at epoch 1 (RFC 9420 §11.2); keeping the older pins also catches a
rollback after an undo, which TUF's deletion would not.

A server can still serve a lower `rev` to a device that never saw the higher one (15.7), or accept
two writes at one `rev` and serve each to different devices, which each device sees as a fork once
it sees both.

What a v1 write does with `rev` from 3.4.1, and the refusal a stale write gets, are frozen in
15.9.3. A v1 key change moves the `rev` of the rows whose content it rewrites, never for `kep` alone
(15.10.6). A v2 reseal moves the epoch in the AAD and never `rev`, so every signature holds; a
removed participant's row is then a signed edit like any other.

#### 15.4.1 The signature pair

From the F2b floor every write of a blob in `project`, `participant`, `expense`, `rule`, `history`,
`claim-label`, `payment-copy`, `badge-copy` or `member-key` carries, in the same request, a second
pair in the `sig` slot, sealed under the same key at the same epoch, whose AAD names the signed
blob's slot, ids and `rev`. No such blob has an unsigned v2 form: a v2 blob served without its `sig`
pair, or with one that fails below, is unreadable. The `sig` pair is unpadded (stored in `sig_ct`,
`sig_iv` next to the blob), its size varying only with `ext` (15.6), and its plaintext is:

```
sig_plain = u8(kind) || field(author) || field(signer) || field(u64_be(seq)) || field(parent)
            || field(roster_head) || field(ext) || field(signature)
kind      = 1 (a write, context row) | 2 (a row converted from v1, context convert)
```

and the signed message, which the reader rebuilds from the blob and `sig_plain`:

```
M = field(label) || field(project id) || field(slot) || field(id_1) || ... || field(id_n)
    || field(u64_be(rev)) || field(payload) || field(author) || field(signer) || field(u64_be(seq))
    || field(parent) || field(roster_head) || field(ext)
label        = "counted/v2/row" (kind 1) | "counted/v2/convert" (kind 2)
version_hash = SHA-256("counted/v2/version-hash" || field(M))
signature    = the composite signature of 15.11 over M, context `row` (kind 1) or `convert` (kind 2)
```

- `slot` and the ids are those of the signed blob's AAD (15.2), `field(u64_be(rev))` present exactly
  when its slot has `rev`. The project id and the ids bind the row; the key epoch and the commitment
  are left out, so a reseal under another key keeps M, and with it the signature and every chain.
- `payload` is the signed blob's plaintext exactly as sealed, padding included.
- `author` is the writer's `member_ref`; `signer` names the device key that signs, as
  `SHA-256(field("counted/v2/signer") || field(public key))`, 32 bytes for every kind of member and
  needing no device id; roster entries name their signer the same way (decided by the owner on
  2026-12-09, backlog 0.25).
- `seq` is the author sequence: one more than the writes this device key has had accepted in the
  project, so a retry takes a refused write's number again. It lives only on the authoring device; a
  reinstall draws a new device seed and with it a new key (15.11). It is signed, and no reader checks
  it until signed roster heads give a complete log (decided by the owner on 2026-12-09, backlog 0.26).
- `parent` is the version hash of the version the write replaces, the one at `expected_rev`, or 32
  zero bytes for a creation and for the first v2 version of a row that was v1.
- `roster_head` is the `roster_hash` (15.10.4) of the newest roster entry the writer had verified.
- **Kind 2** is the converter's signature of 15.5 step 3: `author` is the converting member, the v1
  author stays in the payload as an unverified claim, `parent` is zero, and readers show the row as
  converted by that member. A reader accepts kind 2 only for a version whose `parent` is zero.

**A version with no `sig` pair** (decided by the owner on 2026-12-13, backlog 0.144 (a) and 37.43
(c), after an industry benchmark of that day, in docs/research/reviews/, not in this mirror): a blob
of the account, a version of a project-key slot this section does not sign, or a v1 version not
yet converted. Its version hash is over its unsigned message:

```
M_u          = field("counted/v2/blob") || field(scope id) || field(slot) || field(id_1) || ...
               || field(id_n) || field(u64_be(rev)) || field(payload)
version_hash = SHA-256("counted/v2/version-hash" || field(M_u))
k_pin        = HKDF-SHA256(salt = none, ikm = master key, info = "counted/v2/version-pin", L = 32)
```

- `scope id` is the project id for a slot under a project key, the account id for every other slot.
  `slot` and the ids are those of the blob's AAD (15.2), `field(u64_be(rev))` present exactly when
  its slot has `rev`, as in M. A v1 version takes the slot and ids of its v2 form and the `rev` the
  server stores for it (15.9.3), a rule's `version`, from 0, included.
- `payload` is the plaintext exactly as sealed, padding included; a v1 payload keeps its `eid`,
  `slot` and `kep` (15.9.2).
- The key epoch and the commitment are left out, as in M, so a reseal at the same `rev` keeps the
  hash: a compromise rotation's reseal of the account's blobs (15.4) is the same version, not a fork.
  A v1 key change that writes `kep` inside a v1 payload (15.10.6) changes it, and its commit lists
  every entry again (15.8.2).
- The label `counted/v2/blob` keeps M_u apart from M (`counted/v2/row`, `counted/v2/convert`), so no
  unsigned message hashes as a signed one, and `sig` has none: it rests with its blob.

So each version has one hash: a v2 version of a slot above has M's, having no unsigned v2 form; any
other version M_u's. `parent` never names an M_u hash, being zero for a converted row's first v2
version. Where a version hash rests it is keyed: in a manifest entry under `k_manifest` (15.8.2), in
a device's pins of the account's blobs as `HMAC-SHA256(k_pin, version_hash)` (15.4), so local data
holds no hash that a guessed display name or friend label can be tested against. The one exception
is a device's pin of `roster-sealed`, `keyring` or `keyring-fill`, bare on every device, since each
plaintext carries 32 random bytes or more (15.4, backlog 0.146 (a)).

**Reader.** The `sig` pair passes 15.1 under its AAD; `sig_plain` parses with `kind` 1 or 2 and a
`signature` of 3,373 bytes; the signature verifies under the signer's key with the context of its
kind; that key's certificate counts (15.10.4) in the roster as it stood at `roster_head`, an entry
the device has verified or fetches and verifies, and names the account of `author` (for a link-only
device, its member entry names that device); no format entry at or before `roster_head` has a `min`
above the format the row is written in (15.5.1). Any failure makes the blob unreadable. Then the
`rev` and version-hash pins above apply.

`sig_plain` is parsed by the rules of the notation, every field length-prefixed, and a byte after
`signature` refuses it (decided by the owner on 2026-12-09, backlog 37.25).

**A signer revoked or replaced later** (decided by the owner on 2026-12-09, backlog 37.22). The
writer picks its own `roster_head`, so a device revoked by a compromise revocation, or certified by
an identity key a revocation replaced, could still sign by naming an older head. A reader therefore
also checks the signer's certificate in its own verified roster, up to its pinned head. A version
whose signer's certificate a verified revocation revoked or replaced, and a kind 2 read by a device
whose verified roster holds a counting `format {2}`, counts only through the **manifest anchor**: it
is verified if a manifest the device accepts (15.8.2), MACed under the key of an epoch whose
rotation entry sits at or after that revocation in the roster, lists its version hash; for a kind 2,
any manifest the device accepts, which is always at its current epoch. A kind 2 is judged by the
reader's roster and not by the `roster_head` it names (decided by the owner on 2026-12-13, backlog
37.51 (b)), so a writer cannot leave the anchor by naming a head before the format entry, as the
signer above is checked in the reader's roster and PKIX validates at the verifier's time (RFC 5280
§6.1.1); an honest conversion made before the format entry then counts once a manifest lists it,
which on a device with a manifest pin it does at once, its rows compared with their entries
(15.8.2). The compromise commit writes the manifest again
under the new key (15.8.2), so every version the victim's devices held at the commit stays verified,
on every device that reads that manifest, with nothing shown. Any other such version is
**unverified** on every device: shown with a small mark, left out of every balance, never merged onto
and never shown as its named author's. The account whose certificate was revoked gets one sheet,
"Yours?", listing them: "Keep" signs the version again as an ordinary write by one of its current
devices, which then counts; "Discard" brings the row back to its last honest version, the latest
before it that verifies, written again under the account's own signature, or deletes the row
(15.9.4) when it never had one (decided by the owner on 2026-12-09, backlog 0.40). Members then see
the right amounts and one neutral history line; the list shows no tombstone. A writer's `roster_head` that is neither on nor ahead of the reader's
verified chain is also evidence of a fork (backlog 25.16, open).

### 15.5 Rollout

1. Clients that read v1 and v2 and write v1 ship (F2a), and the minimum client version the server
   accepts is raised to them. From the F2a floor they write the keyring pages of 15.10.2 as v2, and
   no other v2 pair (15.10.1).
2. Clients from a later version (F2b) write v2 unconditionally: every creation and every edit of a
   blob of 15.4.1 is a v2 pair with its `sig` pair, and no F2b build authors v1. No server switch,
   which would reopen the downgrade of section 7.3. Step 2 starts only once the minimum version is a
   step-1 build. A key change reseals each pair in its own format: a v1 pair as v1, byte for byte but
   for `kep` (15.10.6), a v2 pair as v2 at the new epoch with its signature intact.
3. An F2b build converts once the server reports the F2b floor; F2c, the first release cut after
   that floor, converts unconditionally, so a server that withholds the report delays conversion by
   one release and no more. A project is converted by a member's device in batches (conversion is
   capped per request today), each a compare-and-swap on `data_version`: every v1 row is written
   again as v2 at stored `rev` + 1, its payload re-encoded as v2 (15.2), the project row last, then
   the project's format entry `format {2}` (15.5.1) in the roster, in the last request. Each
   converted row is signed by the device of the converting member under the context
   `counted/convert` (15.11), the signed message naming the converter and keeping the v1 author
   field as an unverified claim: readers show the row as converted by that member, never as signed by
   its v1 author, and its next edit is an ordinary signed write (decided by the owner on 2026-12-08;
   15.4.1 kind 2). From the first v2 row of a project the server refuses every v1 write to it with
   409 `FORMAT_NEWER` (it sees the marker). Account blobs are re-encrypted as v2 at login,
   `preferences` last, then the account's format entry `format {2}` is written (15.5.1);
   `amk-recovery` waits for its key (15.2.1, backlog 0.132). The
   `converted` flag and the account flag of earlier drafts are gone: the format entries replace both.
4. A device that has verified a format entry with `min` 2 for a project, or for its account, pins it
   and refuses v1 there from then on: a v1 pair served in that project, or among that account's
   blobs but `amk-recovery`, which has its own slot pin (15.2.1), is unreadable (15.1 step 1). A
   `min` in a key it adopts (a box, an invitation, an escrow
   wrap or a link, 15.3) pins the project at that format from first sight. A pin never goes down.

**Slots with no v1 `rev`** (decided by the owner on 2026-12-09, backlog 37.24): a rule per slot.
Step 3's "stored `rev` + 1" holds for the slots that have a v1 `rev`; for `claim-label`,
`payment-copy`, `badge-copy`, `member-key`, `preferences` and `payment-methods`, which have none
(15.9.3), a conversion writes `rev` 1, as a creation. An account-owned blob is converted only by its
owner's device, at login (step 3): a converter never writes another account's `payment-methods`
blob. A converted row with no entity id gets one the converter draws, and the server takes a clear
id on an existing row only in a conversion write and in the request that writes the project's first
manifest (15.8.2, backlog 0.147 (a)). The table of slots, with who converts each, is in
15.2.1.

#### 15.5.1 Format entries

**The project's format entry** is a roster entry of kind `format` (15.8.3), signed under the context
`roster` like every entry of the roster's chain: its kind's fields are `field(signer)` then
`field(u16_be(min))`, as in 15.8.3 (review 2026-12-09). Format 1 is
v1 and format 2 is v2. The server and every device refuse an entry whose `min` is not exactly one
above the `min` of the counting format entry before it in the roster, 2 for the first (409
`ENTRY_MISMATCH` at the server), and one whose signer is not an admin of the roster as it stood at
that entry; in a roster with no admin at that position any member's is accepted. A format entry
stops counting once a verified revocation revokes its signer's certificate, unless an admin whose
certificate no revocation revoked signs the same `min` again (decided by the owner on 2026-12-09):
a password thief who signs a format entry cannot make a project read-only for good. A signed write is
invalid if its format is below the `min` of a counting format entry at or before its `roster_head`
(15.4.1). A device that verifies a `min` above the highest format it
reads shows the project read-only, with "update the app".

**The account's format entry** is the one structure the context `format` signs, by the account's
identity key (15.8.1). It sits on the account, outside every roster:

```
F = field("counted/v2/account-format") || field(account id) || field(u16_be(min)) || field(ext)
```

The server stores `F` and its signature with the account, in clear, and serves them with it. A
compromise rotation signs the newest one again under the new account identity key, in its commit. A device
verifies it under the account's current identity key, refuses a `min` below the one it pinned, and
pins the highest; a `min` above what it reads makes the account's blobs read-only, with "update the
app". The server refuses an `F` whose signature does not verify (400 `SIGNATURE_INVALID`) or whose
`min` is below the stored one (409 `ENTRY_MISMATCH`).

**`min` elsewhere.** The rotation box, the invitation, the escrow wrap (15.3) and a link carry the
project's `min` from the F2b floor: in JSON as `"min":<n>` after `key`, in a link as the `.<n>`
suffix (15.3). Absent, it is 1; not an integer from 1 to 65,535 in the plain form, the candidate is
refused.

#### 15.5.2 The extension map

Every signed message ends with `field(ext)`, and a v2 JSON plaintext that lists `ext` may carry it as
its last key. Binary form:

```
ext   = entry || entry || ...                                     // nothing when empty
entry = u16_be(type) || u8(flags) || field(value)
flags = 0 | 1 | 2                                                  // 1: critical; 2: must understand to read
```

entries in strictly ascending `type`, from 1. JSON form, the key absent when the map is empty:

```
"ext":[{"type":<t>,"flags":<0|1|2>,"value":"<b64url>"},...]
```

keys in this order, entries in strictly ascending `type`, at least one, `value` possibly empty. No
type is defined yet. A reader refuses the structure as malformed for an entry out of order or
repeated, a `type` of 0, `flags` above 2, a truncated entry, or a JSON form that breaks these rules.
An unknown entry with flags 0 is skipped. One with flags 1, critical, makes read-only the unit that
carries it, with "update the app": inside a group of a row payload (15.2.1), or inside an object of
that group (backlog 37.44 (c)), that group of that row, the rest of the row and the project
editable; in a row payload's top-level `ext`, the whole row, the project editable; anywhere else
the project (for an account's structure, the account's blobs).
One with flags 2, must understand to read, hides that unit from the reader, with "update the app"
and not as tampering: inside a row's group, that group of that row, and a row whose `money` group is
hidden counts in no balance; in a row payload's top-level `ext`, the whole row, which counts in no
balance; anywhere else the structure that carries it is unreadable (decided by the owner on
2026-12-11, backlog 0.131 (b) for a group, 37.41 (b) for a row's top-level `ext`); in a manifest's
`ext`, the manifest is not accepted, its flags read only once its MAC and pin hold (15.8.2, decided
by the owner on 2026-12-13, backlog 37.48 (a)). Flags 1 keeps X.509's scope,
the object that carries the extension and no other (RFC 5280 §4.2); flags 2 is the meaning
critical has there and in JOSE (RFC 7515 §4.1.11), COSE (RFC 9052 §3.1) and MLS (RFC 9420 §13.4), so
that an entry that changes what an amount means never reaches an old device's balances. After the
freeze of step 1b, only additive types under this map may appear.

### 15.6 What the server newly learns

- The entity ids: random, one per row, linking nothing the row id does not.
- `rev` per row, and from v2 on claim labels, payment-method and badge copies, member-key entries,
  preferences and payment methods: how many times each was written, which it already observes as
  requests; a jump in `rev` shows a row re-uploaded or superseded after a lost write.
- The marker and `fmt`: which rows, and which accounts' blobs, are converted.
- The key epoch in front of every project-key pair (15.10.8).
- The `sig` pairs: one per signed blob, sealed. Each tells that the blob is signed; its size varies
  only with `ext`, empty until an extension type is defined, so it tells the length of a future
  extension and nothing of who signed it (backlog 37.25).
- The format entries: the project's `min` among the roster's clear fields, with its signer and its
  time (15.10.8); the account's `min`, signed, and when it moved.
- Account ids drawn by the client (15.8): random, as project ids are; and the ids of deleted
  accounts, kept for good so that none is registered again, which link nothing once every row that
  named them is gone. Friend request ids drawn by the client: random.
- The identity key: one sealed wrap per account, written again at each compromise rotation; from
  the F2a floor the account's identity public key, 1,984 bytes, in clear on the account (15.8.1),
  which the server needs to verify the account's format entry and box-key records, links nothing
  beyond that account, and changes at each compromise rotation (review 2026-12-09); and, from the
  F2b floor, a different project identity key per project, derived from the master key, in the clear
  device certificates and member entries of that project, which links none of its projects; the
  account identity key that certifies each of them sits only in the sealed part of member entries
  (15.8.1, 15.10.8, backlog 25.12).
- From the F2b floor, in each member entry of an account member, a commitment to the account's
  recovery signing key that differs per project, so it links none of them, and the key itself only
  in a revocation (15.8.4).
- Signatures: none on a row in clear, since the `sig` pair is encrypted; from the F2b floor each
  device's public signing key in the roster entries of each project, a different key per project,
  so it links none of that device's projects (15.11, 15.10.8).
- `min` in boxes, invitations and escrow wraps is sealed, and in a link it sits in the fragment,
  never sent.
- The manifest (15.8.2): per entry, for the eight slots it lists, its slot, ids, `rev` and `fmt`,
  which the rows already tell, and a MAC of each version hash under a key the server does not
  hold, so it learns no hash it can test against a guessed payload; the stored list's size follows
  the number of live rows. Its `root` and `count` follow from entries the server already holds,
  so they tell it nothing new; a write sends only the entries of the rows it writes, which the
  server sees written; a read asks for the
  whole list or the delta since the device's pinned `mepoch`, never single entries, so the server
  learns nothing of which rows a device keeps. A web writer, which keeps no list, first asks for a
  `path` or an `absent` for each key of the write it is about to send (15.8.2), so the server learns
  which rows that device is about to write before it writes them: the keys of a write the device
  then cancels or never sends included, and the keys of rows it has not created yet, which the
  server ties to their new ids once the creation arrives. A key is the hash of a slot and ids,
  which a sent write carries in clear anyway; what is new is the earlier time, and the writes that
  never land.
- The payload shapes (15.2.1): a tombstone keeps a deleted row's last pair for good, sealed and padded
  as a small row, where the server already sees the delete. From the build of backlog 0.71 the
  recovery record, one sealed pair per account with its `rev` and write times (backlog 0.105), the two
  verifier hashes served to the account, which the server derives from columns it holds; from that
  of 0.70 the recovery wrap served to the account's own session, which it holds. From backlog 25.17 S3 the
  own-device list, one sealed pair per account, whose length follows how many devices and
  certificates the account has. A reset request's identity wrap, recovery record and device list are
  sealed; its identity public key is the one 15.8.1 already puts in clear. The claim tag, its
  provenance state and the secret's hash are in clear before v2, with their rows of backlog 25.18;
  from the F2b floor a removal's rotation entry also carries that hash, which ties the new secret's
  hash to the removal the server already sees committed in the same request (backlog 25.47).

Each new plaintext column gets its row in the list of what the server sees before it ships.

Participant and rule entity ids are unique per project from v2 (decided by the owner on 2026-12-09,
backlog 0.32): the AAD binds the project, a rule gets an entity column apart from its row id, and
whoever knows an id no longer learns whether its row is stored by naming it in a project of their
own. The uniqueness of 15.9.1 across the whole table holds for the ids 3.4.x writes until v2.

### 15.7 What v2 does not fix

- **Deletion and withholding.** Leaving a row out stays undetectable without the manifest (15.8.2),
  and then only for a device that has seen a later manifest, until signed roster heads replace it.
  Such a device, served a manifest or list it refuses or none at all, shows a server fault and
  never reads the rows as a project without a manifest (15.8.2). A server that freezes a project
  at exactly the state a device pinned, the manifest it pinned and the rows that match its entries,
  is undetectable to that device until a signed log head exists (14.6). A key holder colluding with
  the server can raise a device's pinned `mepoch` within the current epoch, so that the device
  refuses the honest manifests as a server fault until the next key change.
- **The membership row's blobs** (decided by the owner on 2026-12-13, backlog 0.143 (d), then 0.145
  (b)). In v2 `claim-label`, `payment-copy` and `badge-copy` are listed rows the project keeps (15.2,
  15.8.2), so a device that holds a manifest pin sees one withheld or rolled back. What stays: a
  reset or an account deletion leaves the account's three readable, to the members who could read
  them before, until the next key change's commit tombstones them, where under v1 they go at once;
  the roster has no leave entry, so the key changer learns who is gone from the server, and a server
  that names a current member has that member's blobs tombstoned (backlog 0.151); and a device with
  no manifest pin is as 15.4 leaves it, an older signed copy or none.
- **Rollback on first sight.** The `rev` rule protects only a device that has already seen the newer
  revision. A fresh device, or one whose store was cleared, accepts any revision.
- **The format entry is first sight.** A server that keeps serving a project's last v1 rows, and
  withholds its format entry, from a device that has never pinned it leaves that device reading v1;
  a `min` in the key the device adopted closes this for it (15.5 step 4). The same holds for an
  account's format entry.
- **Members.** A key holder can still write any slot. From the F2b floor it writes under its own
  signature only: a row it writes is never shown as another member's (15.4.1).
- **Signers revoked later** (15.4.1). A version by a certificate a revocation later revoked counts
  only through a manifest written at or after the revocation; one that no such manifest lists stays
  unverified, out of balances, until its author keeps or discards it. A server that withholds the
  revocation from a device delays this for that device (15.10.9).

### 15.8 Questions answered

Answered from the decisions of 2026-11-04 and the review that followed (the roadmap's wave 2), and
from those of 2026-12-08, the invitation combiner frozen as built, argued and not proven (below).
Apart from the hybrid invitation and the held-key rule, both built ahead of v2, none of it is
built. The bytes of the identity keys, the manifest, the roster entries and the recovery signing key
follow the list.

- **Manifest: adopted, then superseded.** Each project gets a manifest listing every live entity id
  with its `rev`, MACed under a key derived from K by HKDF with its own label, so the key that
  seals rows never MACs. It carries a monotonic epoch that each device pins per project. It covers
  deletion and withholding (15.7) for a device that has seen a later manifest; a fresh device
  accepts the first one it is served. Every key holder can compute the MAC, so it stops the
  server, not a member. Signed roster heads replace it once rows are signed. Every key change of
  15.10, whatever its kind (a switch, a repair, a self-heal or a removal), writes the
  manifest again in its own commit, MACed under the key derived from K_m, its epoch one above;
  a device that holds K_m accepts no manifest MACed under an older key's derivation, so a removed
  member cannot forge one between the key change and the next write (decided by the owner on
  2026-12-08).
- **Key commitment: adopted.** `commit = SHA-256("counted/v2/commit" || K || nonce)` is stored in
  each v2 pair and checked before decrypting, so "opens under K" means "was written under K"
  (14.2). It commits to the key only (CMT-1), not to the context: the slot and ids are bound by the
  AAD (15.2). It is left out of the signed message, so a rotation's byte-for-byte reseal keeps
  every signature.
- **Client-drawn project ids: required.** A signature must bind its project, or a member of two
  projects could reseal a signed row from one into the other; the AAD binds the project id too.
- **Client-drawn account ids: decided by the owner on 2026-12-08.** The client draws its account
  id at registration, a random UUID v4 as for project ids (15.9.1), so the wraps that bind it
  (15.2) are sealed once, before registration, and never again for the id. The server refuses an
  id that is taken or that a deleted account held, as 15.9.1 refuses a project id, so whoever kept a
  deleted account's wraps cannot register its id again. Authorship is still proven by the device
  key the account identity key certifies, not by the id. Server-drawn ids, with the wraps sealed
  again right after registration, were the other option.
- **Invitation construction: frozen as built since 3.2.10 (decided by the owner on 2026-12-08,
  argument written the same day).** The hybrid box of 9.1 is built: the box of 8.6 with the
  sender's static X25519 share as a third combiner input and `pk_s` in the info, the typed
  plaintext of 15.2, opened only with a friend's pinned key. The symbolic model (ProVerif, which
  treats the KDF as a hash) cannot settle the combiner, so a written argument from the
  KEM-combiner literature was the condition for freezing it (backlog 0.23), and it holds,
  **argued, not proven** (docs/research/invitation-combiner.md, not in this mirror). Every
  ciphertext and key is bound (`E` raw, `SHA-256(c)`, `pk_s`, `pk_r`, `SHA-256(ek_r)`), so the box
  does not rely on ML-KEM's own ciphertext binding. That is the shape of the generic
  "UniversalCombiner" of draft-irtf-cfrg-hybrid-kems, not X-Wing's. Under that argument the box is
  IND-CCA, even against an adversary who holds `sk_s`, if ML-KEM-768 is IND-CCA (GHP18's split-key
  argument) or gap Diffie-Hellman holds on X25519 (the DHKEM Auth argument of HPKE). The argument
  models HKDF-SHA256 as a random oracle, a quantum one for the post-quantum case. `pk_s` in the
  info rather than the ikm, and the order `ss_k || ss_e || ss_s`, make no difference in that
  model. They match HPKE's `kem_context` and the ML-KEM-first order of X-Wing and X25519MLKEM768.
  The steps not proven are left to the external review; a reviewer who finds one fails is asked to
  say so (section 18). Sender authentication
  stays classical until invitations are signed, and a compromised recipient X25519 key can forge a
  box from any sender (key-compromise impersonation). It does nothing for the classical boxes
  already stored (3.1): only a rotation of those projects closes that.
- **An unproven held key: answered (2026-11-06).** A held key the device has never seen open the
  project is kept, cached row or not, and replaced only when the user confirms the new key
  (15.3, section 6). That closes the silent case of 9.1, and a wrong link stays correctable at the
  cost of one question.

#### 15.8.1 The identity keys

An account has one **account identity key**, a composite key of 15.11 whose 32-byte seed one of its
devices draws at random from the F2a build, and from the F2b floor one **project identity key** per
project it belongs to (decided by the owner on 2026-12-09, before the freeze, backlog 25.12),
derived from the master key as box keys are (15.10.4):

```
seed_P = HKDF-SHA256(ikm = master key, salt = "counted/v2/project-identity", info = field(project id), L = 32)
```

The project identity key certifies the account's device keys in that project, one per device
(15.11), and signs its member entries and box-key records there; it is in clear in the roster
(15.10.4). The account identity key certifies each project identity key inside the sealed part of the
account's member entries (15.8.3), signs the account's encryption keys and format entry, and is what
the friend code covers (9.2); it signs nothing that sits in clear in a roster. Both change with the
master key: a compromise rotation replaces them (15.10.4, 15.10.5), and so does a completed reset
(7.5).

**The wrap.** The account identity key's seed is sealed under the master key in the `identity-key`
slot (15.2) as a v2 pair from the F2a build: the slot is among those an F2a client writes as v2 and
never as v1 (decided by the owner on 2026-12-09, backlog 37.23), so no reader meets a v1 form of it
and nothing converts it. AAD `field("counted/v2/identity-key") || field(account id)`, its plaintext
`serde_json` of `KeyWrap` ([`crypto.rs`](packages/ui/src/crypto.rs)) with `use` `identity`:
`{"use":"identity","account":"<uuid>","key":"<b64url of the seed>"}`, unpadded. It names no epoch
(decided by the owner on 2026-12-09, backlog 0.27): a password change rewrites only `amk_wrap` (7.5)
and leaves the wrap as it is, and a compromise rotation replaces the master key, under which the old
wrap no longer opens. Its reader is the strict one of the notation, not `open_wrap`'s (review
2026-12-09): the bytes are exactly the writer's form, `use`, `account`, `key` in that order, the UUID
in lower case, `key` canonical `b64url` of 43 characters; `project`, `epoch`, any other key, a key
named twice or a `null` refuse it. A reader takes the seed only if it parses so and gives the
identity public key the server serves for the account. **A wrap that is missing or does not open is
a server fault** (review 2026-12-09): the device retries at each sync and never makes a new identity
key while the account or a roster binds one; it makes one only when no identity public key is stored
for the account. A mobile device also keeps the seed in its sealed store. The server stores the wrap
and the account identity public key, 1,984 bytes, on the account, in clear, from its first write, and
replaces both in the commit of a compromise rotation or a reset.

**The project identity certificate**, the one structure the context `project-identity` signs, sits
in the sealed part of each member entry of an account member (15.8.3):

```
pcert     = field("counted/v2/project-identity-cert") || field(project id) || field(account id)
            || field(project identity public key) || field(account identity public key) || field(ext)
pcert_sig = the composite signature over pcert by the account identity key, context project-identity
```

A device accepts a member entry's project identity key as the account's only if the sealed part
opens, `pcert` parses and names the entry's project, account and key, and `pcert_sig` verifies under
the account identity key it pinned for that account (9.2), or, on first sight, the one the server
serves for it. A device that holds no key of the entry's epoch reads the entry's clear fields as the
rest of a walk across a gap (15.10.4), and checks the certificate once it holds the key.

**The device certificate**, the one structure the context `identity` signs:

```
cert      = field("counted/v2/device-cert") || field(project id) || field(account id)
            || field(device public key) || field(project identity public key) || field(ext)
cert_sig  = the composite signature over cert by the project identity key, context identity
cert_hash = SHA-256("counted/v2/device-cert-hash" || field(cert))
```

Both keys are 1,984 bytes in the encoding of 15.11. A certificate travels with its signature inside
the roster entries that carry it (`device` and `genesis`, 15.8.3), and any copy of it kept
elsewhere is the same two byte strings. A reader accepts it only if it parses, both keys parse
(`VerifyingKey::from_bytes` in [`composite_sig.rs`](packages/shared/src/composite_sig.rs)), the
project and the account are those of the entry and the roster it sits in, the project identity key
is the account's at that roster position (none of the revocations below it replaced it, 15.10.4),
and the signature verifies; otherwise the entry that carries it is invalid.

**The labels.** Of the frozen list of 15.11, `identity` signs device certificates and nothing else,
`project-identity` the certificate above, `account-keys` the account's encryption keys (9.2),
`format` the account's format entry (15.5.1), `recovery-state` the recovery record and
`device-list` the own-device list's certificate hashes (15.2.1). Every entry of a roster's chain is signed under
`roster`, the project's format entry, device entries and compromise revocations included, and so is
every box-key record (15.8.3), as the vectors of 16 pin; rows take `row` and `convert` (15.4.1), and
the notice of 15.10.4 `cannot-open`.

**First sight.** A device that has never seen an account takes the account identity key the server
serves; the friend code covers it from the F2a build (9.2, decided by the owner on 2026-12-09,
backlog 0.31), so a comparison catches a substitute.

#### 15.8.2 The manifest

What is decided, byte for byte:

```
k_manifest = HKDF-SHA256(salt = none, ikm = K_e, info = "counted/v2/manifest", L = 32)
manifest   = field("counted/v2/manifest") || field(project id) || field(u32_be(e))
             || field(u64_be(mepoch)) || field(u64_be(count)) || field(root) || field(ext)
mac        = HMAC-SHA256(k_manifest, manifest)                     // 32 bytes
```

`count` is the number of entries and `root` the 32-byte root of their tree, both below; the entries
themselves are not in the MACed bytes, the root commits to them.
`e` is the key epoch whose key `K_e` derives `k_manifest`, so the key that seals rows never MACs.
`mepoch` starts at 1 and moves by the counter rule of 15.4 (stored < new <= stored + 2^16, honest
writers stored + 1), the server checking it as it checks `rev`, with one counter per project for
its compare-and-swap whatever the epoch. Every key change of 15.10, whatever its kind, writes the
manifest again in its own commit at the new epoch m, MACed under the key derived from K_m, `mepoch`
one above. A device accepts a manifest only if `mac` verifies under the key derived from the key of
the epoch the device holds as current, `e` is that epoch, the project id is its own, it parses, and
the pair (`e`, `mepoch`) is not below the pair it pinned for the project, pairs compared
lexicographically, `e` first: within one epoch `mepoch` never goes down, and a manifest at a higher
verified epoch beats any `mepoch` pinned under an older one. Every client, the web included, pins
for each project the (`e`, `mepoch`, `mac`) of the highest manifest it accepted; at an equal pair a
manifest with another `mac` is a fork and is refused. The pair stops a poisoned pin (review
2026-12-11): a removed member who holds K_e could MAC a manifest at e with `mepoch` 2^63 - 1 while
the server withholds the rotation, and a pin on `mepoch` alone would then refuse the honest
manifest at m for good; under the pair, the first manifest at m that verifies replaces it. A
manifest whose `e` is above the epoch the device holds as current is neither accepted nor refused:
it waits until the device follows the key change (15.10.4), and is checked then. Any other
manifest is refused.

**A refused manifest** (review 2026-12-11). A device that holds no pin for the project and refuses
the manifest served, or is served none, treats the rows as 15.7 says for a project without a
manifest. Once it holds a pin, a manifest it refuses, a manifest the server does not serve with the
project's rows, and a list or delta it refuses (below) put the project in the server-fault state of
15.10.7 (A5): the device keeps its pin, the manifest it pinned and the rows it last checked against
that manifest's entries, writes nothing for the project, and shows every row it cannot check against
an accepted manifest flagged as unchecked, until the server serves a manifest it accepts with a list
that holds. A device with a pin never falls back to 15.7: the fallback would let a server hide a
chosen row from a device that pinned a later `mepoch` by serving it a refused list.

**A manifest a newer writer hid** (decided by the owner on 2026-12-13, backlog 37.48 (a)). The
manifest's `ext` is an extension map of 15.5.2. A device checks its form with the rest of the
manifest, but reads its flags only once every check above holds: it parses, the project is its
own, `e` is its current epoch, `mac` verifies, and the pair is neither below its pin nor a fork. Only
then does an unknown entry with flags 2 count: the manifest is not accepted, nothing is pinned, and
the device shows "update the app", in place of the server fault when it holds a pin. Its rows stay as
a refused manifest leaves them: as 15.7 says with no pin; with one, the state above (pins kept,
nothing written, rows unchecked flagged). Any other refusal stays a server fault on a pinned device.
The order makes "update the app" a key holder's word, since the server cannot forge `mac`, as JOSE
requires `crit` to be integrity protected (RFC 7515 §4.1.11); a removed member holding an older K_e
is refused at the epoch check first. X.509, JOSE `crit` and TUF refuse what they do not understand,
and Signal and TUF name that cause apart from tampering. An unknown entry with flags 1 makes the
project read-only once the manifest is accepted, as 15.5.2 says for "anywhere else"; flags 0 is
skipped. `check_manifest` and `on_refusal` in [`v2_manifest.rs`](packages/ui/src/v2_manifest.rs).

**Entries** (decided by the owner on 2026-12-09, backlog 0.28). The manifest travels in clear and is
written with every v2 write of a listed slot (below), in its request. There is one entry for every
live row of a listed slot, `history` rows included, and every tombstone:

```
entry = field(slot) || field(id_1) || ... || field(id_n) || field(u64_be(rev))
        || field(HMAC-SHA256(k_manifest, version_hash)) || field(u16_be(fmt))
```

`slot` is in ASCII and its ids are as many as the slot has (15.2): the server keeps checking counts,
ids and `rev`, and learns no version hash it could test against a guessed payload.
`version_hash` is that of 15.4.1 for the version the row holds: of its signed M for a v2 version,
of its M_u for a v1 version (`fmt` 1) not yet converted, so every listed row has one from the
project's first manifest on (decided by the owner on 2026-12-13, backlog 0.144 (a)). A v1 row's
entry carries the `rev` the server stores for it, a v1 rule's `version` from 0 (15.9.3).
`field(u64_be(rev))` is present exactly when the slot has `rev` (15.4), as in the AAD of 15.2 and in
M of 15.4.1: an entry of a slot without `rev`, such as `history`, has no such field and is never
given a `rev` of 1, its MACed version hash pinning its one version (decided by the owner on
2026-12-11, backlog 0.142 (a)). An entry never leaves the set: a delete writes the row's tombstone
in its own slot under its ids (15.2.1), so the row's entry changes in place and `count` only grows.

**A v1 row with no entity id** (decided by the owner on 2026-12-13, backlog 0.147 (a), after an
industry benchmark of that day, in docs/research/reviews/, not in this mirror). A `participant`,
`expense` or `history` row written by a client before 3.4.0 may have none (15.9.1), and an entry's
`key` needs one. The request that writes a project's first manifest also sets, on every row of a
listed slot that has none, an entity id its writer draws, sent in clear with the row's server id as
a conversion write sends it (15.5), and lists the row under that id; the payload is not rewritten.
The row stays unbound (R3 of 15.9.2), its id bound by its entry: M_u hashes the ids with the payload
(15.4.1), so a server that moves the id to another row is caught at the next comparison of rows
against entries (below). The later conversion keeps the id, which never changes (15.9.1). So every
listed row has an entry from the first manifest, as 0.144 (a) requires, without a first edit waiting
on a whole conversion. Git's SHA-256 transition names every existing object at once, on the side
that holds the data, and PEP 458 initialises every existing file in its first metadata; a server
backfill would break 15.9.1's rule that the server never sets an id on its own.

**Which slots are listed** (decided by the owner on 2026-12-13, backlog 0.143 (d), after an industry
benchmark of that day, in docs/research/reviews/, not in this mirror), with three slots moved and
listed by backlog 0.145 (b) the same day. Eight project-key slots, each one that no membership
change deletes, its row deleted, if ever, only by a tombstone in its own slot:

| Slot | Listed | Why |
| --- | --- | --- |
| `project` | yes, its `key` the hash of `field("project")` alone, the slot having no ids | one row per project, deleted only with the project |
| `participant` | yes | never deleted |
| `expense`, `rule` | yes | deleted only by their tombstone (15.2.1) |
| `history` | yes, with no `rev` field (backlog 0.142) | never edited or deleted |
| `claim-label`, `payment-copy`, `badge-copy` | yes, under their two ids; how an entry names the participant without telling the server which account claims it is open (backlog 0.152), and until it is decided `v2_manifest::LISTED` leaves them out, holding the other five | rows the project keeps, off the membership row (15.2, backlog 0.145 (b)); each ended only by its tombstone, written by its account at a leave, an unclaim or an unsharing, or in a key change's commit for a member removed or gone |
| `member-key` | no | on the membership row (`account_projects`), written again at each epoch; from the F2b floor the signed box-key records of 15.10.4 carry what a device trusts |
| `sig` | no | travels with its blob, bound to it through the version hash (15.4.1) |
| `roster-sealed` | no | the roster chain orders and binds it (15.8.3) |
| `keyring`, `keyring-fill` | no | the rotation entries and verifiers of 15.10 order them |

Slots under any key but a project key are in no manifest. A write of unlisted slots alone carries no
entry and no manifest and leaves the stored manifest as it is; a key change's commit writes the
manifest again whatever else it writes (above). A write of a claim label, a payment-method copy or a
badge copy is a write of a listed slot and carries its entry and the manifest; `PUT
/api/v1/auth/payment-methods`, which writes the account's copy in every project it holds, carries
the entries and a manifest with its `expected_mepoch` for each project it writes into, applied in
all of them or in none, a stale one answered as below (backlog 0.145 (b)). Since no listed row
leaves otherwise, `count` only grows and no delta ever has to carry a removal.
A whole list, as served, is the entries strictly ascending by `key` (below), the 32 bytes compared
as one unsigned big-endian integer, each entry once, which is the
order in which an in-order walk of the tree meets its leaves: a reader builds the tree from it in
one pass and finds two entries with one `key` as neighbours.

**The tree** (decided by the owner on 2026-12-11, backlog 0.138 (b), after an industry benchmark of
that day, in docs/research/reviews/, not in this mirror). The cost condition of 2026-12-09, that
before the freeze the whole list in every write be measured or an incremental form chosen, is
settled by this form: a MAC over the root of a hash tree of the entries, with only the changed
entries sent.

```
key(x)     = SHA-256(field(slot) || field(id_1) || ... || field(id_n))     // the first fields of entry x
leaf(x)    = SHA-256(0x00 || x)                                           // x: the entry's bytes above
node(l, r) = SHA-256(0x01 || l || r)
empty      = SHA-256("")    // e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855
T(S, d)    = empty                                  if S holds no entry
           = leaf(x)                                if S = {x}
           = node(T(S_0, d + 1), T(S_1, d + 1))     otherwise
root       = T(all entries, 0)
count      = the number of entries
```

S_b holds the entries of S whose `key` has bit d equal to b. Bit d of a 32-byte string is bit
7 - (d mod 8) of byte floor(d / 8), so bit 0 is the most significant bit of the first byte, and the
entries whose bit is 0 go left, as RFC 9162 §2.1.1 puts the first part of a list left. The tree is
a binary prefix tree on `key`, as the prefix trees of IETF keytrans and WhatsApp's AKD: a new id
lands anywhere among the others, so a tree over the sorted list, as RFC 9162's, would reshape at
each insert, while a prefix tree's shape follows only the set of keys and is the same however it
was built. A subtree that holds one entry is that entry's leaf, wherever it stands, so a leaf sits
one level below the bit where its key parts from its nearest neighbour's, about log2(count) + 1
levels deep; a subtree that holds none is `empty`, which is also the root of a project with no
entry, as RFC 9162 §2.1.1 gives MTH({}) = SHA-256() of the empty string. The prefixes 0x00 and 0x01
are RFC 9162's, so no leaf hashes as a node (second preimages, §2.1.1); `empty` hashes zero bytes,
so neither a leaf nor a node equals it short of a SHA-256 preimage. Two entries with one `key` are
a SHA-256 collision; a list that holds them is refused as malformed, as is any depth past 256.
`count` stands beside `root` under the MAC as RFC 9162's signed tree head carries the tree size
beside its root (§4.10), so a reader and the server compare it before hashing. SHA-256 and
HMAC-SHA256 keep their 128-bit margin against a quantum attacker.

**A path.** For one key, the server can serve the way down to it:

```
path   = field(x) || field(s_0 || s_1 || ... || s_(d-1))        // entry x, its leaf at depth d
absent = field(z) || field(s_0 || s_1 || ... || s_(d-1))        // a key k that no entry has
```

s_i is the hash of the sibling at depth i + 1 of the subtree on the way down, from the root, so d is
the second field's length divided by 32; a length that is not a multiple of 32, or a d above 256,
is malformed. The key's own bits give the way: from h at depth d, for i from d - 1 down to 0,
h = node(h, s_i) when bit i of the key is 0 and node(s_i, h) when it is 1; the way holds when h ends
equal to `root`. For `path` the key is k, the key asked for, key(x) must equal k, and h starts at
leaf(x); a `path` whose entry has another key is refused. For `absent` the key is k:
either z is zero bytes and h starts at `empty`, k's way ending in a subtree that holds no entry, or z is
the entry that stands alone where k's way ends, key(z) differs from k and shares k's first d bits,
and h starts at leaf(z). Under SHA-256's collision resistance a way that hashes to `root` gives the
subtree that is really at depth d, so no other check of its shape is needed.

**A write.** A v2 write of a listed slot carries, in its request, the entry of each listed row it
writes, new or changed, and no other; the new manifest with `count`, `root` and `mac`; and
`expected_mepoch`, the stored `mepoch` it built on. It sends no path: the server holds every entry.
The writer computes `root`
over the entries of the manifest at `expected_mepoch` with its own applied. A device that keeps the
entry list (mobile, the F2a plan, 2g) computes it from that list. A device that keeps none (the web)
first takes from the server, for exactly the keys of the write it is about to send, a `path` for
each key the tree holds and an `absent` for each new one, and checks each against the `root` of a
manifest it accepts at `expected_mepoch`, refusing to send on a way that does not hold; it builds
the part of the tree those ways cover, every other subtree held as its hash, applies its entries
and hashes it again. A key change of 15.10 changes `k_manifest`, so every entry's MAC and every
leaf: its commit carries every entry, and the server hashes the tree again from them alone, as it
does for a project's first manifest, which names no `expected_mepoch` and carries `mepoch` 1, as a
creation names no `expected_rev` and carries `rev` 1 (15.4). A device that holds a pin for the
project never writes a first manifest.

The server applies the manifest only if, beside its checks of the rows: the project has no stored
manifest when the request names no `expected_mepoch`, and otherwise `expected_mepoch` equals the
stored `mepoch`; a first manifest's request sets an entity id on every stored row of a listed slot
that has none and on no other row, each id not nil and not taken where 15.9.1 keeps ids unique (409
`ID_TAKEN` for a taken one), while a later request sets none (backlog 0.147 (a)); `mepoch` follows
the counter rule of 15.4; there is exactly one entry for each row of a listed slot the request
writes and none for any other row, a row of an unlisted slot included, a key change's commit carrying one for every row the project lists; each entry's slot
and ids are its row's, its `rev`, present exactly when the slot has one, the row's `rev` once the
request is applied, and its `fmt` the row's; a key the
stored entries lack names a row the request creates, and a row the request creates, a `history` row
included, has a key the stored entries lack; `count` is the stored count plus those new keys; and
`root` equals the root it computes over its stored entries with the request's applied. Otherwise
the request changes nothing. A stale manifest (a first manifest while one is stored, or an
`expected_mepoch` other than the stored one) gets 409 `STALE_MANIFEST` ("The list changed
elsewhere"), whether or not a row is also stale: its own code beside 409 `STALE_REV`, the stale
row of 15.4 and 15.9.3, so a writer tells which of the two it must read again. The writer then
takes the delta since the `mepoch` it built on, or the whole list after a first manifest, drops
from its retry every `history` row whose key the delta or list shows stored, an earlier attempt
of the same write having landed, computes again and retries. A creation, `history` included,
whose key the stored entries hold gets 409 `ID_TAKEN` (15.9.1), with a current `expected_mepoch`;
any other of these failures with a current `expected_mepoch` gets 400 `INVALID_PAYLOAD`. Where
15.9.1 leaves a repeated history id out under v1 and applies the write without it, a v2 write is
refused instead, since an entry left out would no longer match the `count` and `root` its writer
computed. The server holds no key to check `mac`; a device does. It stores the manifest, every entry, and for
each entry the `mepoch` of the manifest that last changed it. The compare-and-swap on `mepoch`
stays: it serialises a project's writers and collides on offline drains (review 2026-12-09); a lost
race now costs the delta and O(k log count) hashes for k entries, not the whole list, and how often
drains collide is measured apart (backlog 0.141).

**A read.** A device takes the entries in one of two ways only: the whole list; or, when it keeps
the entry list of a manifest it accepted at `mepoch` p, the delta since p, which is every stored
entry whose last change is at a `mepoch` above p, all of them, in the order of a whole list. It never asks for a single entry or
a path to read, and never chooses what to ask by the rows it keeps, so a read tells the server p at
most, never which rows a device holds. It takes the whole list or applies the delta to its own,
compares `count` and then the `root` it computes over the full set with those of the manifest it
accepted, and only then compares the rows served with the entries. A list or delta that is
malformed, holds a key twice, or gives another `count` or `root` is refused; the device then takes
the whole list once, and if that is refused too, the list is refused as above (a refused manifest):
the device pinned the manifest when it accepted it, so the project is in the server-fault state,
its pins unchanged. The web, which keeps no list (the F2a plan, 2g), takes the whole
list. A fresh reader downloads every entry, O(count), as it would in any form; a write sends O(k)
entries where the whole list in every write would grow with every row, about 4.25 MB at 50,000
rows, computed from the layout. The manifest also anchors versions whose signer was revoked later
(15.4.1).

**Rows against entries** (decided by the owner on 2026-12-13, backlog 0.144 (a), after an industry
benchmark of that day). The server serves a project's rows and its manifest, with the list or
delta, from one snapshot of the project at one `mepoch`, so an honest server never serves a row
from one state and the entries from another. The device then compares each row of a listed slot it
holds, once the rows served are applied, with the entry under the row's `key`: the entry's `rev` is
the row's, its `fmt` the row's format, and its MAC that of the row's version hash (15.4.1) under
`k_manifest`. A row whose `rev` is above or below its entry's, a row at its entry's `rev` with
another version hash or `fmt`, a row with no entry and an entry with no row are each a server fault
on a device that holds a manifest pin, the one it pinned on accepting this manifest included: the
state of a refused list above, the device keeping its pins and writing nothing for the project, and
every such row shown flagged as unchecked. An honest server reading one snapshot never produces one,
so the rule has no grace window, as TUF (specification §5.6) and RFC 9162 (§11.3) have none. How it
meets a `history` read that returns only the newest 500 entries is open (backlog 0.148).

#### 15.8.3 Roster entries

Every roster entry, the "clear signed bytes" of 15.10.4, has one envelope:

```
E           = field("counted/v2/roster/" || kind) || field(project id) || field(u64_be(s))
              || field(prev) || <the kind's fields, in the order below> || field(ext)
prev        = the roster_hash of the entry at s - 1; 32 zero bytes at s = 0
sig         = the composite signature over E by the key the kind names, context roster
t           = the trailer: a rotation entry's confirmation tag (15.10.4), a revocation's recovery
              signature (15.8.4), a link join's join tag (below); empty for anything else
roster_hash = SHA-256("counted/v2/roster-hash" || field(E) || field(sig) || field(t))     // 15.10.4
```

`kind` is one of the ASCII strings below. `E`, `sig` and `t` travel in clear, each as `b64`, and the
server stores and serves them as sent. `s` and `prev` are the roster position of 15.10.4. The hash
covers the trailer, so no tag, signature or join tag can be swapped under one position (review
2026-12-09). `signer`, in every kind that has it, names the device key that signs as 15.4.1 does
(backlog 0.25).

| Kind | Fields after `prev`, in order | Signed by |
| --- | --- | --- |
| `genesis` (at s = 0 only) | `field(memberships)`, each `member_ref \|\| u8(role)`, 18 bytes, strictly ascending by `member_ref` (notation); `field(omitted)`, the memberships the server stores that it leaves out, each `member_ref`, 17 bytes, strictly ascending (15.10.4); `field(cert)`; `field(cert_sig)` | the device key the certificate names |
| `member` | `field(member_ref)`; `field(signing key)`, 1,984 bytes: the account's project identity key (15.8.1), or the link-only device's key; `field(u8(role))`; `field(u32_be(i))`, the box-key index; `field(X25519 public key)`, 32 bytes; `field(ML-KEM-768 encapsulation key)`, 1,184 bytes; `field(fetch)`, 32 bytes for a link-only device, empty otherwise; `field(c_P)`, 32 bytes or empty (15.8.4); `field(sealed)`, 32 bytes or empty; `field(vouch)`, empty for a link join and for an entry that continues an instance (below) | the account's project identity key; a link-only device's own key |
| `role` | `field(signer)`; `field(member_ref)`; `field(u8(role))`, the role it sets | an admin's device key (8.4) |
| `device` | `field(cert)`; `field(cert_sig)` (15.8.1) | the device key the certificate names, which so proves it holds it |
| `revoke` | `field(identity key replaced)`; `field(new identity key)`, 1,984 bytes each, project identity keys; `field(cert_hash list)`, the certificates it revokes; `field(box_key_hash list)`, the box keys the compromise commit burns in the project; `field(u32_be(g))`, the generation of the recovery signing key whose signature is its trailer; `field(c_P next)`, 32 bytes, the commitment to generation g + 1 (15.8.4) | the new project identity key, and its trailer by the recovery signing key (15.8.4) |
| `rotation` | `field(signer)`; `field(u8(kind))`; `field(u32_be(n))`; `field(head hash at n)`, 32 bytes, zero when n had no keyring; `field(u32_be(m))`; `field(head hash at m)`; `field(u32_be(a))`; `field(page prev)`, 32 bytes or empty; `field(u32_be(live))`; `field(V_m)`, 32 bytes; `field(boxes)`, each `box_key_hash \|\| box_hash`, 64 bytes, strictly ascending by `box_key_hash` (notation); `field(instance list)`, the membership instances it deletes, each 32 bytes, strictly ascending; `field(gap)`, empty or `u32_be(from) \|\| u32_be(to)`; `field(notice)`, empty or `u32_be(epoch) \|\| head hash \|\| u8(reason)`; `field(claim_secret_hash)`, 32 bytes for a removal, empty for the other kinds (15.2.1) | the device key of the member who makes the change; its trailer is the confirmation tag (15.10.4) |
| `format` | `field(signer)`; `field(u16_be(min))` (15.5.1) | an admin's device key, or any member's in a roster with no admin there |

- **Values.** A role is 1 (member) or 2 (admin), the two of `account_projects.role`
  ([`20261103000000_project_roles.up.sql`](migrations/20261103000000_project_roles.up.sql)). A
  rotation's kind is 1 switch, 2 repair, 4 self-heal or 5 removal; 3, the redo of an earlier draft,
  is refused. Its instance list and its `claim_secret_hash` are not empty exactly for a removal, and
  its notice and its gap exactly for a self-heal, with from <= to. A removal's `claim_secret_hash` is
  that of the `claimTagSecret` its commit writes; the server refuses one that differs from the hash
  the commit stores (409 `ENTRY_MISMATCH`), and a device checks the project payload against it
  (15.2.1; decided by the owner on 2026-12-11, backlog 25.47 (b)). A notice's reason is 1 no box was served, 2 the head was not
  served (both naming the server), 3 a box did not open, 4 the key fails V_m, 5 a listed key fails its
  V_e (these three naming the entry's signer), or 6 a head or page fails another check of 15.10.2
  (naming the server), as 15.10.4 assigns them. `page prev`, `a` and `live` are those the head of m
  binds in its AAD (15.10.2); `page prev` is empty exactly when that head has none.
- **Membership instances** (decided by the owner on 2026-12-09, backlog 37.26). A membership instance
  is named by 32 bytes: the `roster_hash` of the member entry that starts it, or, for a membership
  the genesis names, `SHA-256(field("counted/v2/genesis-instance") || field(genesis roster_hash) ||
  field(member_ref))`. A member entry starts an instance when no instance of its `member_ref` is live
  at its position, and continues the live one otherwise (a new box key, or a recovery-key change
  under 15.8.4); the first member entry of a member the genesis names continues its genesis instance,
  shown as "member before the signed roster" (review 2026-12-09). A removal, a burn and coverage name
  instances, and a re-join after a removal is a new instance, boxed again.
- **Who vouches for a member** (decided by the owner on 2026-12-09, backlog 0.30 and 37.27, with the
  review of that day). Every member entry that starts an instance is signed by the member itself (its
  project identity key, or a link-only device's own key) and carries one of two proofs, or it is
  invalid, an entry chain that does not complete:
  - a **vouch**, made at invite time by the inviter's device and carried to the invitee in the
    invitation box (9.1), so that no inviter needs to be online at the join:

    ```
    vouch_msg = field("counted/v2/invite-vouch") || field(project id) || field(member_ref)
                || field(invitee identity key) || field(u8(role)) || field(u64_be(head s))
                || field(head roster_hash)
    vouch     = field(signer) || field(vouch_msg) || field(composite signature over vouch_msg
                by the inviter's device key, context roster)
    ```

    the invitee identity key being the account identity key the inviter's device pinned for that
    friend (9.2), and the head the inviter's verified roster head. A device counts the entry only if
    the vouch verifies under the device key of a member who may invite (8.4) at that head, that
    device key still counts and its account still holds a live instance in the reader's verified
    roster at the entry's position, the role is not above the vouch's, an admin role only from a
    voucher who is admin at that head (whether also at the entry's, backlog 37.55, open), and, once
    it can open the sealed part, the entry's project identity certificate (15.8.1) chains
    to the vouch's invitee identity key. Who may invite is any
    account member, a link-only device vouching for no one (decided by the owner on 2026-12-13,
    backlog 37.50 (a)), as MLS lets any participant add (RFC 9420 §16.11) and Matrix, Signal and
    WhatsApp let any member invite by default; admins only would change little while any member
    holds K_e and can share the link. The voucher's standing at the entry's position (decided by
    the owner on 2026-12-13, backlog 37.52 (b)) applies to the vouch the rule 15.4.1 applies to a
    version's signer (backlog 37.22), as PKIX and TUF judge by the verifier's state: a device
    revoked, or a member removed, after the vouch's head vouches for no one, even with a hostile
    server appending the entry, and an invitation accepted after its inviter left or was revoked is
    sent again. The vouch's head is also the joiner's roster floor (15.10.4);
  - a **join tag**, for a join by link, as the entry's trailer:
    `HMAC-SHA256(HKDF-SHA256(salt = none, ikm = K_e, info = "counted/v2/link-join", L = 32),
    field(E) || field(sig))`, K_e being the key of the epoch current at the entry's position, which
    proves that the joiner held it. The server cannot check it; every device that holds K_e does.

  A link join is shown as "Via link", and an invitation as "Invited by <name>", in the member sheet
  and the join line only. ProVerif models link joins before the freeze (37.10).
- **The box-key record**, not an entry of the chain, is signed under `roster` as its member entry
  is, by the member's project identity key, in a compromise commit the new one (15.10.4):

  ```
  R = field("counted/v2/box-key-record") || field(project id) || field(member_ref) || field(u32_be(i))
      || field(X25519 public key) || field(ML-KEM-768 encapsulation key) || field(ext)
  ```

  and `box_key_hash` is that of 15.10.4 over the same two keys.
- **The sealed part** of a member entry (its name; badges stay in `badge-copy`, backlog 0.130 (a)) is a v2 pair in the `roster-sealed`
  slot (15.2), its AAD binding the entry's `roster_hash`. Its plaintext is padded as `pad_json` pads,
  and is a JSON object whose first key is `"salt":"<b64url of 32 random bytes>"`, so that `sealed`,
  `SHA-256("counted/v2/roster-sealed-hash" || field(plaintext))` over the padded bytes, confirms no
  guess of a name to the server. For an account member it also holds `pcert` and `pcert_sig`
  (15.8.1) and, when `c_P` is not empty, the account's recovery signing key and its generation
  (15.8.4). A device whose sealed part does not open, or whose hash differs from `sealed`, shows
  that part as unreadable; the entry's clear fields still stand, but no project identity key or
  recovery signing key is taken from it. The keys after `salt` are those of 15.2.1.
- **Readers.** A device parses `E` by the layout of its kind and refuses as malformed anything the
  notation forbids, a kind it does not know, a `genesis` at s above 0 or any other kind at s = 0, a
  key that does not parse (15.11), a trailer on a kind that has none, and a value outside those
  above. A malformed entry, or one whose signature, trailer, signer's certificate or role does not
  verify at its position, is an entry chain that does not complete (15.10.4). The server answers
  bytes that do not parse with 400 `INVALID_PAYLOAD`, a signature that does not verify with 400
  `SIGNATURE_INVALID`, and every other difference it can check with 409 `ENTRY_MISMATCH` (15.10.4).

How a `revoke` is authorised, and what replaces it for an account with no recovery signing key bound
in a roster, is 15.8.4.

#### 15.8.4 The recovery signing key, revocations and re-joins

Decided by the owner on 2026-12-09 (backlog 37.21, with the review of that day): an identity key in a
roster is revoked only under a key derived from the recovery key, which neither the server, a member
nor a password thief holds (R2, as KERI pre-rotates the next key); an account with no such key bound
in a roster does not revoke there and re-joins instead (R4, as Keybase resets work); every identity
change is shown (R3, as Signal shows a changed safety number).

**The key.** For generation g, counted from 0 for each recovery key:

```
rsk_seed_g = HKDF-SHA256(salt = account_id, ikm = recovery_key,
                         info = field("counted/v2/recovery-sign") || field(u32_be(g)), L = 32)
rpk_g      = the public half of the composite key of 15.11 whose seed is rsk_seed_g
c_P        = SHA-256(field("counted/v2/rpk-commit") || field(project id) || field(rpk_g))
```

From the F2a build a device computes `rpk_0` whenever a recovery key is saved, typed, pasted or
opened from its saved file, and keeps that public half in the account's encrypted key material,
sealed under the master key like the account's other keys (decided by the owner on 2026-12-09,
backlog 0.37), so every device of the account holds it once one has computed it, in the recovery record of
15.2.1. The server already knows that the account
has a recovery key; the write tells it when a device first computed `rpk`, for a key saved before
the F2a build the time it was first typed and checked. A device never keeps the recovery key or an
`rsk`, and the web store never holds either (25.5c). A device binding `rpk` into a new member entry
reads it from that account copy or computes it from a typed recovery key checked as below; no device
verifies a revocation with that copy (below). A typed key counts only once the device opens the
account's recovery wrap with it (15.2.1, decided by the owner on 2026-12-10, backlog 0.99 (a)) and
finds the master key it holds; one that opens nothing is refused as not this account's key, one
that opens to another master key says the device's key is stale, and neither is kept. A recovery
key saved before the F2a build has no `rpk` until then: Security shows a quiet "To check" row,
and one skippable card, "Save recovery key", is shown once after the F2a update and once at the
account's first shared project. Nothing else asks for it.

**Binding, with no late binding.** From the F2b floor an account member's entry that starts a
membership instance (15.8.3) carries `c_P` in clear and, in its sealed part, `rpk_g` and g, when its
device holds an `rpk`; with none it carries neither. So does the first member entry of a member the
genesis names, which continues its genesis instance (decided by the owner on 2026-12-10, backlog 0.99
(a); 15.2.1). `c_P` and `rpk` change in a roster only by an
entry signed by the `rsk` of the key they replace: a revocation (below), or a member entry that
continues the instance with the new key's `c_P`, written when the recovery key is replaced with the
old one typed (7.5), its trailer being `field(rpk_g) || field(rsig)` as for a revocation. A
replacement made with the password's proof alone, a reset, or a recovery key set after the instance
started binds nothing in that roster: the instance keeps its `c_P`, or none, until it ends, and the
account's next instance there binds the `rpk` it holds then. No entry signed by an identity key, a
device key or the server alone binds or moves an `rpk`. A device takes another account's `rpk` only
from that account's verified member entries, the sealed `rpk` matching the clear `c_P`, never from a
copy the server serves; a device verifying a revocation takes `rpk` only from verified rosters, never
from the account copy above, even for its own account. A device of the account that finds, in a verified roster, a `c_P` for its
account other than the one it computes alerts its user (backlog 25.17).

**The revocation (R2).** A compromise rotation (7.5) with the recovery key typed writes, in every
project whose roster binds that key's `c_P` for the account, a `revoke` (15.8.3) naming the replaced
and the new project identity keys, the certificates and box-key hashes it burns, the generation g,
and `c_P next` for generation g + 1 of the same recovery key, so nothing new is saved. It is signed
by the new project identity key (possession), and its trailer is `field(rpk_g) || field(rsig)`,
`rsig` being the composite signature over `E` by `rsk_g`, context `roster` (authority). The server
checks `rpk_g` against the stored `c_P` and both signatures, and refuses a revocation that fails
(400 `SIGNATURE_INVALID`, 409 `ENTRY_MISMATCH`), so a junk revocation never lands; every device checks
`rpk_g` against the sealed `rpk` it verified. The member entry the same commit writes continues the
instance with `c_P next` and the sealed `rpk` of generation g + 1. A device of the account that sees
a revocation of its key that it did not make alerts its user that the recovery key leaked, with one
action: make a new one (7.5).

**The re-join (R4).** In a project whose roster binds no `c_P` for the account, and whenever the user
has no recovery key ("I don't have it", or a reset without it, where the old identity seed is gone
with the old master key, 7.5), nothing revokes. Instead:

- the old instance ends, by an admin's removal or the member's own leave (8.4); a reset already burns
  the account's box keys;
- **where the account is the project's only account member**, its device, holding the key, brings
  the project back in one commit: a new instance (a member entry with a join tag, 15.8.3) and a key
  switch, so the project is never memberless;
- **in a shared project**, the user's one action "Ask to rejoin" asks every such project at once, and
  any member's one tap "Invite back" sends an invitation with an invite-time vouch (15.8.3); the
  project shows "Waiting" on the user's devices until then. The re-join is a new instance whose
  project identity key is first sight for that roster;
- an admin role comes back only by another admin's vouch naming it, or by the succession of 8.4;
- an undone reset restores no roster instance that ended.

**What members see (R3).** A revocation or a re-join is one neutral history line per person and
event ("X's key changed", "X rejoined"), with no push; the member's safety code, the code of 9.2
over its account identity key, is in the member sheet for whoever compares. Under a revocation the
change counts at once and the line is information; for a re-join the inviter's vouch is the human
check. A member marked Verified (9.2) shows "compare again" until the code matches.

### 15.9 What 3.4.x already writes (frozen ahead of the rest of this section)

v2 has to agree with three things clients write before it exists: two fields sealed inside v1 rows,
the meaning of the revision a write names, and the shapes of the write queue, which two builds can
hold on one device. They were fixed here ahead of the rewrite of 15.1 to 15.8, which is done; this
subsection holds over the rest of the section, in the order given at its start (review 2026-12-09). A later version may add to
what is frozen here and may not change it. The readers of v2 in 15.9.2, provisional until then,
were frozen as written by the owner on 2026-12-08; none of them is built. 15.9.1 and 15.9.2 are written from 3.4.0, 15.9.3 and 15.9.4 from 3.4.1; 3.4.0 follows
the rules of 15.9.5 and 3.4.1 writes its new types. 15.9.6 is read from 3.4.1 and written from the
build after it.

#### 15.9.1 Entity ids

An entity id is 16 bytes. The client draws it at random before the row's first encryption, in the
UUID v4 layout, or derives it: an occurrence of a recurring rule takes the id of section 10, a
version 8 value, so that two devices materialising one occurrence write one id. From 3.4.1 the
history entry of a `write` or `remove` entry replayed from the write queue (15.9.5; the
types up to 3.4.0 only from 3.6.0, below) takes 16 bytes of
HKDF-SHA256 with the 16 bytes of the queue entry's id as input keying material, no salt, and as
info `counted.write_fresh.history.v2` then its generation as 8 bytes big-endian, in the version 4
layout: every attempt of one replay names one entry, before and after a switch of project key, the
server leaves the repeats out under v1 and a v2 writer drops them (below), and the queue entry's id
is never sent. The history entry of a
creation replayed from the queue takes an id drawn at random at each send, since a creation's id is
sent as its row's. From 3.6.0 an entry of a type up to 3.4.0 (15.9.5) that a build before 3.4.0
queued with no id is sent with the ids it lacks: an `add_expense` under the entry's `id` as its
`clientOpId`, and its history entry under an id drawn at random at each send, as any creation's; the
history entry of any other of those types under the HKDF id above, of the entry's `id` and its
`gen`. An id the entry names is sent as it is, an entry without a history entry is sent without
one, and nothing else in the request changes: its payloads are sent as stored. A reader treats the
16 bytes as opaque and never tests the version or variant bits. The all-zero value is not an entity
id, and the server refuses a creation that names it with 400 `INVALID_PAYLOAD`.

In JSON an entity id is exactly the 36-character hyphenated form in lower case. A reader accepts no
other form.

An entity id never changes for the life of its row. A client draws a new id for every new row:
adding a deleted row back draws a new one. A derived id names one occurrence for good. Under v1 the
server keeps the id of every expense deleted while its project lives, from the release that keeps
them on, and stores nothing under it in that project again: a creation replayed after its row was
deleted is answered 404 `EXPENSE_NOT_FOUND`, and an occurrence materialised again after its
deletion, or a row of a batch under such an id, is left out as a taken id is. The kept ids go with
their project. An expense deleted before that release is not covered and can still be stored
again. v2 refuses both at the tombstone.

From 3.4.0 the client sends the id in clear with the creation, and the server stores it:

| Slot | Stored as | The server keeps it unique among |
| --- | --- | --- |
| `participant` | `users.entity_uuid` | the stored rows of the table |
| `expense` | `expenses.client_op_id`, which exists and is now set on every creation path | the stored rows of its project, and the expenses it deleted since the server keeps their ids |
| `rule` | `recurring_expenses.id`, the row's own id, now drawn by the client | the stored rows of the table |
| `history` | `project_history.entity_uuid`, the entry's own id, never the id of the row it is about | the stored rows of its project |
| `project` | `projects.id`, now drawn by the client (15.8) | every project stored since it keeps the ids of deleted ones |

**A project id names one project for good.** The server refuses a creation under the id of a stored
project or of a project deleted since it accepts ids from clients, with the refusal of a taken id,
and keeps the ids of deleted projects for that purpose and for no other. Without that, whoever holds
a deleted project's id and one of its keys could create it again, and a device that still holds that
key would open the copy without a question (section 6): today only the server can do that. Of the
projects deleted before the server kept ids, only those that an account's retired key copy still
named when it began are covered.

The server never changes a stored id on its own; only a client's write names one. A client sets an
id on a stored row that has none in two writes only: a conversion write (15.5), and, for every row of
a listed slot, the request that writes the project's first manifest (15.8.2; decided by the owner on
2026-12-13, backlog 0.147 (a)). A creation that
names a taken id is never stored twice. A history entry that names a taken id is left out, and the
write it came with is applied without it: a replayed write carries its entry again. A v2 write is
refused instead, with 409 `ID_TAKEN` and nothing changed, since its manifest lists the history row
(15.8.2); its writer, told 409 `STALE_MANIFEST` after an earlier attempt landed, drops from its
retry every history row the delta shows already stored. An expense add
is answered with the row stored under that id in the same project, which is how a replayed add finds
its first attempt, and the client takes the returned row, not its own copy, as what landed. A
materialisation leaves out an occurrence whose id is taken, with its history entry, and an expense
batch each expense whose id is taken; both apply the rest. One id twice in one request is refused
with 400 `DUPLICATE_BATCH_ITEM`. A participant, rule or project creation that names a taken id is
refused with 409 `ID_TAKEN` ("This id is already in use"). A client older than 3.4.0 sends no id
where it sent none before: its participant, history entry or expense then has none until the
project's first manifest names one, and its rule has the id the server drew, which is that rule's
entity id.

Once the floor (`MIN_APP_VERSION`) reaches 3.6.0, the server refuses a creation that names no id
with 400 `INVALID_PAYLOAD` and stores nothing of its request: a participant, an expense, a rule, a
project, or a history entry, which refuses the write it comes with. A batch of participants or of
expenses with one such row is refused whole. An occurrence that names no id is refused as before,
with 400 `INVALID_OCCURRENCES`. `ENTITY_IDS_REQUIRED=off` on the server lifts this refusal, never
that of the all-zero value. The refusal waits for 3.6.0 because 3.4.0 to 3.5.x send an entry that
a build before 3.4.0 queued as it was stored, with no id (15.9.5).

A client draws one id and one key for a project creation. Before the first send it keeps both on the
device, with the account the creation goes under, or none, and the time of its last send. After a
lost answer it sends the same creation once more under the same id, and it never sends the same key
under a new id. On `ID_TAKEN` it reads the project under that id with that key's token: a project
whose payload opens under the key is its own earlier delivery and counts as landed. Any other
outcome it cannot tell is settled later by that read alone, never by sending again: at start, on
reconnect, before a creation and before an erase of the device. It adopts the project only once the
server has answered who is signed in: the recorded account, or anyone or no one for a creation made
without an account. It believes an absence only once two minutes have passed since the last send, a
send time ahead of the clock being reset to the time of the read. It sends no new creation while one
that the signed-in account could adopt is inside those two minutes.

On `ID_TAKEN` for a participant or a rule, a client reads the rows of the project. A participant
whose payload opens under the project key and holds that id as `eid` (15.9.2), or a rule served
under that id whose payload opens under the key, is its own earlier delivery and counts as landed; a
participant batch is stored whole or not at all. If no such row is there, the id is taken elsewhere:
the creation is refused for good, the user is told, and nothing sends it again. A new attempt by the
user is a new row and draws a new id.

**What a taken id tells.** Participant and rule ids are unique across the whole table. So whoever
knows one can learn whether its row is still stored, by naming it in a creation in a project of
their own: 409 while it is stored, accepted once it is gone. A former member knows these ids. The
answer tells nothing of what the row holds, and a former member can already tell whether the project
is still stored, by 403 `PROJECT_KEY_ROTATED` against 404. This is a limit of 3.4.x, which the
rewrite of 15.1 to 15.8 leaves open (15.6, backlog 0.32).

From 3.4.1 the server serves each row's clear id with the row. A client addresses a row by that
served id and never by the id sealed in its payload (15.9.4).

#### 15.9.2 `eid` and `slot` inside v1 payloads

From 3.4.0 the payload of a participant, expense, rule or history row carries two more top-level
keys:

```
"eid":  "<the row's own entity id>"
"slot": "participant" | "expense" | "rule" | "history"
```

`slot` takes the names of the v2 labels (15.2); `eid` is the id sent in clear with the creation. In
a history entry `eid` is the entry's own id, not its `entityId`. The project payload carries
neither: there is one project row per key, and the conversion binds its id (15.8).

**Writers.**

- W1. A creation writes both keys.
- W2. Every rewrite of a row keeps both as they were: an edit, the participant-links conversion of
  an expense or a rule, and the rewrite of a removed participant's row by a key change
  (`reseal_removed`, 8.5). The rest of a key change reseals byte for byte.
- W3. A row built from another row's payload takes its own `eid`, never the source's: an expense
  moved to another project, a copy, an occurrence built from a rule's template. A rule built from
  another rule also draws its own `seed` (section 10). A kept `eid` would also let the server link
  a moved expense across two projects.
- W4. 3.4.x gives no id to a row that has none. That is the conversion's work.
- W5. From 3.4.0 the participant payload and the history payload keep the keys they do not know, as
  the other payloads do (5.2), and a participant edit starts from the decrypted payload, not from
  the form alone. A share rebuilt by an edit keeps the unknown keys of the share it replaces for
  the same participant on the same side, payer or debtor; a share the edit adds has none.

Two shipped behaviours break W2 and W3, and readers are written for them. A build before 3.4.0 that
removes or restores a participant rebuilds the payload from its form and loses both keys. A build
before 3.4.0 that moves an expense to another project carries the whole payload over, `eid`
included, under a new `client_op_id`.

**Readers, from 3.4.0.**

- R1. `slot` present and not the slot of the list the row was served in (`users` is
  `participant`, `expenses` is `expense`, `recurring_expenses` is `rule`, `project_history` is
  `history`): the row is unreadable (5.5). No build writes that: it is a blob served in the wrong
  list.
- R2. One key without the other, a key whose value is not a string, an `eid` that is not an
  entity id in the form of 15.9.1, or a payload that names `eid` or `slot` more than once:
  unreadable.

**Readers that read v2: frozen as written, decided by the owner on 2026-12-08.** Given here so that
what 3.4.x writes can be judged against it; the rewrite of 15.1 to 15.8 keeps them. An unbound row
stays readable in a project whose format entry is pinned at 2: after the conversion no v1 row is
left there to unbind. A row is *bound* to its `eid` when both keys are
present, R1 and R2 pass, and `eid` equals the id the server serves in clear for that row.

- R3. Neither key: an unbound row, read as v1 reads it.
- R4. Both keys, well formed, and the clear id absent or different: an unbound row. The sealed id
  is ignored, neither trusted nor an error. That is the moved expense above, and any row a 3.4.x
  client created through a server that did not store its id, as after a rollback.
- R5. Two bound rows of one project and slot with one `eid`: for a participant, an expense or a
  rule the project is unreadable; for history the entry is shown once when the two payloads are
  equal, and neither is shown otherwise.
- R6. A reference that names an entity id resolves only to the bound row with that id and never
  falls back to a row id. A reference that names only a row id, written before v2 readers exist,
  resolves as v1 does.

An unbound row has the guarantees of 5.1 and no more. The clear id is the server's to serve, so a
server can unbind a row, which returns it to 5.1 and, by R6, leaves the references that name its
entity id unresolved and not redirected; it can serve a payload under another row
id, which moves the row whole; it cannot make a row bound to an id its payload does not carry.

#### 15.9.3 Revisions under v1

From 3.4.1 a project row, a participant row and an expense row each have a `rev`: an integer from
1 to 2^63 - 1, in clear, served with the row. A row is created at 1, and a row that exists when the
column arrives starts at 1. A recurring rule keeps its `version`, which plays the same part under
its own name and starts at 0.

A write of an existing row names `expected_rev`, the `rev` of the version its writer read and
built on. The server applies it only if `expected_rev` equals the stored `rev`, and stores
`rev` + 1 in the same transaction. Otherwise it changes nothing and answers 409 `STALE_REV`
("This was changed elsewhere"), as it does for a write that would take `rev` past 2^63 - 1. That
code is its own: not the 404 of a row that is gone, and not
409 `PROJECT_ROTATING` (8.5), which means "the same write, later" where `STALE_REV` means "read
the row again". A creation names no `expected_rev` and stores 1. A batch of participant writes is
applied whole or not at all: one stale or missing row refuses it.

A rule's writes keep `expected_version` and its refusal `RECURRING_STALE`, which shipped clients
match.

A write without `expected_rev`, from a client before 3.4.1, keeps the check and the refusal it has
today: `expected_iv` and `PROJECT_STALE` for the project row, none for a participant or an
expense. Applied, it stores `rev` + 1. Once the minimum client version reaches 3.4.1 the server
refuses it with 409 `REV_REQUIRED` ("A newer version of the app is needed to save this change").
The participant-links conversion is not refused: it keeps its own compare-and-swap on the project's
`data_version`.

`rev` counts the accepted writes of one row's payload, and only such a write moves it: an edit, the
participant-links conversion for each row it rewrites, and the commit of a key change for the two
rows it rewrites, the project row and a removed participant's row (8.5). The server does not know
which participant row a key change rewrote unless the commit names it, and under v1 no client
names it: a v1 key change moves the project row's `rev` only and the removed participant's row
keeps its `rev`, so the server does not learn which participant was removed. No trigger moves it,
a write of clear columns alone does not, and the byte-for-byte reseal of the other rows does not.

Under v1 nothing in the ciphertext carries `rev`: it orders honest writers, and a device takes no
security decision on it. A replay compares payloads, never `rev` alone. v2 binds it, and its
acceptance rule (15.4) has "stored + 1" as its honest case. Account blobs keep `expected_iv`
(section 7), and under v1 a claim label and a payment copy have no `rev` of their own.

#### 15.9.4 Addressing a row, and deletes

From 3.4.1 a write or a delete of an existing project row, participant or expense names the row's
id, `expected_rev`, and the clear entity id the server served with the row, null when it served
none. That id is never taken from the payload: the moved expense of 15.9.2 carries another row's.
The server applies the request only if the stored entity id and the stored `rev` both equal what
it names. Otherwise it changes nothing and answers `STALE_REV`, and the client reads the row again.
Only a row that is gone answers 404, which a delete reads as done.

Rules keep their routes: a rule's write names `expected_version`, and its delete is unchanged.

#### 15.9.5 The write queue

The queue never leaves the device. What is sent is a request built from an entry; for the types up
to 3.4.0 that is the stored request itself, to which 3.6.0 adds the entity ids it lacks (15.9.1).
The queue is specified because two builds can hold one
queue, as two tabs do across a web release, or a device after a rollback. On the web it is the
localStorage keys under the prefix `counted_q.`. On the phone it is one file of the sealed store of
section 11, holding the same keys as one JSON object whose values are the strings the web stores
under them; every change to it reads the file and writes it back in one synchronous step, and one
replay runs in the process. The old key (Q0) stays in its own file, as builds before 3.4.0 keep it.
The rules hold on both.

In the keys below, `<id>` is an entry's `id`, `<rid>` a UUID drawn for the key, `<g>` a generation
and `<seq>` an integer, both in decimal, and `<p>` a project id.

| Key | Value |
| --- | --- |
| `counted_q.e.<id>` | The entry as made, generation 0 |
| `counted_q.v.<id>.<rid>` | A later version of entry `<id>`, its `gen` 1 or more. Written from 3.4.1 |
| `counted_q.l.<id>.<g>` | `{"seq": n, "row": <row id> or absent}`: generation `<g>` of `<id>` landed, as that row for a creation |
| `counted_q.x.<id>.<g>` | `{"seq": n}`: `<id>` left at generation `<g>` without landing |
| `counted_q.s.<id>.<g>` | `{"seq": n, "by": "<id>"}`: `<id>` left at generation `<g>`, replaced by the creation `by`. Written from 3.4.1 |
| `counted_q.i.<id>` | `{"seq": n}`: `<id>` landed under a build before 3.4.0, as far as the move could tell (Q0) |
| `counted_q.o.<id>` | `{"seq": n}`: the entry `<id>` of the old key was moved (Q0) |
| `counted_q.t.<id>.<seq>` | `{}`: a stamp of the entry `<id>` of the old key. The smallest is its `seq` (Q0) |
| `counted_q.p.<p>.<seq>` | `{}`: the project left the device |
| `counted_q.z.<seq>` | `{}`: the device's data was erased |
| `counted_q.a.<id>` | `{"seq": n, "project": <p>, "of": <r>, "from": <q>, "row": <n>}`: a request for the `arrive` `<id>`, of project `<p>`, may have been sent, for the move of row `<n>` of project `<q>` whose `remove` is `<r>`. Written from 3.5.0 |

No build writes an `s` key, since no build adds a deleted row back (15.9.5). A build from 3.4.0
reads one as Q3 says. A writer that is no build and can write under the prefix can end or replace
a queued change, with an `s` key or any other: no build can tell its keys from a build's, and
nothing in this format defends against it.

An entry is an object:

| Key | Value |
| --- | --- |
| `id` | A UUID. For a creation, the new row's entity id (15.9.1) |
| `op` | An object; its `type` names the operation |
| `after` | An entry's `id`, or null, or absent in entries older builds wrote: this entry is replayed only once that one has landed (Q3) |
| `seq` | An integer, its place in the queue (Q2). A version keeps the `seq` of its entry. Absent in entries older builds wrote, which take their smallest stamp (Q0) |
| `gen` | In a `counted_q.v` key, one more than the generation it was written from; absent or 0 in a `counted_q.e` key |
| `queued_at` | Seconds since the epoch, or null, or absent in entries older builds wrote |
| `sealed_label` | A pair, or null, or absent in entries older builds wrote: a JSON string under the project key, the name the app shows for the entry. Never sent |
| `label` | The same name in clear, in entries old builds wrote; the empty string since |
| `state` | Absent: ready. `"needs_choice"`: parked, see below. Only on entries whose type was introduced from 3.4.1, since an older build ignores the key and would replay the entry |
| `ends` | Written from 3.4.1 on a `write` or a `remove` its user chose on, or parked again: an array of the names `l.<id>.<g>`, `x.<id>.<g>` and `s.<id>.<g>` of the entry's own keys in the read its user decided on. 3.4.0 does not know the key and holds the entry as it holds every `write` and `remove` (Q1, Q7) |
| `gone` | Written from 3.5.0 on a parked `arrive`: `"row"` when the original of its move was deleted, `"project"` when its own project is gone |

Every number in an entry or a marker is an integer within 64 signed bits.

Every build from 3.4.0 follows these rules:

- Q0. Builds before 3.4.0 keep their queue as one array under `counted_offline_queue`, written back
  whole and without a lock. No build before 3.4.0 reads the prefix: those builds fail the whole read
  on an entry they do not know and set the queue aside. A build from 3.4.0 never writes an entry
  under the old key, and moves its entries. A move first writes the stamps, in the order of the
  entries: for each entry it can read whose `id` has none of the keys `e`, `v`, `l`, `x`, `s`, `i`
  or `o`, a stamp `counted_q.t.<id>.<seq>`, unless it reads one of that id. It stops at the first
  stamp it cannot write. Then, for each entry that has a stamp, it writes `counted_q.e.<id>` with
  the smallest `seq` among the stamps it reads, then `counted_q.o.<id>`; a write that fails here
  leaves that entry, and each entry behind it that names it in `after`, for the next move, and stops
  nothing else. An entry that has stamps takes the smallest as its `seq` in every rule here,
  whatever its `e` key says. So a tab that missed a move and moves the entry again adds a greater
  stamp, and changes neither the entry's place nor whether it is live. A tab that has not yet read
  the first stamp orders the entry by the stamps it has. A build removes the stamps of an id once
  none of its `e` or `v` keys is stored, its `o` key is, and one of its `l`, `x` or `s` keys is. An
  element of the old key without a readable `id` stays where it is and stops nothing but the
  emptying of the key. When an entry it moves names in `after` an id that is not among the entries
  the move reads and has none of those keys, the move writes `counted_q.i` for that id before the
  entry's `e` key: an older build removes an entry's dependents with it, so the named entry landed
  there. A build moves the entries it sees at start, on a `storage` event for the old key, and in a
  handler before that handler writes an entry (Q2d): online or not, and under no lock. A tab
  receives these events only once it has read storage, so a build reads the old key at start. Once
  every element it read, kept or in the key, is an entry that has its `o` key, it sets the old key
  to `[ ]`, an empty array written with one space, which no older build writes, if the key still
  holds the text it read, in the same step. An older build still running keeps its entries in
  memory, writes them back and replays them itself. A write it makes at the moment the key is
  emptied can be replaced by that `[ ]`. So a tab keeps, in its memory, the entries of the new value
  of each `storage` event for the old key and the entries a move read from the key, and a move reads
  the kept entries before those of the key. A kept entry is dropped once it has its `o` key. All of
  them are dropped on an erase, and on a `storage` event that tells the old key was removed or
  storage cleared: no build removes that key but to erase. A later write of the older build does not
  stand for a kept entry: that build, opened again from the emptied key, no longer holds it. An
  entry kept this way that the older build has landed since is sent again, as that build can send an
  entry twice itself. Such an entry is lost only when the older tab closes before it writes or
  replays again, and either no tab received that event, the tab that emptied the key having gone at
  that moment with no other open, or every tab that kept the entry closed, was killed or loaded
  again before a move of its own wrote it, storage refusing its writes until then or the tab going
  before that write. When the entry so lost is one of the two of a move, the move stays half done:
  its expense in both projects when the delete is the one lost. An older build can also
  replay an entry a second time, as two tabs of one build can today. After a rollback to such a
  build, the entries under the prefix wait unseen, and replay on the return to 3.4.x.
- Q1. Entries are read one by one. An entry the build cannot read is *held*: one whose `op.type` or
  `state` it does not know, or a known type carrying a value it does not know. `"state": null` is a
  value it does not know. A held entry is kept, never replayed, and counted as pending. An `e` value
  whose `id` is not the one in its key, or whose `gen` is not 0, is held; one without a readable
  `seq` comes last in the queue. A key under the prefix whose form the build does not know is kept
  and never removed, except by an erase.
- Q2. No key under the prefix is read and written back. Each key is written once, by one write, and
  its value never changes. Two builds may write one key at the same moment only where both values
  mean the same (the move of one entry, a marker), and a reader is right with either. The one
  exception is an `o` key, which the move writes even when its own read missed it (Q0). Two moves of
  one entry may write different `seq` under its `e` key; storage keeps either, the entry's `seq` is
  its smallest stamp (Q0), and a build that removes the key removes whichever is stored. An entry of
  the old key may survive an erase, which removes its stamps, when a tab that had not seen its move
  moves it again; it survives a forget only until the tabs read its first stamp, unless no tab had
  moved it before; and two entries of the old key may change order when two tabs move them from
  different texts of that key. An entry written by a tab that has not yet read a `p` or `z` key
  takes a `seq` at or below that key's when both are written in the same millisecond, or when the
  clock stepped back between them, and is then ended by that key; for an entry of the old key, that
  tab is the one that writes its smallest stamp. A tab that has not yet read a `p` or `z` key still
  replays the entries that key ended, so one of them can land after a later entry of its row. An
  entry is in storage before the handler that made it returns. Every `seq`, in an entry, a marker,
  or the name of a `p`, `t` or `z` key, is the
  milliseconds since the epoch when it is written, or one more than the greatest `seq` the build has
  read or written, whichever is greater. Only the creation that adds a deleted row back takes
  another: the parked entry's `seq`; no build writes such a creation. The queue is the live
  entries, in the order of `seq`, then `id`.
- Q2a. A key of entry `<id>`, at generation g, is live when three things hold: no `l`, `x` or `s`
  key of `<id>` has a generation of g or more; its `seq` is above that of every `z` key; and its
  `seq` is above that of every `p` key of its project. The project of an entry is `op.projectId` for
  `add_expense`, `edit_expense` and `delete_expense`, `op.id` for `update_project`, and
  `op.project_id` for every other type. An entry whose project cannot be read is ended by no `p`
  key. An entry is live when one of its keys is. Its live version is the one of the greatest `gen`,
  then the greatest `seq`, then the greatest key, taken in byte order. Any build may remove a key
  that is not live or not the live version. Before it removes the last key of an entry that a `p`
  key ended, it writes that entry's `x` key at that key's generation.
- Q2b. A change marks first and removes after. A landing writes `l` for the generation it sent, then
  removes the keys of the entry up to that generation. A version is written before the keys it
  supersedes are removed. A build may remove an `l`, `x`, `s` or `i` key whose `seq` is more than 30
  days old, once no `e`, `v` or `t` key of its id is stored and no stored entry names its id in
  `after`, directly or through an `s` key's `by`.
- Q2c. If the write of a new entry throws, the build frees stored data the server can give back and
  writes once more. If that throws too, the change is not made, and the user is told at once. When a
  marker or a version cannot be written, the keys stay as they are and the replay stops with a
  message; the entry is sent again later.
- Q2d. The entries one handler makes are written in that handler, those that name others in `after`
  first, once the handler has moved the entries of the old key it sees (Q0). If the move cannot
  write a stamp, the handler's change is handled as Q2c handles a write that throws, and the stamps
  already written stay. No other write of the move stops the handler. A move writes the delete that
  names the add, then the add. If a later write throws, the handler removes what it wrote.
- Q2e. On the web a tab sends only while it holds the Web Lock `counted-drain`. Once it is granted
  the lock it reads the queue again in a later task before it sends, since the writes of another tab
  can reach it late. It holds the lock from reading the entry it sends until it has written the
  outcome: a marker, a version, or nothing when the entry stays. It holds it across the request
  however long that takes, and never lets it go on a timeout, since a request it stopped waiting for
  can land after the next one. When the page goes away (`pagehide`), it lets the lock go and sends
  nothing more in that session; a page shown again takes the lock again before it sends. Where the
  browser has no Web Locks, or refuses the request, a tab sends only while it is visible. The lock
  decides who sends and nothing in storage: with two tabs sending, an entry can be sent twice, and
  none is lost.
- Q2f. A tab reads the queue again and replays on a `storage` event for a key under the prefix or
  for the old key, and replays even after a replay that stopped. A tab that sees the device state
  erased drops what it shows of the queue and writes no entry.
- Q3. An entry leaves the queue only when it has landed, with its project, by an erase of the
  device's data, or by its user's choice. An entry that leaves for any reason but its landing gets
  its `x` key. Every entry that names it in `after` then leaves too, whenever a build reads it: no
  build has to find them. An entry E that names another, N, in `after` is resolved by the first of
  these that applies:
  1. N has a live version: E waits, unless that version leaves by this rule, and then E leaves.
  2. Otherwise, take the greatest generation among N's `l`, `x` and `s` keys and N's keys a `p` or
     `z` key ended (each counting as an `x` at its generation). At that generation: an `s` key, E
     is resolved as if it named `by`; an `l` key, it is replayed; otherwise it leaves.
  3. Otherwise, an `i` key: it is replayed.
  4. Otherwise, E waits and is listed (Q9).

  A 404 is an answer of status 404 with the code `EXPENSE_NOT_FOUND` or `PROJECT_NOT_FOUND`. For the
  types up to 3.4.0, a 404 is a landing for a `delete_expense`. For the other types, a 404, or the
  legacy overwrite of an `update_project`, makes a build before 3.4.1 drop the entry with a notice,
  as shipped builds do, and makes a build from 3.4.1 park it. One 404 is not parked: a 404
  `EXPENSE_NOT_FOUND` to a creation, which the server answers only for an id stored in that project
  and deleted since (15.9.1), makes a build from 3.4.1 end the entry as landed, its `l` key naming
  no row, with no notice; an entry that names it in `after` is then replayed on its own row. A
  device that forgets a project writes its `p` key, then the `x` key of each entry of that project
  it sees.

  An erase writes the device state without the project keys first, then a `z` key, then removes
  every key under the prefix but the `o` keys and that `z` key, and the old key. It reads the `p`
  and `z` keys stored before it draws the `seq` of its `z` key. If that key cannot be written, the
  erase removes the keys and then writes a `z` key under a new `seq`. On the phone the erase removes
  the whole file. An entry is made only while the stored device state holds its project's key, read
  in the same step as its write. An entry that another tab writes after the erase, before it has
  seen it, opens under no key held here and is held (Q5). A write an older build makes while an
  erase is on its way can be replaced by the removal of the old key, and is then lost as Q0 says of
  a write replaced by `[ ]`.
- Q4. A held or parked entry, an entry that waits (Q3), and an entry the server refuses for good
  stop the entries behind it for the same project, and every entry that names it in `after`. When
  its project cannot be read from it, it stops every entry behind it. A build that can tell two
  entries are about different rows may let the later one pass: they are about different rows only if
  both name a row id and the ids differ, or one of them creates a row and the other names one. A
  build may stop more than this rule says, never less.
  Refused for good means any refusal but a 404, a failure to reach the server, a status of 500 or
  more, 426, 429, and 409 `PROJECT_ROTATING`.
- Q5. Every ciphertext in an entry is an object with exactly the two keys `ct` and `iv`, a v1 pair
  (5.1) whatever the format of the project's rows, at any depth. Nothing else in an entry depends on
  a key. A switch of project key writes nothing to the queue. Before an entry is sent, each of its
  pairs must open under the project's current key. A pair that opens under one of the project's
  previous keys is resealed under the current key in what is sent, and the stored entry is left as
  it is. An entry with a pair that opens under none of them is held until a key that opens it is
  held. A device keeps every previous key of a project for as long as it holds the project.
- Q6. An `op` of a type introduced from 3.4.1 names its project as `project_id` at its top level.
- Q7. A reader keeps the keys it does not know at the top level of an entry and of an `op`, and a
  version it writes from an entry keeps them; for an entry it holds it keeps the whole value.
  Unknown keys are never sent. A key added to an existing type must be safe to ignore for a build
  that replays that type; anything else takes a new type.
- Q8. A type never changes meaning. A build that needs another shape uses another `type`.
- Q9. A build lists as unsent the entries it will not send as things stand, each one its user may
  discard (Q3). It lists exactly these: held ones; those no key held here opens; those waiting on an
  id with no `e`, `v`, `l`, `x`, `s` or `i` key; those refused for good; and every entry of a cycle.
  A build from 3.4.1 also lists every entry parked for its user (`"state": "needs_choice"`).
  An entry stopped only by a listed entry is not listed.
  From 3.5.0 an `arrive` not sent because the `remove` it names in `of` does not wait on it
  alone stops nothing and is not listed either (below).

The types up to 3.4.0 are `add_expense`, `edit_expense`, `delete_expense`, `update_project` and
`edit_project`. The first four hold a finished request, with the field names of the wire; an
`edit_project` holds the fields that changed and is built against the stored project when it is
replayed. A build from 3.4.1 keeps replaying them that way until the server refuses one with
`REV_REQUIRED` (15.9.3) or a 404 (Q3), save the 404 of a creation whose row was deleted since, which
ends it (Q3). It then parks that entry for its user. It writes the entry's
next version, with `"state": "needs_choice"` and no `base` or `base_rev`: an `add_expense` becomes a
`write`, slot expense, no `row`, its `id` as `eid`, its payload as `intent`; an `edit_expense`
becomes a `write`, slot expense, its `row` kept, `eid` null, its payload as `intent`; a
`delete_expense` becomes a `remove`, its `row` kept; an `update_project` or `edit_project` becomes
a `write`, slot project, whose `intent` is the project payload with the entry applied at the moment
of the refusal. A `write` or a `remove` with a `row` and no `base` is replayed only once its user
has chosen; one with a `base` and a null `base_rev` is replayed as any other. In its replay of an
`edit_project`, a build from 3.4.1 names the `expected_rev` of the project row it read and built
the write on (15.9.3), so the server does not refuse that type with `REV_REQUIRED`. A build from
3.6.0 sends each of these types with the ids 15.9.1 gives an entry a build before 3.4.0 queued: the
`clientOpId` of an `add_expense` and the `eid` of a history entry, where the entry names none, and
changes nothing else in the request.

From 3.4.1 a write of an expense or of the project row is queued as what the user meant, and is
built only when it is replayed:

```
{ "type": "write",  "project_id": "<uuid>", "slot": "expense" | "project",
  "eid": "<entity id>" | null, "row": <row id> | null,
  "base_rev": <rev> | null, "base": <pair> | null, "intent": <pair> }

{ "type": "remove", "project_id": "<uuid>", "slot": "expense",
  "eid": "<entity id>" | null, "row": <row id> | null,
  "base_rev": <rev> | null, "base": <pair> | null }
```

`intent` is the payload the form produced, sealed; `base` is the payload the form started from, the
pair the device holds for that row, unchanged, and `base_rev` its `rev`, null when the row was
served with none. A `base_rev` is 1 or more and never present without its `base`. For an expense
that exists, `row` is the server's row id and `eid` the clear id the server served with it, null
when it served none (15.9.4). A creation has no `row`, no `base` and no `base_rev`, and its `eid`
is the entry's `id`. For the project row, `eid` and `row` are null and the row is `project_id`; a
project is never created through the queue.

A `write` or a `remove` of an expense whose creation is still queued names that entry in `after`,
has no `row`, and has the creation's `id` as `eid`. An edit of it has the creation's `intent` as
`base`, or its `payload` for an `add_expense`, and 1 as `base_rev`. At replay it is addressed by the
row and the clear id the creation landed as.

No build writes such an entry (R0). From 3.4.1 an entry names another in `after` only as a move's
`remove` naming the creation written in the same handler; a row whose creation is queued is not
edited, removed or moved. A build from 3.4.1 that reads such an entry does not address it by the row
its creation landed as: it refuses it and lists it (Q9), and its user discards it.

From 3.5.0 a move waits as a whole. Its creation is an entry of its own type, written with the
`remove` of the original in one handler, the `remove` first (Q2d):

```
{ "type": "arrive", "project_id": "<uuid>", "slot": "expense",
  "eid": "<entity id>", "intent": <pair>, "of": "<id>" }
```

`eid` is the entry's `id`, `intent` the payload the target's form produced, and `of` the `id` of
the `remove`, which names the `arrive` in `after`. R0 from 3.5.0: an entry names another in `after`
only as that `remove`, and an `arrive` is written only with it. An `arrive` creates a row (Q4). A
build from 3.5.0 holds one (Q1) whose `slot` is not `expense`, whose `eid` is not its `id`, whose
`of` is its own `id`, or that carries `ends`, a `state` other than `"needs_choice"` or a `gone`
other than `"row"` or `"project"`. A build before 3.5.0 holds it (Q1) in every version and lists it
(Q9), and its user may discard it there. A move queued by a build before 3.5.0, whose creation is
an `add_expense`, is replayed as before: nothing below applies to it.

The key `counted_q.a.<id>` is the commit of the `arrive` `<id>`: no request for it is sent before
that key is stored, and the key is not written after one while a key of `<id>` is live. Its
`project` is the `arrive`'s, `of` the id of the `remove`, `from` that `remove`'s project and `row`
the row it names. A build removes it as Q2b removes a marker, once no key of `<id>` is stored and no
stored entry names `<id>` in `after`, and as the rule of a copy left behind says below.

An `arrive` follows the `remove` it names in `of`:

- While that `remove` is live and the `arrive` has no `a` key, the `arrive` is sent only while the
  `remove` waits on it alone: not parked, not held, not refused, its pairs opening under a key
  held here (Q5), every `l`, `x` or `s` key of its id named in its `ends` when it has one, before
  the `arrive` in the queue and stopped by no earlier entry (Q4). Otherwise the `arrive` is not
  sent, stops nothing and is not listed (Q9). A `remove` that waits on its live `arrive`, itself
  without its `a` key, while the build reads an `l`, `x` or `s` key of that `remove` which its
  `ends` does not name, is parked again, as a version that cannot be sent is (15.9.5): its user
  chooses once more, on a read that holds that key.
- Before each attempt of the `arrive` the build reads the original, as a replay of the `remove`
  would. If that replay would delete it, the build writes the `a` key, in one step with a read
  that finds the `arrive` live and the `remove` live at the very version read against, not parked,
  every `l`, `x` or `s` key of its id named in its `ends` when it has one; then it sends the
  `arrive`, after a read in the same step as the request that finds the `arrive` live at that
  version with its `a` key and the `remove` live. If the original changed, it parks the `remove`
  and sends nothing: its user cancels the move, which writes the `x` key of the `arrive` and
  nothing else, or moves it anyway, which writes the `remove`'s next version as any choice does.
  If the original is gone,
  it parks the `arrive` with `"gone": "row"`: deleted wins, and its user discards it. If the
  read would ask its user to confirm (the `remove` has no `base`, or the row is of the old format
  and the entry or the read has no `rev`), it parks the `remove`, which its user can only discard.
  If the read is refused for good, the `remove` is refused in this build and listed (Q9), and
  nothing is sent. If it is not answered, or answered unreachable, rotating, 5xx, 426 or 429,
  nothing is written and the attempt is made again later.
- With its `a` key the `arrive` is sent while the `remove` is live, whatever the original has
  become, except gone: the build then lists the expenses of the `arrive`'s project. A row served
  with the `arrive`'s `id` as its clear id lands it as that row. When every row is served with a
  `rev` and none has that id, the `arrive` is parked with `"gone": "row"`; a 404
  `PROJECT_NOT_FOUND` counts as a list with no row. A list refused for good refuses the `arrive`
  in this build, which lists it (Q9). Otherwise the build waits: a server that serves no `rev`
  serves no clear id (15.9.1).
- Once the `remove` has left without landing (its `x` key, or a `p` or `z` key that ended it), an
  `arrive` without its `a` key leaves by rule, as Q3 makes the `remove` leave with the `arrive`.
  With its `a` key it is not sent: the same list lands it when its row is found, ends it with
  its `x` key when not, refuses it in this build when refused for good, and waits otherwise.
  While no key of the `remove` is stored the `arrive` waits and is listed (Q9): a tab can read the
  `arrive` before the `remove`. It waits and is listed too while the `remove` has landed or was
  replaced, which no build writes while its `arrive` is live.
- A discard of the `remove` by a build from 3.5.0, while the `arrive` is live without its `a` key,
  writes the `x` key of the `arrive`, in one step with that read; the `remove` leaves by Q3.
  While the `arrive` has its `a` key, that discard writes nothing.
- An `of` counts as an `after` wherever a rule asks whether a stored entry names an id (Q2b).

A parked `arrive` is only discarded, as every parked creation; `"gone": "project"` is its park for
a 404 `PROJECT_NOT_FOUND`.

Once the `arrive` has landed, the `remove` is replayed as any other. Parked then, its user may
cancel the move while the copy reads as it is under its project's key, held here: the build writes
the `x` key of the `remove`, then queues a `remove` of the row the `arrive` landed as, in the
project its `a` key names, with the `arrive`'s `id` as its `eid` and the copy as read at that
moment as `base`, then removes the `a` key, in one step; a stop after the
`x` key leaves the copy behind, as below. Or its user moves it anyway, which the build refuses
while a `remove` of the copy's row is queued.

**A copy left behind.** A move that ended after its copy reached the server leaves the expense in
both projects: a build before 3.5.0 discarded the `arrive` or the `remove`, a build from 3.5.0
discarded a listed `arrive` that had its `a` key, a cancel stopped after its `x` key, a tab
cancelled beside another tab's landing, or the list above landed the `arrive` after its `remove`
had ended. An `a` key that holds `seq`, `of`, `from` and `row` names such a copy while all of
these hold:

- the `remove` `of` has an `x` key at its greatest generation, no `l` key, no `s` key and no live
  key; one with no key at all is not known to have ended;
- no `p` key of either project has a `seq` equal to or above the `a` key's;
- the `arrive` has an `l` or an `x` key and no live key;
- no live entry names row `row` of project `from`;
- no live entry names the copy, by `<id>` as its `eid` or by the row it landed as.

A build from 3.5.0 that holds both project keys then looks, once per replay. It reads the original,
row `row` of `from`. Deleted (404), or refused for good: it removes the `a` key and nothing else.
Served: it lists the expenses of the `arrive`'s project.

- A row with `<id>` as its clear id at `rev` 1: in one step with a read that finds the `a` key
  stored and every condition above still true, it queues a `remove` of that row, `<id>` its
  `eid`, the row as listed its `base` and `base_rev`, then removes the `a` key. That `remove` is
  replayed as any other. A row whose payload does not open under its project's key: nothing is
  written.
- That row at a greater `rev`: someone changed the copy. It removes the `a` key and nothing else.
- No such row, every row served with a `rev`: it removes the `a` key when the `arrive` has an `l`
  key, or when the `x` key of its greatest `seq` is two minutes old, as a project creation is
  believed absent in 15.9.1; until then the next replay lists again. An `x` key with no `seq` is
  that old; one whose `seq` is ahead of the clock ages from the moment the running build first
  reads it so, and a restart may start it again.
- The list refused for good: it removes the `a` key and nothing else.

Anything else is tried at a later replay. A copy left behind starts one replay of its own in a
process, even with nothing queued.

What these rules do not close:

- A copy left behind stays, and the expense is in both projects, when: someone changed the copy
  (`rev` above 1); this device no longer holds or may no longer read either project; its request
  lands more than two minutes after its `arrive` ended; its `a` key is gone (Q2b's 30 days); or no
  build from 3.5.0 replays on the device. A copy left by a build before 3.5.0 stays until one does.
- The original deleted by someone else after the build read it and before the copy's `remove`
  landed: the expense is in neither project (deleted wins).
- The cancel of a move after its copy, stopped after the `x` key, is finished only for a copy at
  `rev` 1. Stopped between a queued `remove` of the copy and the removal of the `a` key, by the
  cancel or by this rule, that `remove` is queued once more if it is listed and discarded.
- A change of the copy queued by a build before 3.4.1 names no `eid`: while the row the `arrive`
  landed as is not known here, the copy's `remove` is queued beside it, and parks once that change
  has landed.
- A tab whose read of storage lags another tab's commit cancels the move beside a landing while
  the `remove` is still live: the move completes all the same. Or it parks the `remove` beside the
  commit: its user is asked after the copy. The lock of Q2e orders sends, not reads. Such a tab can
  also write an `a` key again after its removal; the server stores a creation once (15.9.1).
- A copy that landed and was deleted in its project since: the `remove` still removes the
  original (deleted wins).
- A move queued by a build before 3.5.0 has no `a` key.
- Two devices that move one expense leave two copies.

The replay reads the row as it is now, carries over from `intent` what the user changed since
`base`, seals the result at that moment and sends it under 15.9.4; the history entry is built then
too. How the two versions are merged is the client's policy and no part of the format.

What the replay does depends on `base`, `intent` and the row read, not on whether `base_rev` is
present, with one exception. An expense whose shares are still in its `payments` rows, which
payloads cannot compare, is written whole, or deleted, only onto the row its user saw: the same
payload, and either the very pair the entry holds as `base`, with the same `ct` and `iv`, or a
`rev` equal to its `base_rev`. Every write of an expense's `payments` also writes its payload
under a fresh `iv`, so a pair held as `base` that is served again means the row was not written
since, with or without a `base_rev`. Otherwise a `write` with a `base_rev` is refused and one
without waits for its user. Such a `remove` waits for its user: asked as changed when the payload
differs, or when the row is served with a `rev` other than its `base_rev`, and asked to confirm
when the entry or the read has no `rev`, so that no write is known. A `remove` of any expense
whose row holds another `eid` or `slot` than its `base` is refused. The request names as
`expected_rev` the `rev` of the row the replay read, never `base_rev`; read from a server that
serves none, it names none and is checked as a write from a client before 3.4.1 (15.9.3).

An entry is parked when its replay cannot decide alone: the row and the user changed the same thing,
or the row is gone. The replay then writes its next version with `"state": "needs_choice"`. A parked
entry is replayed only after its user has chosen. The choice writes the next version, with `base`,
`base_rev` and `intent` rewritten and no `state`: `base` is the pair the row was read as, and
`base_rev` that read's `rev`, null when it had none. Adding a deleted row back first writes a
creation with a fresh `id` and the parked entry's `seq`, then the parked entry's `s` key naming it;
an entry that named the old id in `after` waits on the new one (Q3). A landing of a creation writes
in its `l` key the row it landed as, by which the entries waiting on it are addressed.

Deleted wins: no build adds a deleted row back through the queue, so no build writes that creation
or an `s` key, and a row deleted on the server stays deleted. From 3.4.1 an entry whose row is gone
is parked and its user discards it, shown what they had entered; a choice to keep it may be sent
again and is parked again. No version changes its entry's project, slot, `eid`, `row` or type,
beyond the parking of a type up to 3.4.0 described above: none turns an entry that names a row into
a creation, or a creation into anything else, and a parked `write` or `remove` keeps its `op`. A
choice is written only on a parked entry, and none on a creation, which is parked only for a 404
`PROJECT_NOT_FOUND` and then only discarded. A discard from 3.4.1 writes the `x` key at the
generation live when it is written, and nothing when none is live. The latest choice wins: a
version written by its user's
choice, or parked again, carries `ends`, and a build from 3.4.1 sends it only while every `l`,
`x` or `s` key of its `id` that it reads is named there; otherwise it parks it again, and its
user chooses once more, on a read that holds those keys.

3.4.0 reads `write`, `remove`, `state`, `counted_q.v` keys and `s` keys, so as to list those entries
as pending, to apply Q4 row by row and to resolve `after`. It holds them (Q1) and replays none.
3.4.0 and 3.4.1 hold an `arrive` in every version, and keep an `a` key as a key whose form they do not
know (Q1).

#### 15.9.6 The gain rule

A gain (`expenseType` `gain`) records money its payer side received for its debtor side. Up to 3.4.0
every build credits the payer side of every expense type and debits the debtor side, so a gain
credits whoever received the money. The key `gainsDebitReceiver` in a project payload says the project
counts a gain against whoever received it: in every balance a gain's payer side is debited and its
debtor side credited, and every spending total takes a gain off instead of leaving it out.

- **Read** from 3.4.1. Any value but JSON `null` turns the rule on, `false` included, so a member can
  turn it off only by removing the key, and a garbled value never fails the decrypt. A device that
  has stored a project row carrying the key, opened on the project page or synced for the home,
  the tracker or the charts, keeps the rule for that project whatever row it is served later
  (`LocalStorageProject.gains_debit_receiver`). The account's personal project never takes the
  rule: its gains are income. 3.4.1 neither writes nor removes the key: it is a merge group of its
  own, and every writer of a project payload keeps it.
- **Written** by the build after 3.4.1. That build applies the rule to every project whether the key
  is there or not, writes `true` into every project payload it syncs that lacks it, the personal
  project included, and creates every project with the string `"created"`. It ships, its web build
  included, only once `MIN_APP_VERSION` is 3.4.1, so no build that ignores the key is still admitted
  when the first one is written (15.5 step 2: no server switch); its server refuses to start below
  that floor, a guard against an operator's mistake, not a control a hostile server is held to.
  - The write names the `rev` and the payload of the row read just before it (15.9.3), changes
    nothing else in the payload, never the status, and carries no history entry. It is not queued:
    it is sent online, from the home's sync and the project page, one project at a time, once per
    session for each project unless refused. On `STALE_REV` it reads the row again and stops if the
    key is there; any other refusal (a key change under way, a read-only project) ends it until the
    next sync. Two devices racing write the same value in a merge group of its own, so neither is
    asked to choose.
  - `"created"` says the project never counted a gain the old way: the notice that its balances
    changed is shown only for any other value or none. A device reads the rule from neither value.
- **What the server learns**: one project payload write per project around the release of that
  build, and possibly a padding bucket up (section 12). Writing it on every project, not only on
  those holding a gain, keeps the write from telling which do.
- **Residuals**, until `MIN_APP_VERSION` reaches the build that writes the key: a server that admits
  builds below 3.4.1 leaves them on the old rule; a 3.4.1 device that has never seen the key, fresh
  or with its store cleared, keeps the old rule when it is served the project row from before the key
  or a member removes it, as with the format entry (15.7); a member who writes the key before that
  build ships turns 3.4.1 devices to the new rule while older builds are still admitted. All three
  end when the floor reaches the build that writes the key.

### 15.10 Forward key epochs and the keyring (draft, for the step 1b freeze)

A key change that rewrites every row (8.5) cannot be made for many projects at once, and between
an account's compromise rotation (7.5) and the last of its projects' rotations whoever had the
password keeps reading. From floor F2a a project's key can instead move **forward**: rows stay
under the key they were written with and name its epoch, a keyring sealed under the newest key
holds the older keys, and a change of key writes a few blobs per project, so a compromise rotation
and every project switch it can make are one commit.

This subsection is part of the freeze of step 1b: a reader that cannot follow it shows every row
written before a forward switch as junk, so a form added after F2a ships would cost another pair of
floors. It takes its bytes from 15.1 to 15.8, in the order of precedence given at the start of the
section (review 2026-12-09). Nothing in it is built, and its vectors are owed in
section 16. Chosen on 2026-12-06 over a server-kept list of rotations due and over a sweep run by
the device; the points left open that day were decided on 2026-12-08, with two review rounds the
same day (15.10.10).

**Floors.** F2a and F2b name floors here, not releases: "from the F2b floor" means from
`floor_reached(F2B_FROM)`, when the server refuses every client below the F2b build, never from the
day that build ships. A device pins each floor once the server reports it, and the first release
cut after a floor assumes that floor unconditionally. A server that withholds a floor's report
therefore delays the rules that start at it by one release and no more, as for `format {2}` in the
F2a plan (§3.7). Nothing a project's members write pins a floor: a signed entry seen in one project
says nothing of the floor.

#### 15.10.1 A row names its key epoch

A project's key epoch is the clear `key_epoch` of 8.5: an integer from 0 to 2^31 - 1. Every key
change the server commits moves it up by exactly one, and nothing lowers it: a `key_epoch` below a
device's pin is a server fault (15.10.7). One
epoch names one key for the whole group: no rule here lets two keys stand at one epoch. A forward
switch (15.10.5) rewrites no row: each row stays under the key of the epoch it was written in, and
names that epoch. A staged rewrite (15.10.6) reseals every row at its new epoch.

- **v2 pairs.** A pair sealed under a project key carries the epoch of that key in clear, in front
  of the commitment, and its AAD binds the project id and the epoch before the slot's own ids: the
  bytes are those of 15.1 and 15.2, and nothing here restates them (review 2026-12-09). The
  project-key slots are those the table of 15.2 puts under the project key, the keyring pages
  (`keyring`) and the gap fills (`keyring-fill`) included. A pair under any other key has no epoch
  in front; the `escrow` slot binds the epoch of the key it wraps among its ids (15.2). A reader
  knows which layout to expect from the slot, which it needs before opening anyway
  (15.2). The commitment is computed under the key of the epoch named, so a pair whose clear epoch
  was altered fails before any decryption. An honest server refuses a v2 write under a project key
  whose epoch is not the project's current `key_epoch` with 409 `KEY_EPOCH_NOT_CURRENT`, and a
  device never writes under an epoch below the highest it holds for the project. A v2 payload
  carries no `kep` (below): its epoch is in clear and bound. Keyring pages are the only v2 pairs an
  F2a client writes, and only from the F2a floor, when every client the server admits reads v2.
- **v1 pairs.** A v1 pair has no room for the epoch in clear and binds nothing (5.1). From the
  project's first forward switch the server stores on every v1 row written under its key, in a
  clear column served with the row, the epoch of the verifier the request's token matched (8.1). A
  token of an earlier key is refused with `PROJECT_KEY_ROTATED`, so that is the project's current
  epoch. A row with no stored epoch was written before the first forward switch, when every row was
  under one key, and is read with the key of epoch f (15.10.2), or the held key when the project
  has no keyring. The staged rewrite that a removal keeps (15.10.6) stores the new epoch on every
  row its commit swaps and leaves a set-aside row's as it was. The stored epoch is the server's
  word: a hostile server that mislabels a row makes it unreadable, which it can do already, and
  decides under which key opens a pair that a member built to pass the tag under two keys of the
  keyring (5.1). The sealed epoch below makes that a choice between two plaintexts the member wrote,
  each naming its own epoch, and never shows a row at an epoch its writer did not name. The
  conversion to v2 ends it.
- **The sealed epoch of a v1 pair.** From the F2a floor (pinned as above), a client puts the epoch
  of the key it seals with inside every v1 payload under a project key that is a JSON object, as one
  more top-level key next to `eid` and `slot` (15.9.2):

  ```
  "kep": <the epoch of the key that seals the pair>
  ```

  An integer from 0 to 2^31 - 1 in plain decimal, with no sign, exponent, fraction or leading zero.
  The slots that carry it are the project payload, a participant, an expense, a rule, a history
  entry, a payment-method copy and the member-key entry of 8.6. A claim label, a bare JSON string,
  has no room for it and keeps the stored epoch alone. It is an addition to what 15.9 freezes, which
  15.9 allows: every reader the floor admits ignores a top-level key it does not know, and keeps it
  in every payload it edits (5.2, W5 of 15.9.2); a payment-method copy and a member-key entry are
  never edited, only written whole. It is written only from the floor so that no build that reseals
  byte for byte under a new key, as 8.5 does before F2a, can leave a stale one behind. From the
  floor every seal of such a payload under a project key writes `kep` as the epoch of that key,
  whether it names one already or not: a creation, an edit, a queued pair resealed after a switch
  (15.10.4), the staged rewrite (15.10.6). A writer puts `kep` last among the top-level keys. A
  rewrite that changes it replaces its value in place when it is there and otherwise inserts
  `,"kep":<m>` before the object's closing brace, every other byte kept, then pads again (`pad_json`
  in [`lib.rs`](packages/shared/src/lib.rs)).

  A reader opens the pair with the one key 15.10.3 picks, then:
  - `kep` present and not the epoch of that key: the row is unreadable (5.5), as if its tag had
    failed;
  - `kep` not an integer in the form above, or named more than once: unreadable, as R2 of 15.9.2;
  - `kep` absent from a JSON-object payload of a slot that carries it, in a row served with a stored
    epoch: unreadable. Such a row was written or swapped after the project's first forward switch,
    which the server allows only from the F2a floor, and every honest writer then seals `kep`;
  - `kep` absent otherwise: the row was written before the first forward switch, is a claim label,
    or does not parse as an object, and is read on the stored epoch, or the default one, alone.

  The epoch of a v1 row is thus the writer's statement as well as the server's, as the clear epoch
  of a v2 pair is, for every row written since the first forward switch, so that the pin of 15.10.3
  rests on sealed epochs only.

#### 15.10.2 The keyring

A project that has switched forward has one keyring: the keys of its earlier epochs, from f to the
epoch before the current one, held in a chain of **pages**. f is the epoch the project was at when it
first switched forward: every row written before was under that key. f never changes, and the
keyring has no bound on its total: each page is bounded, and the chain grows a page at a time. A
project without a keyring has the one-key keyring of its current key: every row is under that key,
since a rotation of 8.5 rewrote them all.

**A page** is a v2 pair in a project-key slot of its own, label `counted/v2/keyring`, no further ids
and no `rev`. Its plaintext is JSON, keys in this order, `ext` (below) last when present, no key
named twice, no whitespace, unpadded:

```
{"use":"keyring","project":"<uuid>","epoch":<e>,"live":<l>,"prev":"<base64url>","keys":[{"epoch":<a>,"key":"<base64url>"},...,{"epoch":<e-1>,"key":"<base64url>"}]}
```

- `epoch` is e, the epoch of the key that seals the page. Its AAD binds the same e, the project id,
  the page's first epoch a, its `prev` (empty on the first page) and its `live`:
  `field("counted/v2/keyring") || field(project id) || field(u32_be(e)) || field(u32_be(a)) ||
  field(prev) || field(u32_be(live))` (15.2). The request that writes a page sends a, `prev` and
  `live` in clear as well, and the server stores them next to the page, so that it can check them
  (15.10.4); a reader refuses a page whose plaintext names other values than its AAD. `keys` lists,
  from some a to e - 1 ascending, one entry per epoch or per gap range, every epoch once, never
  empty, at most 512 entries. Each `key` is 32 bytes in base64url without padding, 43 characters
  (section 4). The key of epoch e is not listed: it is the key that opens the page. The run of
  epochs a self-heal (15.10.4) could not open is listed as one **gap range marker**,
  `{"from":<a>,"to":<b>,"gap":true}`, in place of the keys of epochs a to b, so a run of any length
  takes one entry; a later switch by a member who knows some of those keys (from a gap fill,
  15.10.4) lists them and splits the range. A marker is not a key, so the rule that no two keys are
  equal, the comparison with a key the device held and the V_e check pass over it: a device that
  holds a key of a marked epoch keeps it and posts a gap fill (15.10.4). A page that lists a key
  where a page the device holds by hash has a gap marker is not a disagreement: the key is taken as
  listed, after the V_e check.
- `prev` is the `keyring_hash` (below) of the page before, the one that lists the epochs below a;
  that page is sealed under the key of epoch a, which this page lists first. The first page of the
  chain, whose first entry is f, has no `prev`.
- `live` is the lowest epoch a served row may name; only the head's counts (below).

**The head and the chain.** The newest page, the **head**, is sealed under the current key K_n and
lists the epochs up to n - 1. It is stored in a nullable column of the project and served with the
project row to whoever presents K_n's token. Each key change from n to m writes a new head sealed
under K_m. If the old head's keys plus the new entry, K_n, fit in 512, the new head lists the
old head's keys and the new one and carries the old head's `prev`, and the old head is dropped
(kept by hash from the F2b floor, 15.10.4); otherwise the old head becomes a **closed page**, kept
for good, and the new head lists only the epochs from n to m - 1 with `prev` naming the closed page.
Either way the chain of the new head lists every epoch from f to m - 1, none missing. Closed pages
never change. The server keeps them in a table of their own, by project and hash, and serves a
closed page by its `keyring_hash` to whoever presents the current key's token.

**Opening the chain.** A device holding K_n opens the head; from it it has every key from the head's
first epoch a up. If it needs older keys, it asks for the page `prev` names, opens it with the key of
epoch a the head lists, and goes on until it reaches f or a page whose hash it already holds. Before
it opens a fetched page it computes that page's `keyring_hash` (below) from the decoded bytes served
and compares it with the `prev` that named it; if they differ the chain is refused, so the server
cannot serve another page under a hash. It keeps the hash of every page it has opened, so a device
that follows a switch fetches only the head, and a fresh device fetches about one page per 512
epochs.

**What a reader accepts.** A page whose decoded `ct` passes `MAX_PAYLOAD_LENGTH` is refused before
it is parsed (below). A page is accepted only if it opens under the key of its epoch with that AAD;
`use` is `keyring`, `project` the project and `epoch` the e named in the pair; `keys` is not empty,
holds at most 512 entries, each a key or a gap range marker, covering every epoch from a to e - 1
once; a marked epoch is accepted only if a counted rotation entry of kind self-heal (15.10.4) the
device verified, in its chain walk or before, at an epoch at or below e, has a gap run containing
it; `gap` is only `true`; the V_e check
below passes over markers; every key decodes to 32 bytes; no key equals the key that opened the page
and no two keys of the chain are equal; `prev` is present exactly when a is above f (the f the
device keeps, or, on a device that keeps none, the first epoch of the page without `prev` it
reaches), decodes to 32 bytes and, once followed, names a page whose `epoch` is a; `live` is in
range (f <= `live` <= e); and every key the device *held* (below) for a listed epoch is byte-equal
to the entry, but in a repair (15.10.4); and, from the F2b floor, every listed key at an epoch e
whose signed rotation entry the device has verified has the verifier V_e that entry binds
(`SHA-256(claim_token(key))`, 15.10.4), a check that gives the same answer on every device. Any
other field or value refuses the page, except `ext`, reserved for the extension map of step 1b, read
under its rule, and last when present; a key named twice refuses the page. A chain whose pages
disagree with a page the device holds by hash, for an epoch both list, is refused as a whole, unless
the disagreement is the repair case of 15.10.4, which that paragraph settles.

**`live`.** The head's `live` is the lowest epoch a served row may name: the epoch of the last
staged rewrite, which resealed every row then live (15.10.6), or f when there has been none. A
forward switch copies it into the new head unchanged; only a removal sets it, to its own epoch m. A
reader refuses a head whose `live` is lower than that of a head it has opened for the project, and,
from the F2b floor, one whose `live` differs from the previous head's unless the signed rotation
entry for it is of kind removal (15.10.4), which an admin signs and which binds `live`, and a
removal's head whose `live` is not its own epoch. Before the F2b floor the server lets only admins
change keys (15.10.5), and a head may raise `live` only to its own epoch. A reader refuses every
served row whose epoch, stored or by default, is below the head's `live`: the keys of epochs below
it open only what the device itself cached or queued, never a row the server serves. Without this, a
removed member colluding with the server could add rows at any epoch up to the one it held, or serve
the copy of a row from before the removal, and every device would open them.

**Held and listed keys.** A key the device held as the project key, which opened the project payload
or a head at its epoch, is *held*; a key it took only from a page is *listed*. A page may not
rewrite a held key: a mismatch at the device's pinned epoch is a fork, and a mismatch at an older
epoch is either a fork or a repair (15.10.4). A listed key gives way to another page's key for its
epoch only in a repair.

**Size.** The server compares the decoded `ct` of every pair with `MAX_PAYLOAD_LENGTH` (65,536 bytes;
`decode_within` in [`utils.rs`](packages/api/src/server/utils.rs)). For a keyring page it computes
the decoded length from the text before decoding: L characters of the canonical base64 of 15.1 after
the marker decode to 3 * L / 4 bytes less one per padding character, and a `ct` that is not
canonical (a character outside the alphabet, a length that is not a multiple of four, padding
anywhere but the end, or unused bits that are not zero) gets 400 `INVALID_PAYLOAD`, the answer the
generic decode already gives to bad base64 (`decode_pair` in the same file). A canonical page above
the bound gets 413 `KEYRING_PAGE_TOO_LARGE`, before the generic decode that answers 400
`PAYLOAD_TOO_LARGE`. 512 entries
of up to 73 bytes (a ten-digit epoch) and the fixed fields stay under 38,000 bytes, well inside the
bound; a device that would write a 513th entry closes the head instead.

**The hash of a keyring.** A signed rotation entry (15.10.4) names a keyring by the hash of its head,
which binds the page before through `prev`, and so the whole chain:

```
keyring_hash = SHA-256("counted/v2/keyring-hash" || field(ct_bytes) || field(nonce))
```

where `ct_bytes` is the decoded `ct` after its marker (epoch, commitment and ciphertext) and `nonce`
the decoded `iv` after its marker, `field` as in 15.2. Hashing the bytes, which canonical base64
fixes, gives one hash per page. An epoch at which the project had no keyring has the keyring hash
of 32 zero bytes.

**Why this form.** The head gives a device that missed several switches every key it lacks from the
newest key alone, in one open, as long as it missed fewer than 512; the chain gives a fresh device
the whole history in one open per 512 epochs, with no bound on the total, so no project's keyring is
ever full and no key change is ever refused for its size. A chain of one key per page would cost an
open per epoch; one blob with every key would need a bound, and with it a way out when full. Pages
are sealed under the newest key that existed when they were written, not a key derived from it: the
slot label in the AAD separates them from every row, and the commitment of 15.8 makes "opens under
K" mean "was sealed under K". The manifest derives its key because it is a MAC, not an AEAD.

**Against today.** `rotatedFrom` (8.5) carries hashes, not keys, so that a member who joins later
gets nothing that opens an earlier epoch's rows in a backup. A keyring gives every holder of the
newest key every older key back to f, by design: a joiner reads the whole history, as after a
rotation of 8.5, and also the earlier ciphertexts of rows edited since, wherever the server or a
backup kept them. A forward switch writes no `rotatedFrom`, since it rewrites no project row; the
keyring takes its place in the switch rule (15.10.4).

#### 15.10.3 Which key opens a row

A device holding the key of epoch n and its keyring opens a served row naming epoch e (in the pair
for v2; stored by the server, or by default, for v1) with:

- e = n: the held key;
- `live` <= e < n: the keyring's key of epoch e, and only that one: never another key of the
  keyring, never a trial of several;
- e > n: nothing. The project's key has moved and the device has not followed: the row is neither
  opened nor counted as unreadable, and the device looks for the new key as on
  `PROJECT_KEY_ROTATED` (8.1, 15.10.4);
- e an epoch the keyring marks as a gap (15.10.2): the device's own key of e if it holds one, else
  the key of a gap fill it accepted (15.10.4), else nothing, and the row is unreadable until a fill;
- e < `live`, or an epoch the keyring does not list: the row is unreadable (5.5).

A v1 row that opens must then pass the `kep` check of 15.10.1. When two copies of one row are served
or cached at one `rev`, one at the head's `live` and the other below it, the copy below is the one a
staged rewrite replaced and is refused anyway; no other pair of copies is ordered by its epoch.

The device keeps the keyring's keys in its local store next to the project key, as the list of
previous keys of 8.5, so cached rows open offline, and opens the served head again only when its
held epoch changes. Keys below `live` serve its own cache and queue only. It pins the highest epoch
it has opened for the project and never lowers it (the held `key_epoch` pin of the F2a build); the
pin goes only with the project, when the user removes it from the device. The pin rests on sealed
epochs only: the `epoch` of a head that opened, the `key_epoch` of a box it adopted, the epoch an
escrow wrap binds (7.1), and the `kep` of a project payload that opened. The clear `key_epoch`
column never sets it; it tells the device only that it may have a key to follow, or, below the pin,
a server fault (15.10.7). For a project that has never switched forward and whose
project payload carries no `kep`, the length of `rotatedFrom` (`chain_seen`, 8.5) still counts the
key changes and stands for the pin.

Next to the pin the device keeps, per project: f; from the F2b floor, the roster head it verified,
sequence and hash (15.10.4); the head's `live`; the bytes and clear a, `prev` and `live` of the
newest head it opened, from which a self-heal is built (15.10.4); the `keyring_hash` of every page
it opened and of every head, with its epoch (32 zero bytes for an epoch it held with no keyring),
for the chain of 15.10.4; which of its keys are held and which listed, and at each epoch a repair
set, the key that repair replaced; the memberships it saw deleted (by instance from the F2b floor,
15.8.3), kept as deleted whatever a later list serves; and the directory entries it can open,
refreshed at every sync, which the genesis check reads (15.10.4). Before the F2b floor the server
serves the directory of 8.6 to admins, the only ones who may switch; from it no key change reads the
directory.

A fresh device of an account member takes the newest key from escrow (7.2, the wrap binding its
epoch), then the head served with the project and the pages it needs, and reads every row; a device
given the key by a link or an invitation does the same. A device that has opened no keyring for the
project keeps no f, and takes the chain it is first served as a first sight (15.7).

#### 15.10.4 Following a switch, and the boxes

**The switch rule.** The candidates are those of 8.5: the account's typed escrow row, the rotation
boxes addressed to the account, a new link or invitation, and from the F2b floor a box addressed to
a link-only member's device and the rescue boxes below. The device tries the candidates one at a
time and takes the first that passes. A device holding K_n at epoch n takes a candidate K_m for
epoch m only if:

1. K_m differs from K_n, and m is greater than the epoch the device has pinned;
2. the candidate names m: the box plaintext's `key_epoch`, or the `epoch` of a typed escrow wrap
   (7.1); an escrow wrap that names no epoch is a candidate only for an empty slot (7.2);
3. the head served with the project, fetched with K_m's token, passes every check of 15.10.2 under
   K_m and names epoch m, and so do the pages the device fetches down to one it holds;
4. before the F2b floor, the keyring lists K_n at epoch n, byte-equal; from the F2b floor, the
   signed rotation entries chain the head to one the device has opened (below).

For a project that has switched forward these checks replace `rotatedFrom` as the evidence: before
the F2b floor check 4 takes K_n itself where `rotatedFrom` takes its hash. A device that missed
several switches follows in one step, since the newest keyring lists every older key. As in 8.5, a
hostile server alone cannot build a keyring that passes check 4 before the F2b floor, which needs
K_n; a holder of K_n colluding with it can, for a device that has not followed yet. That gap closes
at the F2b floor, where the evidence is a roster member's signature, and a device pins that floor
as 15.10 says, so a server cannot keep it open past one release. A box never fills an empty slot
(8.5). A device that follows moves K_n to its previous keys, keeps its cached rows (they still open
unless below `live`), reseals its queued pairs under K_m as 8.5 does, writing `kep` m in each JSON
payload (15.10.1), and, if K_m came from a box, escrows it and deletes the box.

**The signed rotation entry**, from the F2b floor. Every key change committed from the F2b floor is
also a rotation entry of the signed roster (step 1b), signed by the device of the member who makes
it. Its signed fields bind the project id; the new epoch m; the `keyring_hash` of the head of epoch
m (15.10.2), which binds the whole chain; the head's first epoch a, its `prev` and its `live`; the
verifier V_m = `SHA-256(claim_token(K_m))`; for every box key the commit covers (below), its
`box_key_hash` and the `box_hash` of the one box sealed to it; the epoch n the commit moved the
project from; the `keyring_hash` of the head of epoch n, 32 zero bytes for an epoch without one; and
its kind: a switch, a repair, a self-heal (below), or a removal (a commit that deletes at least one
membership instance); for a removal, the instances it deletes (15.8.3); for a self-heal, the gap run
it marks and its failure notice (below); and, as its trailer, its confirmation tag (below).
Like every roster entry it also binds its roster position (below), the roster head it was signed at.
Its byte layout, as that of every roster entry and every signed message of step 1b, is the
length-prefixed `field()` concatenation of 15.2, its domain label first (decided by the owner on
2026-12-08); its fields, in order, are those of 15.8.3, and its vector is owed in 16. A switch, a repair or a
self-heal may be signed by any account member who may switch; a removal, and only a removal, may
change `live`, and only an admin of the signed roster as it stood at that entry may sign one (8.4),
which makes the role of 15.10.6 a device check and not the server's alone.

**The entry in clear.** The roster is ciphertext to the server, so the bound fields also travel in
clear next to the signature, which covers the same bytes. At commit the server checks them against
what it stores and computes, and refuses any difference with 409 `ENTRY_MISMATCH`: the project; n
against its `key_epoch`; m; the `keyring_hash` of the head it stores at n and of the head the commit
writes, computed from their bytes (15.10.2); the head's clear a, `prev` and `live`, which its AAD
binds, against the `live` rule (only a removal changes it, to its own epoch); V_m against the
verifier the commit sets; every `box_hash` against the box it stores and every `box_key_hash`
against the registered ones (coverage, below); the kind against what the commit does (a removal
deletes the instances it names, a self-heal's gap run ends at the epoch it moves from); m against
n + 1 (15.10.7, A6); and the failure notice. The confirmation tag needs K_m, which the server does
not hold: devices alone check it.
It checks the pages the same way: `prev` names a closed page it holds whose clear epoch is a, or
equals the `prev` of the head the new one was built from (the old head, or for a self-heal the head
of h), and a page the commit closes is that head, byte for byte; a self-heal's closed head of h
joins the closed pages. Devices still verify the signature: the clear copy lets an honest server
refuse at once what every device would refuse.

**Roster entries in clear.** From the F2b floor the signed fields of every roster entry travel in
clear next to its composite signature, as a rotation entry's do: of a member entry, the member id,
its public signing keys, its role, its `c_P` and the inviter's vouch (15.8.3, 15.8.4); of a role entry, the member
and the role it grants or takes away; of a device certificate, the account, the device's public
signing key and the project identity key that certifies it; of a compromise revocation, the identity key it
replaces, the new one, the device certificates it revokes and the box-key hashes the compromise
commit burns in that project, with its generation and next commitment, and in its trailer the
recovery signing key it reveals (15.8.4); of a genesis, the memberships it names and omits. Every
device's signing key is per project (15.11), an account member's derived from its device seed and a
link-only device's drawn, so no key of a device links its projects; a certificate names the account,
as the memberships in clear already do, and its project identity key, which differs per project
(15.8.1, backlog 25.12). The signature covers those fields and the hash of the entry's sealed part,
so it verifies without the project key. What else an entry holds (a name) stays sealed under
the project key. The honest server verifies, for every roster and rotation entry it accepts, the
composite signature, the signer's certificate and the role the entry's kind needs, against the clear
roster it stores, and refuses a signature that does not verify with 400 `SIGNATURE_INVALID` and a
signer whose certificate does not count or who lacks the role with 409 `ENTRY_MISMATCH`; beyond that
and the position (below) it stores the fields with the entry and serves them. A device certificate
counts at a position only if it sits below it, no revocation below it revoked it, and no revocation
below it replaced the identity key that certified it: a device the old identity key certifies after
its replacement counts for nothing, devices and server alike. A device reads the roster as it stood
at any point from them, so the chain walk and a self-heal cross epochs whose keys it never held, a
member invited, a role granted or taken and a device certified or revoked inside a gap included
(owner, 2026-12-08; device certificates and revocations are public signing keys under the same
decision).

**Roster position.** The clear signed bytes of every roster entry, a rotation entry included, bind
the project id, its roster sequence s, exactly one above the entry before it with no jump (the
creator's genesis entry being 0), and the hash of that entry, `roster_hash =
SHA-256("counted/v2/roster-hash" || field(clear signed bytes) || field(signature) || field(trailer))`,
as 15.8.3 gives it (the trailer was left out here before 2026-12-13). The roster is
thus one hash chain, and a rotation entry binds the roster head it was signed at. The server refuses
a roster write whose sequence or previous hash does not extend the head it stores with 409
`ENTRY_MISMATCH` and that head (sequence and hash), so two concurrent writers retry; a device that
then finds no entry at that head beyond those it holds shows a server fault. A device pins the
roster head it verified (15.10.3) and reads every entry from there up, in sequence: a gap in the
sequence, a previous hash that differs or two entries at one sequence make it refuse, as a chain
that does not complete. A
server cannot then withhold a demotion or a compromise revocation from a device and still show it a
later entry: it can only stop serving the roster there, which the device sees as a chain that does
not complete, or show two devices two branches (15.10.9).

**Counted rotation entries.** Rotation entries are consecutive (15.10.7, A6): in roster order, each
names as its new epoch exactly one above the one before and names that entry's new epoch and head
hash as its previous ones, and the first signed one names the epoch the gate found. Exactly one
entry binds each epoch above the first signed one, and it is the counted entry of that epoch: V_e, a
head, `live`, a gap run and the boxes are read from it alone, by the chain walk below, the page check
of 15.10.2, the gap fill and the server's own checks. A second entry naming an epoch, or one that
skips an epoch, is an entry chain that does not complete. Which entry counts depends on the roster
alone, never on a device's pin, so two devices that have seen the same roster find the same entries.
A device that verified the chain only down to its pin reads the entries of older epochs, when it
needs them, from the clear roster entries, with no key of those epochs. The epochs at or below the
first signed entry's previous epoch keep the rule before the floor (the chain walk and the gap fill
below). This is MLS's rule that a commit is premised on the epoch it names and that one commit per
epoch is canonical (RFC 9420 §12.4.2, §14).

**The confirmation tag** (decided by the owner on 2026-12-09, backlog 37.30). Everything else a
rotation entry binds (V_m, the head hash, the box hashes) is public, and the ProVerif model of 37.10
(docs/research/proverif, not in this mirror; r3 to r5, with traces) found two attacks by a hostile
server: a device pinned before a compromise revocation adopting the genuine K_m on a served branch
where the thief signs, with the old identity key, an entry naming its verifier, head and boxes, and
rescuing K_m to the old box key; and a fresh device served the roster as it stood before a removal or
a revocation rescuing K_m to an old box key, with no forged signature. Every rotation entry's trailer
(15.8.3) is therefore its tag, as RFC 9420's `confirmation_tag`:

```
k_confirm = HKDF-SHA256(salt = none, ikm = K_m, info = "counted/v2/confirm", L = 32)
tag       = HMAC-SHA256(k_confirm, field(E) || field(sig))
```

`E` holds the entry's roster position, so the tag binds the key to it, and `roster_hash` covers the
tag. A device adopts K_m only through the counted entry of m, whose tag verifies under K_m. **The
fresh-device and joiner rule**, without which the tag alone fails (r5): a device with no pinned
roster head takes its roster view from the newest rotation entry whose tag verifies under the key it
was given, and a joiner by invitation from the vouch's head as well (15.8.3), never from a shorter
roster served, which is a server fault; it boxes and rescues to no key outside the roster up to that
point. Entries above the newest rotation entry (a role change, a revocation, a join) are read in
sequence from there, and the next rotation entry's tag anchors them. With both halves the model
proves secrecy after removal, no box to a burned or unverified key, and adoption bound to its entry,
against leaked classical secrets and, separately, leaked post-quantum ones; it is extended with link
joins, server rewinds and the revocation of 15.8.4 before the freeze (37.10).

**Genesis for an existing project.** A project created before the F2b gate has no entry 0. From the
gate an account member's device writes it: an entry of kind genesis, signed by that member, naming
with its role every account membership whose directory entry opens under the key of the current
epoch with the keys the server serves for it, listing in clear every other membership the server
stores as omitted, and carrying the signer's own device certificate and no public key of any other
member: each other member's signing keys, certificates and box key come from that member's own
entries above it (decided by the owner on 2026-12-09, backlog 37.27). Every device of the F2a build
writes its own directory entry at every sync, so that honest members are named. The server accepts
the genesis only if the memberships it names and omits are together exactly those it stores at that
moment, each named one with the role it stores and the signer's own named, and refuses any other
genesis with 409 `ENTRY_MISMATCH`, as it refuses a second one. A device of an account member checks
it against what it knows and takes the fork path (below) when it names a membership the device saw
deleted since its last sync before the genesis (15.10.3), leaves out the device's own account, omits
a membership whose directory entry the device can open under the key of that epoch, or omits every
admin that has such an entry; a role that differs from the one the device last saw is shown to its
user, not refused, since an admin's change between its last sync and the genesis looks the same. So
the member that writes it can deny service, never take over: it cannot leave out a member others
can see, and no membership the server added without a directory entry under the key is named. A
member left out asks for a new link. Every device then takes the genesis as first sight (15.7), as it
takes the chain it is first given, and members write their own entries above it (15.10.9), the first
member entry of a named member continuing its genesis instance (15.8.3). The genesis is a roster
write: during a key change it is held like any other (below). A key change in a project with no
entry 0 writes the genesis itself, as the first of the entries it signs at commit, so a held genesis
is then dropped, and its device, finding an entry 0, writes no other.

**Roster writes during a key change.** From the F2b floor every key change starts apart from its
commit, a one-project one included, and its rotation entry, with the other entries a compromise
commit writes, is signed at commit against the roster head the device reads then (15.10.5). From its
start to its commit, its discard by a new start or its expiry, the server holds every other roster
write of that project as the hold below holds an entry: answered as written and queued, at most one
per writer device, a later one replacing it. When the key change ends, a queued write whose previous
hash is still the head is applied in order; one whose previous hash the key change's own entries
moved is dropped, and its device, which keeps a roster write until it sees it in the roster, signs
it again against the new head at its next sync. The freeze of 8.5 refuses roster writes other than
the removal's own with 409 `PROJECT_ROTATING`, as it refuses any other write. So no member, by
writing its roster entries again and again, makes a key change lose a race; key changes still race
one another on the epoch (`PROJECTS_MOVED`).

**Several key changes on one project.** Several accounts may each stage a key change naming one
project at its epoch n. A key change's own entries are never held by another one's hold: they race
on the epoch, the first commit wins and the others are refused with `PROJECTS_MOVED`. A hold, of
roster writes here or of directory entries before the F2b floor (the hold, below), covers a project
only while the staged commit that set it still expects the project's current epoch, so the first
commit ends every hold on the project at once. The project has one queue whatever the number of
staged commits: a write is held while any of them holds it, queued once (one per writer device, or
per membership for a directory entry, a later one replacing it), and settled once, as at a commit
when a commit moves the project, or as at an expiry when the last staged commit that held it ends
without one. So no hold outlives the epoch it was set at, and no write is settled twice.

The previous epoch and hash let a device check the chain without any key between its own and K_m:
from the entry naming m, it follows each entry's previous epoch down to the first epoch at or below
its pin, and reads the roster from its pinned roster head up to the newest entry (above). Every
rotation entry on the way must be signed by a device whose certificate counts (above) in the roster
as it stood at that entry's position, of a member with the role its kind needs, and its `live` must
equal that of the entry before it unless it is a removal, whose `live` is its own epoch; the first
one's hash must equal that of the head served and its `live` the head's; and the last one's previous
hash must equal the hash the device kept for the head of that epoch (15.10.3). A gap run on the
way must start where the server's check puts it (review 2026-12-09): for a self-heal at h + 1, h
being the last epoch before the run whose key its head lists and at or above its `live`. The entries
on the way are the counted ones (above), and the tag of each verifies under the key the walk gives
for its epoch wherever the device holds that key. A device
that cannot complete the chain (an entry missing or unsigned, a gap in the roster sequence, a signer
outside the roster, revoked or without the role, a hash, a `live` or a gap run's start that differs) refuses the
keyring: it keeps K_n and its pin, shows the project's key as not verified, and tries again at its
next sync. A device whose pin is below the project's first signed entry follows the chain down to
that entry, and below it check 4 falls back to the rule before the floor: the keyring lists the
device's held key at its pin, byte-equal. Before the F2b floor no entry is signed, check 4 is the
listing of K_n, and the collusion gap above stays open.

**Forks.** A device never takes two keys for one epoch, and never lowers its pin. A keyring that
names, at the epoch the device has pinned, another key than the one it holds is refused, and so is a
candidate for an epoch the device has already pinned with another key (check 1). A mismatch below
the pin that is not a repair (below) is a fork too. Forks follow only a server fault (15.10.7) or a
member who wrote wrong keys. The device then keeps its keys and its pin, shows that the project's key
moved on without it, and offers to replace the project from a new link that a member sends: the
replacement removes the project from the device, its keys and pins with it, and the link is then a
first sight (15.3, 15.7).

**Repair.** A keyring that passes every check but one is a repair case when the one is this: at an
epoch e from `live` up and below the device's pin, the chain lists another key than the device's
held key K_e, while a page or head the device opened earlier, which it holds by hash, listed K_e
there. The chain has changed under the device. If K_e opens a served row stored at e and the listed
key opens none, a member sealed a wrong key, which would cost a fresh device or a joiner the history
at e: a device that may switch follows the keyring, keeps K_e, and makes a repair, a forward switch
(15.10.5) of kind repair whose head lists K_e at e; a device that may not switch follows it the same
way, keeps K_e and waits for a repair by a member who may. If the listed key also opens a served row
at e, two keys have stood at e, which only a server fault can bring: that is a fork, never a repair, so
that two devices cannot repair each other back and forth. When no served row is stored at e, a wrong
listed key at an epoch a signed entry reached fails the verifier check of 15.10.2 on every device,
which is detected, not repaired: the device does not follow that keyring and self-heals (below); at
an epoch no signed entry reached, the held key wins and the device repairs, since no row is at
stake. Devices that took the wrong key as listed take the right one from the repair. Below `live`
the device keeps its held key and repairs nothing, since no served row is read there. A repair is
allowed once per wrong listing it corrects, outside the daily cap and apart from the compromise
exemption (15.10.5), with no daily number: its request names in clear the epoch e and the
`keyring_hash` of the head whose listing it corrects, and the server refuses a second repair of that
listing with 409 `KEY_CHANGE_TOO_SOON`. Each repair is tied to the listing it corrects, not to a
count. A gap marker is never a repair case: a skipped key comes back by a gap fill (below).

The test reads the rows the server serves stored at e (the clear epoch of a v2 pair, the stored or
default epoch of a v1 row) and tries each under K_e and under the listed key: the one place a device
tries two keys on a row (15.10.3). A row "opens" under a key when it passes every check of its
reader there, the commitment of 15.8 for a v2 pair and the `kep` check of 15.10.1 for a v1 row
included; from the F2b floor it must also carry a roster member's valid signature, so a row the
server forged under the listed key does not count. Before the F2b floor no row is signed: a holder
of the listed key colluding with the server can serve a row sealed under it, and the repair becomes
a fork, which keeps the device on its keys and asks for a link, but never makes it take the listed
key.

A device never accepts a repair that reverts one it made or followed: at each epoch a repair set,
it keeps the key that repair replaced (15.10.3), and a chain that lists that key there again is a
fork and refused, whatever it opens.

**The boxes.** K_m reaches the members who stay in the box of 8.6: ephemeral X25519 and
ML-KEM-768 to the recipient's two public keys, HKDF-SHA256 over both shared secrets, then
XChaCha20-Poly1305; context `counted-rotate-v1`; plaintext
`{"use":"rotate","project":"<uuid>","to":"<recipient>","key_epoch":<m>,"key":"<base64 of K_m>"}`
with the fields step 1b adds to it (`min`). `to` is the recipient account's uuid for an account
member, as in 8.6, and for a link-only member's device the string `device:` followed by the device
id its roster member entry names, in the 36-character lower-case hyphenated form; a reader refuses
any other form of it. The prefix keeps the two forms apart, so a box to a device is never read as a
box to an account whose id has the same bytes. A recipient opens a box only if `to` is its own
account, or, on a link-only device, that device's own id in this form. A box carries K_m only: the
older keys come with the keyring. The recipients are:

- before the F2b floor, every account member whose directory entry, sealed at epoch n, opens under
  K_n and names exactly the keys the server serves for it (8.6). A switching device boxes only to
  entries sealed at the current epoch;
- from the F2b floor, every member of the signed roster, each to its box key (below), the member's
  own signed statement, its entry carrying a vouch or a join tag that verifies (15.8.3): no directory
  entry is read or checked for it, and no member whose entry is valid is left out. A link-only member's device publishes its box key, an X25519 key
  and an ML-KEM-768 encapsulation key, in its roster member entry next to its signing key (step 1b).
  The member entry of a link-only device also carries `fetch = SHA-256("counted/v2/box-fetch" || fetch_secret)`,
  `fetch_secret` being 32 random bytes the device draws once and keeps. The server stores a device's
  box under its `fetch` value and its `box_key_hash` (below), in clear, and serves it only
  to a request that presents `fetch_secret`, since a link-only device has no session: a removed
  member or an old link holder, who know the device id from the roster, cannot poll its boxes. If
  two member entries of link-only devices name one device id or one `fetch` value, the first in signed
  roster order counts, the later one is ignored and shown to the members as a conflict, and a
  removal of either proceeds (wording of these entries, review 2026-12-09).

**The directory across a switch.** The switching device writes under K_m, in the same commit, the
directory entry of every member it boxed to: the account and the two public keys it checked in that
member's entry under K_n, at epoch m (`kep` m in a v1 entry). It vouches only for what the member's
own entry said at n (8.6). Without this, two switches close together, which a compromise commit
exempt from the cap can bring (15.10.5), would strand a member: the first switch
clears the entry, the second boxes only to entries sealed at the current epoch and deletes the first
box, and the member is left with neither. The member's own device writes its entry again from its
next project open, as 8.6 says, replacing this one.

**Directory versions.** The server keeps, on each membership, a clear counter that every write or
clear of that member's directory entry moves up by one, and serves it with the entry. A key change
names the version it read of every entry it reseals (the members it boxes) and of every entry it
clears (those that did not check at n, 8.5); if one has moved, the commit is refused with 409
`PROJECTS_MOVED`, and the device reads the directory again. Without the cleared ones, a member who
wrote a valid entry while the commit was staged would have it cleared with no box, and be stranded.
Only the entries a commit names are compared, so a member's write of an entry it does not name
cannot hold back a commit, and a removal names no entry of the membership it deletes.

**The hold.** While a staged commit (15.10.5) names a project, the server holds the routine writes
(a member's own entry from a project open) of the entries that commit reseals, and only those;
several staged commits on one project share one queue (above). A
write of an entry it clears is never held: it applies at once and moves its version, the commit is
refused with `PROJECTS_MOVED`, and the device reads the entry and boxes that member. A held write is
not refused: it is answered as written and queued, at most one per membership, a later one replacing
it, and the server keeps serving the entry as it was. When the staged commit ends the queue is
settled: at its expiry, or when a new start discards it, every queued write is applied as sent, each
moving its version; at its commit, a queued write sent with the key the commit replaced is dropped,
and its member's device writes the entry again under K_m from its next project open, as after any
switch, the commit having resealed it already. A compromise commit's own entries are not held, and
they move their version. So no staged commit holds a write past its own end, a new start ends the
previous one, and an account that starts again and again delays a member's write by at most an hour
and refuses none. The other ways out were weaker: holding only the named entries without the queue
still refuses every member a switch boxes, a release required at restart still refuses for an hour
per start, and a start carrying every box moves bytes without ending the hold. The freeze of 8.5,
which only a removal's admin sets (15.10.6), keeps answering 409 `PROJECT_ROTATING`; after its
commit the membership it deleted no longer exists, and a request from it, made with K_n's token,
gets 403 `PROJECT_KEY_ROTATED` (8.1).

Without the comparison, an admin who read a member's entry before that member's compromise commit
wrote a new one, in a project the member cannot switch, would commit after it and box K_m to the
keypair the thief holds; without the hold, routine opens would refuse a large commit again and
again.

**From the F2b floor.** The directory reseal, the directory versions and the hold above are the
rules before the F2b floor. From it a switch boxes every member to its roster box key and neither
reads, checks, reseals nor clears a directory entry for it: the entries sealed at n stay readable
through the keyring, and their members write them again at m from their next open, as claim labels.
No directory version is compared and no directory entry is held: coverage, judged at the start of a
commit, takes their place, and a member's roster write during a key change is held and its rotation
entry signed at commit (above), so that write refuses nothing. The rules below are frozen with
step 1b. Before the F2b floor only admins switch, nothing from Box keys to Invariants applies, and
the residual of 15.10.9 stays.

**Box keys.** An account member derives, for each project it belongs to and an index i counted from
0:

```
okm = HKDF-SHA256(ikm = master key, salt = "counted/v2/box-key", info = field(project id) || field(u32_be(i)), L = 96)
```

the X25519 private key from `okm[0..32]` (clamped as in RFC 7748) and the ML-KEM-768 key pair from
the seed `okm[32..96]` (d then z, FIPS 203), and publishes the two public keys, with i, in its
signed roster member entry. A link-only device draws a fresh pair where an account member takes the
next index. A box key is named by `box_key_hash = SHA-256("counted/v2/box-key-hash" || field(X25519
public key) || field(ML-KEM encapsulation key))`, which the member registers with the server as its
**box-key record**: the project, the membership or device and the two public keys, in clear, signed
as its roster member entry is (step 1b) and written in the same request as that entry. The server
verifies the signature against the signer's public key it already serves (the account's project
identity key, in a compromise commit the new one the revocation of that same commit names, or the
signing key a link-only device registers with its first record, step 1b) and refuses a record that
does not verify (400 `SIGNATURE_INVALID`) or names another membership, so no member can register a
key for another or a hash its own record does not carry. A device boxes a key, in a switch, a
self-heal or a rescue, only if its record verifies against the signer's current, unrevoked key in
the device's own verified roster (the account's project identity key that no compromise revocation
replaced, the new one a revocation names from that revocation on, or the device key named in that
device's roster member entry), for a membership instance no verified removal entry deleted, whose
member entry carries a vouch or a join tag that verifies, and its hash is not
burned. A record signed by a project identity key a compromise revocation replaced gets no box, even if the
server serves it. A record the server serves that fails this gets no box; if the server counts it
for coverage the commit is refused (`BOXES_MISSING`), a delay a hostile server can cause anyway. The
server's own check of a record keeps out garbage, never a record it forged itself. The key is bound
to the project, so it opens nothing in another project and nothing under the account's own keys. The
master key changes with a compromise rotation and with a completed reset (7.5). A compromise commit
publishes the box-key records of the new master key for every membership and burns, at commit, every
registered box key of the old one, so a commit staged before it that boxes an old key is refused
(409 `BOX_KEY_UNKNOWN`) and boxes the new key instead or leaves it to a rescue; a completed reset
burns the account's registered box keys on the server, and the owner publishes new ones as a link
brings each project back. So no box goes to a key derived from a master key the thief held. A box
key changes only when it is burned (below): the member then publishes the next index.

**A link-only device's index** (decided by the owner on 2026-12-09, backlog 37.29): its `u32_be(i)`
is a counter from 0 that moves by one at each replacement, as an account member's, its pair still
drawn; so a server that replays a replaced key's record meets the index check as well as the burn.

**Coverage.** A commit carries exactly one box for each box key registered in the project when it
started (a one-project key change starts first too, above): a key superseded since by its next index
still counts, a burned key (below) never, and a key registered after the start gets a rescue box. A
removal leaves out the instances it deletes. The server refuses a commit that lacks a box for a
registered key with 409 `BOXES_MISSING` and the hashes, and one that boxes a hash not registered,
burned or named twice with 409 `BOX_KEY_UNKNOWN` and those hashes. `box_hash =
SHA-256("counted/v2/box-hash" || field(ephemeral) || field(kem_ct) || field(nonce) || field(ct))`
over the four columns a box is stored as (`rotation_boxes`,
[`20261103000001_project_rotation.up.sql`](migrations/20261103000001_project_rotation.up.sql)); the
signed rotation entry binds both hashes of every box, so a device knows which box the signer sealed
to it and the server cannot swap one.

**Membership instances** (decided by the owner on 2026-12-09, backlog 37.26): coverage, the box rule,
removals and burns name membership instances (15.8.3), so a member removed after the gate who joins
again is a new instance that devices box and the server requires, and the genesis reads deletions
by instance (above).

**Rescue.** A device that holds K_m and presents its token may post, at the current epoch m, a box
of K_m to a box key it may box (above). A device holding K_m posts one on its own at its next sync
for every such key that has no box it can see, and, once per notice, for every such key a
cannot-open notice at m names, once it has verified the notice's signature, even when a box exists.
A device that holds no K_m once it has tried every box addressed to it at the current epoch m posts
a **cannot-open notice**, a signature over `field("counted/v2/cannot-open") || field(project id) ||
field(u32_be(m)) || field(box_key_hash)`, its own `box_key_hash`, with its device signing key (a
link-only device's being the one it registers with its first record) and sent with its session, or
by a link-only device with its `fetch_secret`. The server verifies the signature (400
`SIGNATURE_INVALID`), refuses a notice at another epoch (409 `KEY_EPOCH_NOT_CURRENT`) or for a hash
that is not the sender's (409 `BOX_KEY_UNKNOWN`), and keeps one per device and epoch, a later one
replacing it. So a bad box, from an insider to a link-only member or from an admin's removal to a
member below `live` that cannot self-heal, never blocks a rescue. A rescue box needs no signature
and is not a key change: no cap, no admin, no signed entry. The switch rule checks its content like
any candidate's, so a bad one costs a trial, and a device tries every box addressed to it. The
server refuses a rescue box at any other epoch (403 `PROJECT_KEY_ROTATED` for an older token, 409
`KEY_EPOCH_NOT_CURRENT` otherwise) and to a hash not registered or burned (409 `BOX_KEY_UNKNOWN`),
and keeps at most one per sender and recipient key and epoch, a later one replacing it.

**Burned keys.** A box key is burned by a completed reset or a compromise commit (above), by a
removal, which burns every box key of the memberships it deletes, or by its member when it replaces
it. The server refuses every box to a burned hash from then on (409 `BOX_KEY_UNKNOWN`). Burns are
pinned facts (15.10.7), and a device pins every burned hash it sees,
the box keys of every membership a verified removal entry deleted and those a verified compromise
revocation names included: it never boxes a burned hash, nor an index of a member lower than the
highest it has seen in that member's records. A removal entry names the memberships it deletes, and
a compromise revocation the box-key hashes the compromise commit burns, in their clear signed
fields, so every device pins both, a member stranded below them included.

**Detection.** A device does not follow a key change it cannot verify: a box that does not open, a
key whose verifier is not the V_m the entry binds, a head or a page that fails 15.10.2 (the check of
every listed key against the V_e of its signed entry included), a chain of entries that does not
complete, or a head the server does not serve. It keeps its keys and its pin and tries its other
candidates (rescue boxes, a link). It does not try to prove who is at fault: no deployed system
proves that an insider sent bad keys to a shared-key group (15.10.9, prior art).

**Self-heal.** An account member who may switch, and could not follow the project's current epoch m
for a reason above other than an entry chain that does not complete (below) once it has tried every
candidate at its sync, makes its own forward switch on
its own authority, as an MLS member rejoins (RFC 9420 §16.12): a key change of kind self-heal to a
fresh K_{m+1}. No proof is needed. Let h be the newest epoch whose key it holds and for which the
server holds a verifier and a head, so that every device holding the same keys picks the same h
(review 2026-12-09). It first verifies
the signed entries from its pin up to m (the chain walk above), and takes from the verified entry of
m the `live` and the head hash it moves from, so a server that serves another `live` or an older
head is caught. The server accepts a self-heal on the member's session together with K_h's token,
matched against the previous verifier of epoch h (8.1), h being at or above the current `live`, only
if the member did not sign the entry of m and the gap run is exactly h + 1 to m, and
refuses it otherwise with 409 `SELF_HEAL_REFUSED`; one that does not move from the current epoch
gets 409 `KEY_EPOCH_NOT_CURRENT`. A member thus commits at most one self-heal per epoch. A reset member, which
holds no key, and a stolen session without a key cannot self-heal. A self-heal is never refused by a
cap and sets the project's last change time. The V_h token and the rule against self-healing from
one's own epoch keep it from being a way around the daily cap (15.10.5): it starts from a key the
member held, marks every epoch above it as a gap, and never follows the member's own change, so a
member that labels a switch a self-heal only leaves the epochs above its key gapped until a fill.

Its head of epoch m + 1 is built from the head of h: the newest head the member opened, whose bytes
and clear a, `prev` and `live` it keeps (15.10.3), or, failing that, the one the old-head fetch
below serves. It lists that head's entries, K_h at h, and one gap range marker (15.10.2) for h + 1
to m: the **gap run**, one epoch or many, since an attacker can poison m - 1 and m in a row while
members are offline. Its `live` is the one the verified entry of m binds. If the head of h and the
new entries fit in 512, the new head carries the `prev` of the head of h; otherwise the head of h is
the closed page, which the server adds to its closed pages, and `prev` names it (the entry in clear,
above). Its signed entry names m and the head hash of m as its previous epoch and hash, the gap run,
and the failure notice. Its boxes follow the coverage of any key change (above), the keys registered
at the start of its commit: it verifies their records against the roster it reads from the clear
fields of roster entries (above), across the gap, and the server checks coverage as for any
commit. A self-heal publishes no key: its head is sealed under its own fresh key and lists only keys
its author holds, and its boxes go only to keys it verified.

**When the entry of m does not verify.** A self-heal answers a key change whose entries verify and
whose content does not: a box, the key, the head or a page. It never answers an entry chain that does
not complete (an entry missing or unsigned, a gap or two entries at one roster sequence, a signer
outside the roster, revoked or without the role, a hash, a `live` or a gap run's start that differs), the entry of m
included. The honest server makes every one of those checks at commit, against the clear roster and
heads it stores (the entry in clear, roster position, above), so a chain that fails them was served
by a server that forked, inserted or rolled back the roster; a self-heal would be signed on top of
it, and every device that walks down from the self-heal would meet the same entry and refuse the
self-heal as well. The device keeps its keys and its pins, shows a server fault, tries again at each
sync, and offers the replacement from a new link of the fork rule (above), as an MLS member that
cannot process a commit adds itself back or the group is started again (RFC 9420 §16.12). A roster
or a `key_epoch` below the device's pins is a server fault (15.10.7). A device behind a
self-heal follows it as any key change: its walk from m + 1 crosses m and every epoch down to its pin
on the clear entries, with no key of them; a key it holds at an epoch of the gap run stays held and
is posted as a gap fill, and one it holds at or below h must equal the listing, byte for byte.

**Gap fill.** A holder of the current key K_c who also holds the key of an epoch e that a gap marker
covers, a link-only member included, posts a **gap fill**: a pair in a project-key slot of its own,
label `counted/v2/keyring-fill`, sealed under K_c with AAD `field("counted/v2/keyring-fill") ||
field(project id) || field(u32_be(c)) || field(u32_be(e))` and no `rev`, plaintext
`{"use":"fill","project":"<uuid>","epoch":<e>,"key":"<base64url>"}`, keys in this order, no
whitespace, unpadded, sent with K_c's token. It is not a key change and moves no epoch: no cap, no
admin, no signed entry. A device takes the key of a fill only for an epoch its chain marks as a gap,
and only if the key's verifier is the V_e the counted entry of e binds (before the
first signed entry, the previous verifier of e the server serves, the evidence of check 4 before the
floor). It
reads fills through the keyring like rows, from f up, `live` not applying, since each is checked
against V_e. The server refuses a fill for an epoch no recorded gap run contains with 409
`NOT_A_GAP`, and keeps one per sender (account, or link-only device by its `fetch` value) and epoch,
a later one replacing it; a device tries each. A fill never touches a page, so closed pages never
change and a gap in a closed page is filled the same way; the next switch by a member who knows the
key lists it in place of the marker. Rows a link-only member alone wrote at a gapped epoch come back
when it fills that epoch.

**Old heads.** From the F2b floor the server keeps every head by its `keyring_hash`, not only the
current one. The old-head fetch is a fallback for a member that no longer has the bytes of its
newest head: the request names the project id and the epoch e and carries the token of 8.1 for K_e;
the server matches it against the previous verifier of e and answers the head pair the signed entry
of e names, with its clear a, `prev` and `live`. A request for an epoch with no kept head, every
head written before the F2b floor included, or whose token is not the verifier of e, gets 404
`KEYRING_HEAD_NOT_FOUND`. The older token opens nothing else, and the request writes nothing.

**Failure notice.** A self-heal's entry carries a signed notice naming the first entry above h it
could not use (its epoch and head hash) and what failed; the server checks that the epoch lies in
the gap run and that the hash is the head hash it stores there. When no box was served or the head
was not served, the notice names the server; only a box that did not open, or a key that fails V_m
or a V_e, names that entry's signer. It is the self-healer's word, not a proof: no device acts on it
but to show admins, in the signer's cases, "<member>'s key change did not reach <member>", so they
can remove a member who keeps doing it (15.10.6). There is no automatic sanction.

**Invariants**, from the F2b floor. C1 convergence, against a server that delivers what it stores:
every honest account member who may switch can always reach a head whose key it holds and that every
honest member can open after the next rescue or gap fill: it follows, or it self-heals from its
newest head, and every key it skipped comes back by a fill from any holder; a member whose box does
not open, a link-only member or one below `live` included, gets a rescue from any holder after its
cannot-open notice; and the chain walk needs no key of the epochs it crosses, since roster entries
are signed in clear. C2 no removed party gets any key after its removal: a device boxes only keys
whose record verifies against the signer's current, unrevoked key in its own verified roster, read
in sequence with no gap, for memberships no verified removal deleted, and a removal burns the box
keys of the memberships it deletes. C3 nothing a self-heal or a gap fill publishes exposes a key: a
fill is sealed under the current key and carries only a key of an earlier epoch. C4 coverage: every
committed key change carries exactly one box per box key it must cover, and the signed entry binds
every box's hash. C5 a burned box key, every box key of a removed membership included, is never
boxed to again, across restores. C6 from the commit on, K_n's token opens nothing but the old-head
fetch and, for a self-heal, the match against V_h.

No key exchange in a switch is classical-only: the boxes are hybrid, and the keyring is symmetric
under 256-bit keys.

**What a switch leaves in place.** Other members' escrow rows, which name epoch n, are kept, where
8.5 clears them: a fresh device of theirs fills its empty slot from the row and then follows its
box, and their devices replace the row with K_m when they adopt the box. Their directory entries
sealed at n are, before the F2b floor, replaced by the entries the switching device sealed under K_m
(above); an entry that did not check at n, and so got no box, is cleared as in 8.5 and written again
under K_m from its member's next project open. Claim labels, payment-method copies and badge copies
(`account_projects.distinctions_ct`, which 8.5 clears) are neither rewritten nor cleared: they stay
readable through the keyring, and their owners' next save writes them at m (badge copies decided by
the owner on 2026-12-08); once the project has a manifest, the commit also writes the tombstones of
those of an account the server reports gone by a reset or an account deletion (15.2, backlog 0.145
(b)). Pending invitations, which box K_n, and older rotation boxes are deleted as in 8.5.

#### 15.10.5 The forward switch: one staged commit

**What one project's switch writes.** The new verifier `SHA-256(claim_token(K_m))`, the old one
joining the previous verifiers (8.1); `key_epoch` = n + 1, compared and set; the new head of epoch m, and the old head
as a closed page when it was full (15.10.2); the switching account's escrow of K_m; before the F2b
floor, the directory versions of the entries it reseals or clears, compared, the switching account's
directory entry under K_m and the directory entry of every member boxed to, resealed under K_m, with
one box per recipient (15.10.4); from it, one box per registered box key and nothing in the
directory (15.10.4); one history entry under K_m with its actor inside the payload, as in 8.5; once
the project has a manifest, that manifest written again under the key derived from K_m (15.8), as
every key change of 15.10 writes it in its commit, a self-heal included; once the project has a manifest, the tombstones 15.10.4 writes for an account the server reports gone, each a write of its slot compared as 15.2.1 compares one (the `rev` of a payment-method copy's open, backlog 0.160); from the F2b floor, the signed rotation entry
with its confirmation tag (15.10.4). No row is read, rewritten or frozen: members
keep writing at epoch n while the switch is staged, and those rows stay readable through the
keyring. A request with K_n's token gets `PROJECT_KEY_ROTATED` from the commit on.

**Who may switch.** An account member, with a session and the current key's token, in a project
that is neither read-only nor demo:

- until the F2b floor, an admin of the project only (8.4). The role is the server's check, not a
  cryptographic one. The floor, not the release of the F2b build, ends this: until every client the
  server admits checks signed rotation entries, a switch by any member would be followed on the
  evidence of check 4 alone;
- from the F2b floor, any account member. The switch is then also a signed rotation entry (15.10.4),
  which a device checks before it follows. A self-heal also needs a token matching a previous
  verifier V_h with h at or above the current `live` (15.10.4).

A link-only member, who has no session for the server to check, may not switch until closed
projects (14.6); it gets its boxes (15.10.4) and follows. A project with no account member, all its
members link-only, therefore cannot switch, and 14.3 lists it with the projects without an admin.

The server refuses every forward switch until `floor_reached(F2A_FROM)`, since below it an admitted
client would show rows under older keys as junk, and behind a server switch that is off by default;
both refusals answer 409 `FORWARD_SWITCH_OFF`. A project's first forward switch cannot be undone for
that project: turning the switch off stops further switches, not the reading of the keyring.

**At most one switch a day.** The server refuses a forward switch of a project whose last committed
key change is less than 24 hours old by its own clock, with 409 `KEY_CHANGE_TOO_SOON`. This bounds
what one member can force on a group, each switch costing boxes and a push; it is not a device rule,
and a hostile server can ignore it. The refusal is never a 429: shipped clients take a 429 for "not
answered" and retry on their own (`refused_for_good` in
[`queue_replay.rs`](packages/ui/src/common/queue_replay.rs), `refused_or_later` in
[`write_fresh.rs`](packages/ui/src/common/write_fresh.rs), `answered` in
[`rotation_flow.rs`](packages/ui/src/rotation_flow.rs)), so a capped switch would be sent again for
up to a day as if the server were busy. A 409 with its own code is an answer, and the device lists
the project as not switched. The exceptions:

- **The compromise commit** (below) is exempt only if that project had no exempt key change in the
  previous 24 hours and the account's last compromise rotation (`retired_generations.created_at`,
  reason compromise) is more than 24 hours old. Without it, a project another member switched in the
  24 hours before the compromise rotation would keep, for up to a day, a key boxed to the keypair
  the thief holds. **The give-back.** A recovery with the recovery key, or a completed reset without
  it (7.5), gives back an exemption only for an exempt change made before that event by this same
  account, and at most once per such change: the account's, if its last compromise rotation is such
  a change, and a project's, if that project's last exempt change is. An exempt change made with a
  given-back exemption consumes it again, and nothing is ever given back for it; nor for a change
  another account made. A thief who replaced the account's keys first and used them leaves the owner
  neither capped nor at a key the thief can reach. This closes the loop: each give-back spends one
  exempt change that has never been given back and makes one that never will be, so per project and
  per account at most one exempt change in any 24 hours rests on a give-back, however many
  recoveries or resets run. After a recovery the device holds every project key and uses the
  exemption at once. After a reset it holds no key of a project the thief switched, since the new
  keys open none of the old escrow rows (7.5): the given-back exemption serves only once a member
  sends a new link, and lasts until then. Counted per project as well as per account, the rules let
  any number of accounts force at most three ordinary forward key changes of one project in 24
  hours: one ordinary, one exempt and one on a given-back exemption; repairs (one per wrong
  listing), removals (an admin's, each with its freeze and rewrite) and the self-heals (one per
  member per epoch it moves from, never from its own, 15.10.4)
  are tied to their events and come on top. **Invariant**: from an exempt commit and its follow-ups
  on (step 3), no project the account may switch is still at a key its old keypair could reach, but
  those whose exempt change another account used in the previous 24 hours, which the device lists.
- **A repair** (15.10.4) is allowed once per wrong listing it corrects, with no daily number.
- **A self-heal** (15.10.4) is never refused by a cap, and sets the project's last change time; its
  V_h token and the rule against self-healing from one's own epoch keep it from being a way around
  the cap.
- **A removal** (15.10.6), a commit that deletes at least one membership, is never refused by a cap:
  a member being removed loses the key now, and each removal costs its admin the freeze and a
  rewrite of every row. Its commit is still a key change and sets the project's last change time,
  so an ordinary switch waits 24 hours after it: a removal that left the clock alone would let an
  admin follow every removal with an immediate switch.


**A compromise rotation and its switches in one commit.** The compromise rotation of 7.5 and the
switch of every project the account may switch are staged, then committed in one transaction:

1. **Drain.** While it still holds the old keypair, the device opens and adopts every rotation box
   addressed to the account. The server refuses the commit with 409 `BOXES_PENDING` while one
   remains.
2. **Start.** The device asks for a staged commit; the server draws its id and records the account
   and the time. An account has at most one staged commit, and a new start discards the previous
   one.
3. **Stage, in parts.** Each part is one request whose body stays within the byte budget the
   conversion already uses (768 KiB, under nginx's 1 MiB request limit). For each project it lists
   the id, the expected epoch n, the writes above and the escrow wrapped under the new master key;
   before the F2b floor, the directory versions it names and the directory entry naming the new
   keypair; from it, nothing signed, its roster entries being signed at commit (step 4). A project
   appears in one part; a part sent again for it replaces it. Staged parts are served to nobody and
   change nothing. The server bounds the total one staged commit may hold in bytes, never in
   projects, so that many small projects and a few large ones meet one limit; the value is set at
   build (500 projects of five members, with the directory entries of 15.10.4, come to about 10 MB).
   A part that would take the total past it is refused with 413 `STAGED_TOTAL_TOO_LARGE`. The device
   commits what it staged, then switches the rest in follow-up commits, each with no account part,
   all within the hour after the start; they share the commit's exemption from the cap.
4. **Commit.** One request names the staged commit, carries the account part (the compromise
   rotation request of 7.5: the master key wrapped under the new password key, both new public keys
   and their wrapped private halves, and the escrow rows of the memberships it does not switch
   wrapped again under the new master key) and lists the staged projects. Before the F2b floor it
   also carries, for every membership the account does not switch in this commit, follow-ups
   included, a directory entry naming the new keypair under that project's current key, with that
   project's expected epoch and the version of the account's own entry it replaces, so that a later
   switch by another member boxes nothing to the old keypair. From the F2b floor it carries instead,
   for every membership it does not switch, the box-key record of the new master key, and the commit
   burns the old records (15.10.4). The device signs each project's roster entries at commit,
   against the roster head it reads then, in this order, each chained to the one before: the
   compromise revocation, naming the new project identity key, its trailer signed by the recovery
   signing key the roster binds (15.8.4); the committing device's new certificate under that key,
   with its member entry carrying the new box key and the next `c_P`; the box-key record of the new
   master key, signed by the new project identity key; then, for a staged project, the rotation
   entry, signed by the committing device under its new certificate, with its tag. In a project whose
   roster binds no `c_P` for the account, or when the user has no recovery key, no revocation is
   written there: the account's instance ends and re-joins as 15.8.4 says (R4). The revocation revokes the device's old
   certificate, so a rotation entry with no new certificate between would fail every signer check.
   It sends them in commit parts within the byte budget, before the request that commits. A staged
   project whose roster head moved before the transaction is set aside to a follow-up, as one
   refused for coverage is; for a membership it does not switch, a revocation and record whose head
   moved are signed again and written after the commit, the server's burn at commit not waiting for
   them. In one transaction the server checks that every project named, switched or not, is still at
   its expected epoch and every directory version named still current, that the account may switch
   every staged one, and that the staged list and the follow-ups the device announces cover every
   membership the account may switch but the capped ones (409 `MEMBERSHIPS_MISSING` with the project
   ids otherwise). From the F2b floor a staged project refused for coverage (`BOXES_MISSING`,
   `BOX_KEY_UNKNOWN`) is left out of the transaction and listed with the projects the account could
   not switch, instead of refusing the whole commit. Then it applies the account part as 7.5 does,
   every switch and every directory entry. All or nothing: if a project moved in between, nothing
   applies, the answer is 409 `PROJECTS_MOVED` with the ids of the projects that moved, and the
   device follows them (by the box sent to the keypair it still holds), stages their parts again and
   commits again.
5. **Expiry.** A staged commit and its parts expire one hour after the start, as the freeze of 8.5
   does, and are deleted. A part, a commit or a follow-up after that, or naming a staged commit a
   new start discarded, is refused with 410 `STAGED_COMMIT_EXPIRED`, and the device starts over.

From an exempt commit and its follow-ups on there is no moment where the account has its new keys
and one of the projects it switched still the old one. The projects it could not switch (no admin
role before the F2b floor, a project without an admin or without an account member, capped because
its exempt change of the day was used, read-only or demo) keep their key; the device lists them. A
switch outside a compromise, an admin changing one project's key or from the F2b floor any account
member, is the same commit with one project and no account part.

**Refusals.** Frozen with step 1b, beside `PROJECT_KEY_ROTATED` (8.1), `PROJECT_ROTATING` (8.5),
`BOXES_PENDING` above, and 400 `INVALID_PAYLOAD` and 400 `PAYLOAD_TOO_LARGE` (15.10.2):

| Answer | When |
| --- | --- |
| 409 `KEY_EPOCH_NOT_CURRENT` | a v2 write under a project key names an epoch that is not the project's `key_epoch` (15.10.1), a rescue box or a cannot-open notice at another epoch, or a self-heal that does not move from the current epoch (15.10.4) |
| 409 `PROJECTS_MOVED`, with the project ids | a commit names a project no longer at its expected epoch, or a directory version that moved |
| 409 `KEY_CHANGE_TOO_SOON` | a key change the daily cap or an exemption's limit refuses, or a second repair of one listing |
| 410 `STAGED_COMMIT_EXPIRED` | a part, a commit or a follow-up after the hour, or for a discarded staged commit |
| 413 `KEYRING_PAGE_TOO_LARGE` | a keyring page whose decoded `ct` passes `MAX_PAYLOAD_LENGTH` (15.10.2), told from nginx's own 413 by its code |
| 413 `STAGED_TOTAL_TOO_LARGE` | a part that would take a staged commit past its byte bound |
| 409 `BOXES_MISSING`, with the hashes | from the F2b floor, a commit without a box for a box key registered at its start (15.10.4) |
| 409 `BOX_KEY_UNKNOWN` | a box to a hash not registered, burned or named twice, with those hashes; a cannot-open notice for a hash that is not the sender's (15.10.4) |
| 409 `SELF_HEAL_REFUSED` | a self-heal from an epoch its member signed, without a token matching a previous verifier V_h with h at or above `live`, or whose gap run is not h + 1 to m (15.10.4) |
| 400 `SIGNATURE_INVALID` | from the F2b floor, a roster or rotation entry, a box-key record or a cannot-open notice whose signature does not verify, or a revocation whose recovery signature does not (15.10.4, 15.8.4) |
| 409 `NOT_A_GAP` | a gap fill for an epoch no recorded gap run contains (15.10.4) |
| 404 `KEYRING_HEAD_NOT_FOUND` | an old-head fetch for an epoch with no head, or with a token that matches no previous verifier of it (15.10.4) |
| 409 `ENTRY_MISMATCH` | from the F2b floor, a signed entry whose clear fields differ from what the server stores or computes (a rotation entry whose m is not n + 1 included), a head whose `prev` names no page it holds or a page whose epoch is not the head's first epoch a, a roster write that does not extend the roster head, with that head, a second genesis or one whose named and omitted memberships are not exactly those the server stores, a format entry whose `min` is not one above the counting one before (15.5.1), a revocation whose revealed recovery signing key does not match the stored `c_P`, a member entry that moves `c_P` without the previous key's signature (15.8.4), or an entry whose signer's certificate does not count or who lacks the role (15.10.4) |
| 503 `NOT_DURABLE`, with `Retry-After` | a pinned fact while the database cannot make it durable on a synchronous receiver (15.10.7, A1) |
| 409 `PINNED_WRITES_FROZEN` | a pinned fact while the operator freeze after a recovery holds (15.10.7, A4) |
| 409 `FORWARD_SWITCH_OFF` | a forward switch below the F2a floor or with the server switch off |
| 409 `MEMBERSHIPS_MISSING`, with the project ids | a compromise commit whose staged list and follow-ups miss a membership the account may switch |

The one-hour expiry is frozen with them; only the byte bound on the staged total is set at build.

#### 15.10.6 A removal: the staged rewrite under a keyring

**A removal** keeps the staged rewrite of 8.5, freeze included, so that the live database holds no
row under a key the removed member held and that member's reach ends with the backups' retention.
f does not change. From the F2a floor the rewrite differs from 8.5 in these points:

- every row is resealed under K_m at m = n + 1, and in a project that has switched forward the
  commit stores m on every v1 row it swaps and leaves a set-aside row's stored epoch as it was
  (15.10.1);
- every payload that parses as a JSON object of a slot carrying `kep` is not resealed byte for byte:
  `kep` is written as m, in place or inserted before the closing brace as 15.10.1 says, every other
  byte kept, then padded again, as `reseal_removed` does for the removed participant's row (W2 of
  15.9.2 keeps `eid` and `slot`). A payload that does not parse is resealed byte for byte. Under v1
  the commit moves no `rev` for this: `rev` counts writes of a row's content (15.9.3), and the
  content is the same at a new epoch; the copy it replaces is below `live` and refused (15.10.2,
  15.10.3). Under v2 a reseal moves the epoch in the AAD and never `rev`, so every signature holds
  (15.4, 15.8);
- badge copies (`account_projects.distinctions_ct`) are restaged with the rows, where 8.5 clears
  them at its commit (`rotation_repository.rs`) and `ROTATION_TABLES`
  (`packages/shared/src/lib.rs:3065-3066`) does not list them, so none is left below `live` and no
  member has to show its badge again (decided by the owner on 2026-12-08); once the project has a
  manifest, the claim labels and payment-method copies of the members who stay are restaged too, and
  the commit writes the tombstones of the removed member's three and of any account the server
  reports gone by a reset or an account deletion (15.2, backlog 0.145 (b));
- once the project has a manifest, the commit writes it again under the key derived from K_m
  (15.8);
- in a project that has a keyring, the commit writes the head of epoch m (15.10.2), whose chain
  lists every key up to m - 1, with `live` m. It is sealed under K_m, which the removed member never
  gets. A project that has never switched forward gets no keyring, since
  every row is now under K_m;
- `rotatedFrom` is carried over unchanged, without a new hash, in a project that has a keyring: the
  keyring is the evidence (15.10.4), and a device does not count the chain there (15.10.3);
- before the F2b floor, the directory entries of the members it boxes to are resealed under K_m and
  their versions compared (15.10.4); from it, its boxes cover the box keys of the members who stay,
  and the commit is a signed rotation entry of kind removal,
  signed by an admin, binding `live`;
- no cap refuses it, and it sets the project's last change time (15.10.5).

**Invariant.** After the commit every live row of the project, set-aside junk excepted, is under an
epoch the removed member never held, and no device opens a served row under an older one (`live`).
The older keys stay in the keyring for the stored epochs of the set-aside rows and for what devices
cached and queued.

#### 15.10.7 Pinned facts and a server restore

Decided by the owner on 2026-12-09 (backlog 37.28; Design A of docs/plans/roster-restore-options.md,
not in this mirror). A roster or key fact is acknowledged only once durable, and a rewind a device
sees is a server fault handled as a fork, never repaired by the protocol. There is no restore
marker, restore hold, carry entry, redo or jump: Certificate Transparency, Keybase and KEYTRANS
detect a log that went backwards and refuse it, and none repairs it.

- **A1. Pinned facts are acknowledged only when durable.** A pinned fact is anything a device pins
  and refuses to see lowered: per project, a roster entry, a box-key record, a key change commit of
  any kind (its `key_epoch`, verifier, head, closed page and burns) and a removal's deletions; per
  account, `amk_epoch` whenever it moves (after a compromise rotation, and from 0 to 1 on a routine
  password change, decided by the owner on 2026-12-09, backlog 0.48), an identity-key replacement,
  and the recovery verifier (review 2026-12-09). The server writes them only in a transaction that
  first reads `synchronous_standby_names` as not empty and `synchronous_commit` as `on` (never
  `remote_apply`: the `pg_receivewal` receivers report no apply position, so every commit would
  wait for good, backlog 0.134), and otherwise refuses with 503 `NOT_DURABLE` and `Retry-After`. Both settings
  follow a reload, which an open transaction sees at its next statement (measured on 2026-12-10,
  backlog 0.59), so the check holds only because neither is weakened but by a restart, which aborts
  the transaction: both are on the database's command line (`synchronous_commit` since backlog
  0.61), which `ALTER SYSTEM` and a reload cannot override, and the emergency lever of the
  operations track is that restart, never a reload or `ALTER SYSTEM`; it pauses pinned writes and leaves row writes alone. A key change start, which
  holds the project for an hour, is refused like its commit (backlog 0.58). **Facts the server
  applies later** (decided by the owner on 2026-12-09, backlog 0.47): the request that queues a
  recovery key replacement is a pinned write; a reset request is queued with no check, since no
  device pins it and the deletion hold it raises must not wait on the operator (decided by the owner
  on 2026-12-10, backlog 0.98); the application, a
  replacement promoted at a read once its 72 hours are up or a reset applied at the first sign-in of
  its new password after 72 hours, runs under the same check, and when the check fails it does not
  happen and nothing is refused: the fact stays queued for the next read or sign-in, which a reset's
  sign-in is told as still pending. Repostable writes
  (gap fills, rescue boxes, cannot-open notices, escrow) need no check, their senders posting them
  again. Enforcement is live before the server that writes the first pinned fact of 15.10, the F2a
  server, since keyrings and `key_epoch` pins start there (review 2026-12-09). A1 covers v1
  rotations and compromise password changes from the F2a gate, or earlier once the clients the floor
  admits are tested against 503 `NOT_DURABLE` and 409 `PINNED_WRITES_FROZEN`. Read on 2026-12-09
  (backlog 0.35): clients 3.4.0 to 3.5.1 show either refusal as an error and keep nothing, so A1
  covers them as soon as the server enforces it.
- **A2. A second failure domain: decided, not built.** As built, both synchronous receivers,
  `wal_a` and `wal_b`, write to the server's own disk, with the off-site push every 5 minutes, so
  losing that disk can lose up to 5 minutes of acknowledged pinned facts, which forks the devices
  that saw them (below). Decided by the owner on 2026-12-11 (backlog 0.33, after a benchmark in
  docs/research/reviews/, not in this mirror): both receivers move to Hetzner Volumes, one Volume
  each, and nothing of the synchronous WAL stays on the server's disk; the commit latency of a
  pinned write on a Volume is measured first, and both receivers streaming from their Volumes is a
  gate before the F2a floor. Both, not one: `synchronous_standby_names` lists `wal_a,wal_b`, which
  PostgreSQL reads as `FIRST 1 (wal_a, wal_b)`, so only `wal_a` acknowledges while it streams, and
  `wal_b` only once `wal_a` drops. One receiver on a Volume would not close A2: second in the list,
  every acknowledgement in steady state would still come from the server's disk; first, a drop of
  its receiver would hand the acknowledgements back to the server's disk without a refusal. A
  Volume keeps each block on three servers, in the server's Hetzner location; what the decision
  leaves is 15.10.9's.
- **A3. Append-only at the database.** Triggers refuse `UPDATE` and `DELETE` on roster entries, kept
  heads, closed pages, burned hashes and previous verifiers, except a `DELETE` that cascades from the
  deletion of a whole project or account recorded in the deleted ids in the same transaction (review
  2026-12-09). They also refuse an `UPDATE` that lowers a project's `key_epoch` or an account's
  `amk_epoch` (decided by the owner on 2026-12-09, backlog 0.49). No request moves an account's
  `amk_epoch` while a reset is pending unless it deletes the reset in the same transaction (a change
  from a session signed in at least 72 hours before the reset was requested, backlog 0.93; a recovery;
  a restore); any other goes through only if its password proof would cancel the
  reset under the age rule of 7.5, and then cancels it; otherwise it is refused (backlog 0.64). A
  reset found at or below the account's epoch is a fault: dropped, never applied, and its owner told.
  The recovery copy-back writes those
  tables only by appending. A whole-database replace defeats the triggers, and devices catch it
  under A5.
- **A4. The operator freeze.** A recovery that may have lost a tail writes a freeze row into the
  recovered database before the server starts (`scripts/wal-recover.sh`). Every pinned-write
  transaction reads it and refuses with 409 `PINNED_WRITES_FROZEN` while it is set, never holding a
  write, and an operator command clears it once the tail is recovered (the other receiver, the
  off-site copy) or declared lost. Row writes go on. During a freeze a compromise password change
  goes through at once and its key rotation waits on the device (7.5), but at `amk_epoch` 0, where
  the move to epoch 1 waits like any pinned fact (backlog 0.48). The end is the operator's act,
  and no device relaxes anything because of it.
- **A5. Devices have no restore mode.** A roster head below the device's pinned head or not extending
  it by hash, a `key_epoch` below its pin, or a head or `live` below what it opened is a server fault;
  so is, once the device holds a manifest pin for the project, a manifest it refuses or is not
  served, and an entry list or delta it refuses, its rows then shown flagged as unchecked (15.8.2);
  so, per account, is an `amk_epoch`, identity key or recovery verifier below what the device pinned,
  an account-level fault that never lowers an account pin. The device keeps its keys, pins and cache,
  writes nothing for that project (its writes under its pin are refused anyway), and shows a banner
  in two states: "Waiting", retried at every sync and resuming by itself if the server's roster later
  extends its pin, then "Ask for link", the replacement from a new link of the fork rule (15.10.4).
  For the account the second state, after the same 24 hours, points to Erase this device, whose
  escrow check names what erasing would lose: the erased device holds no pin and signs in as any
  fresh one, which cannot tell (7.5); for a keypair fault (15.8.1), past which no device signs in,
  it offers the compromise rotation, which writes a fresh keypair and ends the fault, its projects
  whose rotation boxes do not open waiting for a new link (15.10.8; backlog 0.117, 0.119, 0.123).
  It lists the facts it verified that the server lacks ("removal of X by Y", "Z made admin") as a
  one-tap "To redo" list for its user to make again after the replacement. It never redoes,
  re-uploads, carries or jumps. A write refused with 409 `PINNED_WRITES_FROZEN` or 503 `NOT_DURABLE`
  is shown as queued, with a clock, never as an error, and sent again by itself after `Retry-After`,
  the wait doubling up to 15 minutes since a project key change rereads and reseals every row.
- **A6. Rotation entries are consecutive.** With no jump and no redo, each rotation entry in roster
  order names a new epoch exactly one above the one before (15.10.4, counted rotation entries).

**Invariants.** IA1 (honest server): no pinned fact is visible to another session, or acknowledged,
before a synchronous receiver has flushed its WAL, and no pinned-fact row is updated or deleted but
by the cascade of A3; a restart can make visible a write that was waiting for a receiver, a residual
of the operations track that the drill of backlog 33.40 measures before enforcement. IA2 (any
server): a device's pins (roster head, key epoch, `live`, the manifest's (`e`, `mepoch`) in
lexicographic order, burns and its account's pins) never decrease, and it accepts a roster only if it extends its pinned head by hash. IA3:
rotation entries in roster order name consecutive new epochs, each premised on the one before, and
every listed key and fill at an epoch is checked against the one entry of that epoch. IA4: no
outcome of a device rule depends on an input the server alone can produce. IA5: the only failure
state is a server fault on the devices ahead of the server, reached only if a pinned fact was lost on
every failure domain, the runbook was broken, or the server is hostile; it keeps every local copy and
resumes by itself if the server returns to the chain. That no device produces an entry, a key, a box
or a write in reaction to a rewind holds for roster and key rewinds; rows at epochs the server still
holds keep the exact re-upload of the F2a plan.

**When a restore really loses entries.** Devices at or below the restored state notice nothing.
Devices that synced past it show the banner and the lost facts. With the freeze nothing is written
meanwhile, and if the operator finds the tail every device resumes untouched. Without it, or with the
tail gone, members behind write on top of the restored state and the split is permanent: the users
ahead replace the project from a link and make the listed facts again. A lost removal lets the
removed member's token work again at the restored epoch until an admin removes them again, which the
admin's device lists.

#### 15.10.8 What the server newly learns

- **Each project's keyring**: that it exists, and the number of its pages and the size of the head,
  so the number of epochs since the project's first forward switch, which `key_epoch` and the
  previous verifiers (8.1) already tell.
- **The epoch of every row**: in clear in a v2 pair, in front of the commitment inside the `*_ct`
  column, and stored for a v1 row. With the write times it already has, this tells which rows were
  written or edited since each switch, which the write requests already tell. The sealed `kep`
  adds nothing it can read.
- **Each project's last key change and exempt change times, and each membership's directory
  version**: when the project last changed its key and which account made its last exempt change,
  which the commits already tell, whether that change and the account's last compromise rotation
  were given back or rest on a give-back, which the recoveries and resets it serves already tell,
  and how many times each member's directory entry was written, which the writes already tell.
- **The combined commit**: N projects switching in one transaction together with one account's
  compromise rotation. The set is the account's admin memberships, all its memberships from the F2b
  floor, already in clear (12.2). What is new is that one event links them and names a compromise
  of that account as its cause, where rotations of 8.5 are separate; members of two of those
  projects see both keys change at the same moment. The directory entries the commit carries for
  the memberships it does not switch show which of its memberships it could not switch, which the
  roles in clear (8.4) already tell. That the commit used an exemption from the cap tells nothing
  beyond its cause.
- **The staging**: which projects one account is about to switch, for at most an hour, and the size
  of each part, which follows the number of members boxed. **The held writes**: the directory
  entries queued while it lasts, sealed as any entry, which the writes already tell.
- **Directory entries written by the switching device**: which members it boxed to, which the boxes
  already tell.
- **From the F2b floor, one box per link-only device** of a project, stored under its `fetch` value
  and its `box_key_hash`, in clear: how many link-only devices a project has, so far only
  inside the encrypted roster; and, since both stay the same, which boxes of successive switches go
  to one device, and the requests that fetch them.
- **From the F2b floor, box keys, signed entries, self-heals and old heads** (15.10.4): each
  member's box-key record per project, in clear, whose hash changes only when it is burned, and the
  signing key a link-only device registers with it, drawn per project so that it links none of that
  device's projects; the clear fields of every signed rotation entry (project, both epochs, both
  head hashes, a, `prev`, `live`, V_m, the box-key and box hashes, the kind, a removal's deleted
  instances, a self-heal's gap run), values or hashes of what it already stores, its confirmation
  tag, a MAC the server cannot check, and a self-heal's
  failure notice, which tells which member says whose key change did not reach it and why; each
  rescue box and who sent it; each gap fill, who sent it and the epoch it fills; every head, kept by
  hash; that a holder of an old key fetched the head of its epoch, and when; and the burned hashes.
  No entry, notice, rescue, fill or self-heal carries a key in clear.
- **From the F2b floor, roster entries in clear, roster positions and cannot-open notices**
  (15.10.4): each member's public signing keys and its devices' certificates, next to the
  memberships and roles it already sees (12.2, 8.4) and the devices it already knows through
  sessions and push tokens; a device's signing key differs per project (15.11), so the keys link
  none of a device's projects, and so does an account's project identity key (15.8.1), while the
  account a certificate names links that account's memberships, as the memberships in clear already
  do; the inviter's vouch, which tells who invited whom and from which roster head, and for a link
  join a tag that tells only that it was one; each member entry's commitment to its account's
  recovery signing key, different per project; each compromise revocation, a compromise rotation it
  already sees, with the box-key hashes it burns, the recovery signing key it reveals and the next
  commitment; the memberships a genesis omits, which it stores already;
  the roster sequence, which orders every roster entry and links each to the one before; and each
  cannot-open notice, which tells which device could not open its box at which epoch. The names and
  badges of member entries stay sealed.
- **The freeze row** (15.10.7, A4): that an operator froze pinned writes after a recovery, and when,
  nothing about a user. The check of a genesis reads only the memberships and roles it already stores
  (12.2, 8.4). **A repair**: that a member's keyring was corrected, and by whom.
- **Other members' escrow rows kept at an older epoch**: nothing beyond the escrow rows it already
  stores.
- **A compromise rotation after a keypair fault** (15.10.7 A5, backlog 0.123): that a device of the
  account found the served keypair broken a day or more before, which the rotation and its time
  already tell a server that served that keypair.

The caps, their exemptions and their refusals tell nothing beyond the switch times the server
already sees; the account's exemption is read from `retired_generations`, which already records
compromise rotations. Each new clear column (the head and the closed pages, the epoch of a v1 row, a
project's last change and exempt change times, the account of its last exempt change and the
give-back marks, a membership's directory version, a box's `fetch` value and key hash, the freeze
row, the staging tables and the queue of held writes; from the
F2b floor the box-key records, the clear fields of signed entries, of member, role, device and
revocation entries with their roster positions and trailers, the recovery commitments, a genesis's
omitted list and the failure notices, the
cannot-open notices, the clear a, `prev` and `live` of each page, the kept heads and the burned
hashes) gets its row in docs/e2ee.md "What the server sees" before it ships, owed with the build of
backlog 37.1 and, for the F2b columns, with the F2b build. The epoch inside a v2 `*_ct` sits in a
column that `preflight-invariants.sql` takes for ciphertext, so its row is written by hand.

#### 15.10.9 What forward epochs do not fix

- **The rows written before a switch stay under the old key.** K_n together with a backup, or with
  the live database, reads every row written before the switch and not edited since. For a
  compromise the thief has read those rows already. For a removal the staged rewrite of 15.10.6
  reseals them, and K_n reads them only in a backup made before it, until the backups' retention
  ends.
- **After a forward switch, K_n still writes readable rows at n.** A holder of K_n colluding with
  the server can add rows at epoch n, or any epoch from `live` up, that every device opens, until a
  removal raises `live`. Before the F2b floor any key holder can write any row anyway (14.1); from
  it, a v2 row must carry a roster member's signature, and a compromise rotation revokes the old
  device certificates (step 1b).
- **Before the F2b floor an admin's key change can strand the others.** An admin who sends no box,
  or bad ones, leaves every other member at K_n, which the server refuses from the commit on: they
  keep their caches and ask that admin, or another member who holds K_m, for a new link. From the
  F2b floor an account member it strands self-heals (15.10.4).
- **An insider who may switch can force repeated rotations** from the F2b floor: bad boxes or a bad
  head, each answered by self-heals or rescues, until an admin removes that member, which the
  failure notices point to. Two members can also answer each other's self-heals, each from the epoch
  of the other's, which the rules allow since neither signed the entry it moves from; each honest
  self-heal still commits. Nothing caps either by number, as in MLS (RFC 9420 §16.12), and only a
  removal ends it.
- **Link-only members cannot self-heal**: they wait for an account member's switch or a rescue box,
  which a cannot-open notice asks for, and fill the gaps at epochs whose keys they hold. In a
  project whose only other account member is the attacker, the one honest account member self-heals
  each time, and only removal by an admin ends it; a project whose only account member is the
  attacker leaves its link-only members to it, as 14.3 lists.
- **A gap fill below the first signed entry** is checked only against the previous verifier the
  server serves (15.10.4): an insider holding the current key, colluding with the server, can plant
  a wrong key of such an epoch, which opens no honest row.
- **The genesis of an existing project** (15.10.4) carries into the signed roster the memberships
  whose directory entry opens under the project key, with the roles the server stores, and lists the
  others as omitted, checked by the server against what it stores and by each device against the
  deletions it recorded, its own membership and the directory entries it can open: the member that
  writes it can leave out only memberships no device can see, and a membership the server added with
  no directory entry under the key is never named. A role changed between a device's last sync and
  the genesis is shown, not refused, and the server could change roles before the F2b floor. The
  signer's own keys are first sight (15.7).
- **A restore that loses a pinned fact forks the devices ahead** (15.10.7). They keep their copies,
  show a server fault and list the lost facts; if the operator cannot recover the tail, their users
  replace the project from a link and make those facts again. Until both WAL receivers stream from
  Hetzner Volumes, decided on 2026-12-11 as a gate before the F2a floor (15.10.7, A2), one lost disk
  can lose up to 5 minutes of acknowledged pinned facts: this residual is open, not accepted. Once
  they do, a loss of the whole Hetzner location, or of the account, can still lose up to 5 minutes
  of acknowledged pinned facts, bounded by the off-site push.
- **A server that serves a roster chain that does not complete** stops the members it serves it to:
  they show a server fault and do not self-heal (15.10.4), as an MLS member cannot process a commit
  its delivery service mangled; the server's return to the chain or a new link ends it.
- **A server can keep refusing one member's writes** (`ENTRY_MISMATCH` with a head it never serves,
  or no answer): the member's device shows a server fault, and nothing forces the server to accept.
- **A server can show two devices two branches of the roster** from the F2b floor: each branch is a
  valid chain to the device that sees it, and the split shows only when they compare roster heads
  (roster head codes, 14.6).
- **Heads written before the F2b floor were not kept**: the old-head fetch answers 404 for them, so
  a member that lost the bytes of such a head, its newest, cannot build a self-heal from it and
  waits for a rescue.
- **Before the F2b floor an admin can raise `live`** with an ordinary switch and leave the rows below
  it unreadable, as a bad rewrite of 8.5 can; from the floor only an admin-signed removal can.
- **A device that has not followed** keeps writing at epoch n if a hostile server accepts it, and
  the holder of K_n reads those rows. An honest server refuses them (`PROJECT_KEY_ROTATED`, and the
  epoch check of 15.10.1).
- **Withholding.** A hostile server can withhold the newest head, a page, a box, the escrow row or a
  signed rotation entry and keep a device on K_n, as today; the pin stops a rollback, not a delay.
  From the F2b floor the head and verifier checks detect it and the member self-heals, which
  publishes no key; nothing prevents it.
- **A holder of K_n colluding with the server** can make a device that has not followed take a key
  of theirs (15.10.4), until the F2b floor, which a device pins within one release.
- **First sight** (15.7): a fresh device accepts the chain served with the key it was given, wrong
  older keys included, until a repair (15.10.4) gives it the right ones; if no device that held
  those keys can switch, nothing repairs them. Before the F2b floor a holder of the wrong key
  colluding with the server can turn that repair into a fork by serving a row sealed under it.
- **The projects the account cannot switch** keep a key whoever had the password still holds, until
  one of their admins, or from the F2b floor any account member, switches them. A project with no
  account member never switches (15.10.5). Nor does, for up to a day, a project whose exempt change
  of the day another account used. The device lists them.
- **A link-only device stays a recipient** of every switch until a removal takes it out of the
  roster; a link that leaked and was used to join keeps reading until then.

- **A rewind or a withheld revocation.** A hostile server can serve any earlier state, which a device
  ahead refuses as a server fault, and can withhold a revocation from a device that has not seen a
  later entry; a version by the revoked certificate then stays unverified on that device until the
  manifest anchor reaches it (15.4.1). With no signed log head (later, with roster head codes, 14.6)
  nothing proves the withholding.
- **An account without a recovery signing key in a roster** (15.8.4) cannot revoke there: after a
  compromise or a reset it re-joins each shared project by a member's "Invite back", and is out of
  that roster until then; the inviter's vouch is the human check. Saving the recovery key, and typing
  once one saved before the F2a build, is the simple way to avoid it.
- **Prior art** (owner, 2026-12-08). No deployed or published practical system proves that an
  insider sent bad keys to a shared-key group. MLS, [RFC
  9420](https://www.rfc-editor.org/rfc/rfc9420.html) §16.12 "Group Fragmentation by Malicious
  Insiders", names this failure and leaves it to detection, a failure report and the victim
  rejoining on its own authority; Wire ships that rejoin as routine recovery; Keybase's box audit
  (`go/teams/box_audit.go`) assumes members and server do not collude; FOKS assumes trustworthy
  clients; proof-based designs (NIZK and verifiable encryption: ACJM, ePrint 2020/752; Devigne,
  Duguey and Fouque, ESORICS 2021) are undeployed and impractical for ML-KEM on phones. The
  complaint and void of an earlier draft were novel, and each review found new holes in them, so
  15.10.4 follows MLS: detection, a failure notice and the self-heal.
- **A fork after a server fault** (15.10.7) costs the device that forked the project until the server
  returns to the chain or its user opens a new link.

#### 15.10.10 Decided 2026-12-08 and 2026-12-09

The open points of 2026-12-06 (backlog 37.9) were decided by the owner on 2026-12-08, and the owner
answered the questions of two reviews the same day. They are written into the subsections above:

1. **A removal** keeps the staged rewrite of 8.5 and does not restart the keyring; its head raises
   `live`: 15.10.2, 15.10.6.
2. **The cap against a compromise**: the compromise commit is exempt, once per account and once per
   project in 24 hours; a recovery or a completed reset gives back, once, an exempt change this
   account made before it, never one made on a give-back (owner, 2026-12-08); a removal is
   never capped and sets the project's last change time: 15.10.5.
3. **Switches before F2b** stay, with the epoch sealed in every v1 payload under a project key
   (`kep`) and in the escrow wrap; "F2b" is the floor, pinned from the server's report or the
   release: 15.10, 15.10.1, 7.1.
4. **A full keyring** cannot happen: decision 4 is replaced by keyring pages (owner, 2026-12-08),
   a chain of bounded pages with no bound on the total (15.10.2). The restart decided earlier the
   same day served only a full keyring and is dropped, with its form and its entry kind; f never
   changes.
5. **Link-only members** publish encryption keys and a fetch verifier in their roster member entry
   and are boxed with `to` = `device:<id>`; they may not switch until closed projects, and a project
   with no account member is listed in 14.3: 15.10.4, 15.10.5.
6. **The signed rotation entry** binds the project, both epochs, both heads (so both chains), the
   head's first epoch and `prev`, `live`, V_m, each box key hash with its box hash and its kind, and
   travels in clear next to its signature; from the F2b floor a device refuses a keyring no chain of
   entries binds: 15.10.4.
7. **A change lost to a restore** was redone by a device that holds a lost key, with a jump of at
   most four epochs; superseded on 2026-12-09 by Design A, a rewind being a server fault: 15.10.7.
8. **Numbers and names**: the refusal codes, a staged bound in bytes and the one-hour expiry:
   15.10.5.

Also decided: the switching device reseals the directory entries it boxed to, before the F2b floor
(15.10.4); the pin rests on sealed epochs once switches stop writing `rotatedFrom` (15.10.3, 8.5);
from the F2b floor a member's key change cannot strand the others for good: per-project box keys in
the signed roster, coverage, rescue, detection and the self-heal, aligned with MLS RFC 9420 §16.12,
with no proof of fault (owner, 2026-12-08, question A, then the MLS alignment that dropped the
complaint, the void and the disqualification; 15.10.4, 15.10.9), the stranding left admitted before
the floor (15.10.9); a repair is allowed once per wrong listing it corrects, with no daily number,
device clock or user confirmation (owner, 2026-12-08; the redo once per restore marker, decided the
same day, superseded on 2026-12-09); admins are trusted with `live` until the F2b
floor, a residual kept in 15.10.9 (owner, 2026-12-08); from the F2b floor the signed fields of
member and role entries travel in clear next to their composite signature, device certificates and
compromise revocations included as public signing keys under the same decision, each entry bound to
its roster position, so a self-healer walks the chain across a gap with no key of it, as MLS
commonly sends handshake messages as PublicMessage (RFC 9420 §6) (owner, 2026-12-08, 15.10.4). Added
by the reviews: `live`, the pages, directory versions and the hold, the repair, the box fetch
verifier, the restore marker; by the third, the queue in place of a refusing hold, the versions of
cleared entries, the hash check of each page, the give-back once per change, the redo's newest-entry
rule and its `live`; by the final review, the page's a, `prev` and `live` in its AAD and in clear,
the signed entry's fields in clear, the verifier check of listed keys, the burn of old box keys at a
compromise commit, signed box-key records, persistent burns, and the fall-back for a device pinned
before the first signed entry; by the MLS alignment, the gap marker and its run, the old-head fetch
and the failure notice; by the review of the MLS rewrite, the range marker, the gap fill, the V_h
token, removal burns and the device-side check of box-key records; by its final review, the
cannot-open notice, the fill's AAD and the keys of large epochs in the vectors; then device
certificates and revocations in clear, the roster position, the marker rule by verified self-heal
entries, the notice's signed bytes and the vectors' signing keys; then the roster suffix re-uploaded
after a restore, roster writes held during a key change with rotation entries signed at commit, the
order of one commit's entries, and the genesis of an existing project.

The merge review of 2026-12-08 (backlog 37.14 to 37.19) added, on the way to the freeze of step 1b:
a self-heal only for a key change whose entries verify, a chain that does not complete being a
server fault (15.10.4); a genesis that names exactly the memberships and roles the server stores and
no other member's key, checked by devices against the deletions they recorded and their own
membership, held during a key change, which writes its own genesis (15.10.4); counted rotation
entries (15.10.4), since 2026-12-09 the one consecutive entry per epoch; the jump of the first key
change after a restore marker to n + 4, the carry entry and box-key records registered again after a
restore, all three superseded on 2026-12-09 (15.10.7); one queue
and one settlement per project when several key changes are staged on it (15.10.4); and the
`ENTRY_MISMATCH` row made whole (15.10.5).

Two reviews of 2026-12-09, one of the bytes of 15.1 to 15.8 and one of the new mechanisms of 15.10
(docs/research/reviews/, not in this mirror), tightened without a new decision: one order of
precedence (start of section 15), strict byte-canonical JSON readers, strictly ascending lists with
no key twice, no nil id, prefix-free hash labels, a v2 pair in a never-v2 slot unreadable, the
invitation's sender as built, the format entry's fields, the identity public key in 15.6, counted
entries walking down the roster to the first signed entry, the same on every device, the
stored-membership check of a genesis and the epoch check of a rotation entry kept during a restore
hold, the self-heal's h, the start of a gap run checked by devices and the server, and the claim
about planted entries corrected. The findings that needed a choice, backlog 37.21 to 37.29, were
decided on 2026-12-09 (below).

The open points of the step 1b freeze (backlog 0.19), listed with their options in the F2a plan
("Decided at the step 1b freeze"), were decided by the owner on 2026-12-08, each as recommended: a
row converted from v1 signed by its converter under `counted/convert` (15.5); account ids drawn by
the client, a taken or deleted id refused (15.8); the invitation combiner frozen as built once a
written argument from the KEM-combiner literature holds, a reserved box version otherwise, the
argument written the same day, argued and not proven, so frozen as built (15.8, backlog 0.23); one
context label per signed structure, a frozen list (15.11); the `field()` layout
of 15.2 for roster entries and signed messages (15.10.4); badge copies restaged by a removal and
kept readable through the keyring by a switch (15.10.4, 15.10.6); the manifest written again under
the key derived from K_m by every key change (15.8, 15.10.5, 15.10.6); one device signing key per device and
project (15.11); the readers R3 to R6 frozen as written (15.9.2).

**Decided 2026-12-09.** The owner decided the points the reviews of that day left open, then the
amendments of a three-lens review of those decisions (security, simplicity, coherence; reports in
docs/research/reviews/, not in this mirror), under one rule: simple like any app by default, the
strong path reachable for whoever cares, and no security property traded for either. Written into
the subsections above:

1. **Restore**: Design A, pinned facts durable before acknowledged, a rewind a server fault, the
   operator freeze, no marker, hold, carry, redo or jump; enforcement before the F2a server; the
   second failure domain decided on 2026-12-11, both receivers on Volumes as a gate before F2a
   (15.10.7, 15.10.9, backlog 37.28, 0.33).
2. **Revocations**: signed by a recovery signing key, one sealed account key and a clear commitment
   per project, the next generation after a revocation; no late binding; re-join by vouch otherwise,
   a sole account member's project back on its own; identity changes shown (15.8.4, 7.5, backlog
   37.21).
3. **A compromise rotation** re-wraps the master key under the recovery key typed, a new one shown
   and confirmed before the commit only when it leaked or there is none; the 72-hour replacement is
   immediate when the old key is typed (7.5, backlog 33.44).
4. **Membership instances** named by the entry that starts them (15.8.3, backlog 37.26).
5. **The confirmation tag** with the fresh-device and joiner rule, the tag under `roster_hash`
   (15.8.3, 15.10.4, backlog 37.30).
6. **Member entries** signed by the member, with an invite-time vouch or a link join tag; the
   genesis listing what it omits (15.8.3, 15.10.4, backlog 0.30, 37.27); any account member may
   vouch, only an admin's vouch granting admin (8.4, 37.50), the voucher still counting at the
   entry's position (37.52).
7. **A signer revoked later**: the manifest anchor, unverified rows out of balances, the author's
   "Yours?" (15.4.1, backlog 37.22); a kind 2 judged by the reader's roster (37.51).
8. **Identity**: a project identity key per project, certified by the account identity key in the
   sealed part; the friend code over the account identity key alone, a new shape of 128 bits
   compared mainly by its QR form from the F2a build, a formula change flagging no one, an opt-in Verified mark
   (15.8.1, 9.2, backlog 25.12, 0.31); grouped 5-5-5-5-6, its QR both parties' full digests on the
   friend's row, never offered for sharing (9.2, 37.49).
9. **The bytes**: one cap overhead (15.1, 0.24); the payload shapes in a subsection before the freeze
   (15.2, 0.29); `signer` a key hash (15.4.1, 0.25); `seq` counting accepted writes, unchecked (0.26);
   no epoch in the identity wrap, a v2 pair from F2a (15.8.1, 0.27, 37.23); the manifest's entries in
   clear with MACed hashes, its cost measured before the freeze, settled on 2026-12-11 by a MAC
   over a Merkle root with only the changed entries sent (15.8.2, 0.28, 0.138), `history` rows listed
   with a `rev` field only where the slot has `rev` (15.8.2, 0.142), five slots listed, the
   membership row's blobs left to the pins of 15.4 (15.8.2, 0.143), then moved to rows the project
   keeps, listed and ended by a tombstone, eight slots listed (15.2, 15.8.2, 0.145), every v1 row
   given an entity id by the first manifest's request if it has none (15.8.2, 15.9.1, 0.147), the
   pins of `roster-sealed` and the keyring slots bare on every device (15.4, 0.146), a version hash over the
   unsigned M_u for every version with no `sig` pair, keyed by `k_manifest` in an entry and by
   `k_pin` in an account's pins, and rows and manifest from one snapshot, every mismatch a server
   fault (15.4, 15.4.1, 15.8.2, 0.144, 37.43); ids unique per project
   (15.6, 0.32); conversion per slot (15.5, 37.24); the `sig` pair's size listed, not padded (15.6,
   37.25); a link-only device's index a counter (15.10.4, 37.29); `min` one above the one before, a
   revoked signer's format entry not counting (15.5.1); category ids checked by form and
   `expenseType` closed to v1's `expense`, `transfer` and `gain` (15.2.1, 37.46, 37.47); a manifest's
   `ext` read only after its MAC and pin hold, a flags-2 entry giving "update the app" (15.8.2,
   37.48).

The signed log head stays for later, with roster head codes (14.6).

**Proofs owed** before the freeze, with the vectors of section 16 (backlog 37.10):

- a property test that every row opens at every epoch after any mix of staged rewrites, forward
  switches and repairs, across page boundaries, and that no served row below `live` opens;
- a property test over adversarial server schedules (rewinds, forks, replays of old entries,
  reorders) that no device accepts two keys for one epoch, lowers a pin or a `live`, or produces an
  entry, a key, a box or a write in reaction to a rewind, every rewind ending in a server fault, and
  that no two devices repair each other and no device accepts a repair reverting one it made or
  followed; and one over durability schedules (acknowledgements, crashes losing only unacknowledged
  suffixes) that no acknowledged pinned fact is missing after recovery;
- api tests (`packages/api/tests`) for the daily cap, the compromise commit's exemption and its
  once-a-day limits per account and per project, a recovery and a completed reset giving back the
  account's exemption and only the project exemptions this account used before the event, a
  give-back refused for a project another account used, for a change made after the event and for a
  change made on a give-back, a second recovery giving nothing back, a removal no cap refuses, a
  second repair of one listing refused, the directory versions
  of resealed and cleared entries, the hold (a held write answered and queued, applied at the staged
  commit's expiry and at its discard by a new start, dropped at its commit, the hold gone in each
  case; a write of a cleared entry applied at once, refusing the commit), `KEYRING_PAGE_TOO_LARGE`
  for a canonical page above the bound and 400 `INVALID_PAYLOAD` for a non-canonical `ct`, both
  before the generic decode, and `STAGED_TOTAL_TOO_LARGE` with its follow-ups;
- a fuzz target for the keyring page decoder in `make fuzz`, and seeds for the `decoders` target
  with a `kep` that differs from the epoch of the key that opens it;
- the restore drill of the F2a plan: pgdata killed right after an acknowledged roster write and a key
  change, recovered, both present by fingerprint; a recovery from one failure domain only, the
  devices ahead showing a server fault; the freeze row set by the recovery and cleared by the
  operator;
- a ProVerif model of the switch rule whose query is that if a device adopts K_m, a roster member
  with the role its kind needs signed the change to m, `live` included; and whose second query is
  the secrecy of every key after a removal, with self-heals, rescues, gap fills and repairs by any
  honest member: no removed party learns a key of an epoch after its removal, no device boxes a key
  to a box key that is not in its verified roster or whose record a key revoked or replaced there
  signed, even when the server withholds roster entries, and a removal burns the box keys of the
  memberships it deletes; extended with link joins (vouch and join tag), server rewinds (any earlier
  state served, a rewind giving only a fault) and the revocation under the recovery signing key, and
  with a Tamarin lemma that a device's pins only grow;
- a property test of convergence over malicious switchers, any subset of good boxes, sybil members,
  offline windows and self-heals (gap runs of one epoch, of several, and of more than 512 after a
  long absence): every honest account member who may switch reaches a head whose key it holds, with
  no livelock (an honest self-heal that never commits) when an insider races every self-heal or
  answers each with its own, across a member invited or a role granted inside a gap, a bad box to a
  link-only member or to a member below `live` answered by a rescue after its cannot-open notice, an
  insider racing every key change with roster writes; every
  honest member opens it after the next rescue or gap fill, every honest row is readable again once
  the fills are made, a link-only sole holder of a key included, no server-forged record, removed
  membership or record under a replaced identity key gets a box, a server withholding a demotion or
  a revocation included, and no removed party gets a key;
- api tests for the entry in clear (`ENTRY_MISMATCH` for each field, a `prev` naming no page or a
  page of another first epoch), the self-heal (`SELF_HEAL_REFUSED` without a V_h token, from the
  member's own epoch or with another gap run, `KEY_EPOCH_NOT_CURRENT`, the closed head of h, its
  coverage), the gap fill (`NOT_A_GAP`, one per sender and epoch, a link-only sender), the old-head
  fetch (a token matching V_e only, read-only, `KEYRING_HEAD_NOT_FOUND`, a head from before the
  floor), the clear fields of member, role, device and revocation entries stored and served, a
  roster write that does not extend the head (`ENTRY_MISMATCH` with the head), a roster write held
  during a key change and applied or dropped at its end, the freeze refusing roster writes, a
  compromise commit's entries in order with a project whose head moved set aside, a second genesis
  refused, an entry whose signature, certificate or role does not verify refused, a compromise
  commit's entries in order and the same with its rotation entry signed under the revoked
  certificate refused, a revocation without its recovery signature or whose revealed key fails `c_P`
  refused, a member entry that moves `c_P` without the previous key's signature refused,
  `SIGNATURE_INVALID` for a record and for a notice, `FORWARD_SWITCH_OFF`, `MEMBERSHIPS_MISSING`, a
  box-key record that does not verify or names another membership, a compromise commit burning old
  box keys and leaving a project refused for coverage out, a burn surviving a restore;
- api tests for the merge review's rules: a genesis naming other memberships or roles than those
  stored refused, a genesis whose named and omitted memberships miss one stored refused, a genesis
  held during a key change and dropped when the commit writes its own; a rotation entry whose m is
  not n + 1 refused; a format entry whose `min` is not one above the one before refused; pinned
  writes refused with 503 `NOT_DURABLE` while the standby list is empty and accepted once it is set,
  other writes accepted in both, the triggers refusing `UPDATE` and `DELETE` but the cascade of a
  whole project's or account's deletion, and `PINNED_WRITES_FROZEN` while the freeze row is set;
  two key changes staged on one project, the loser refused with
  `PROJECTS_MOVED` and a held write settled once at the winner's commit, and once at the last
  expiry when none commits;
- a property test of the manifest tree (15.8.2) over random sequences of inserts and `rev`
  changes, a key change's rewrite of every entry included: the root a device updates entry by entry,
  the root the server computes over its stored entries with a request's applied, and the root a
  writer without a list computes from served ways all equal the root built from scratch over the
  final set, whatever the order of inserts, and `count` equals the set's size; run three times, as
  every randomized property test;
- a property test over adversarial manifest schedules (15.8.2, review 2026-12-11): once a device
  holds a manifest pin, a manifest it refuses, none served, a list or delta it refuses, a manifest at
  a lower (`e`, `mepoch`) and another `mac` at its pinned pair each end in the server-fault state
  with the unchecked rows flagged, never in the 15.7 fallback, so a server that serves a refused list
  hides no chosen row; a manifest at a higher verified epoch replaces a `mepoch` pinned under an
  older one, 2^63 - 1 included; only a device with no pin falls back to 15.7; a row of a listed
  slot above or below its entry's `rev`, at its `rev` with another version hash or `fmt`, with no
  entry, and an entry with no row each end in the same state with those rows flagged (backlog
  0.144); and api tests for 409
  `STALE_MANIFEST` on a stale `expected_mepoch` and on a first manifest while one is stored, 409
  `ID_TAKEN` for a `history` id already listed, an entry for a row of an unlisted slot
  (`member-key`, `sig`, `roster-sealed`, `keyring`, `keyring-fill`) refused with 400
  `INVALID_PAYLOAD`, a first manifest that sets no id on a listed row that has none, or one on a row
  that has one (backlog 0.147 (a)), each request changing nothing, and a write of
  unlisted slots alone accepted with no manifest, the stored one unchanged (backlog 0.143);
- a property test that a self-heal never commits on a chain that does not complete, and that a
  device with no pinned head never takes a roster shorter than the newest rotation entry whose tag
  verifies;
- api tests for coverage (`BOXES_MISSING`, `BOX_KEY_UNKNOWN`, a key registered after the start),
  `BOX_KEY_UNKNOWN` returning the hashes, a rescue only at the current epoch and only to a
  registered, unburned key, a rescue to a key that has a box after its cannot-open notice, the
  notice itself (signed, one per device and epoch, at the current epoch only, for the sender's own
  hash, a link-only sender with `fetch_secret`), and burned keys refused.

### 15.11 Composite signatures (built, no caller yet)

The signature every v2 writer will put in the `sig` pair, built ahead of step 1b as
[`shared/src/composite_sig.rs`](packages/shared/src/composite_sig.rs). Nothing signs or verifies
with it yet. The construction and the three choices below were decided by the owner on 2026-12-08,
and the context labels and the scope of a device key the same day, at the step 1b freeze; its
vector (16) stands. Badges keep their two separate signatures (`ui/src/badges/shown.rs`) until next
re-issued.

**Construction.** RFC 10073 (November 2026, formerly draft-ietf-lamps-pq-composite-sigs-19),
`id-MLDSA65-Ed25519-SHA512`, with no change to the RFC algorithm:

```
Prefix = "CompositeAlgorithmSignatures2025"               // 32 ASCII bytes
Label  = "COMPSIG-MLDSA65-Ed25519-SHA512"                 // 30 ASCII bytes
ctx    = "counted/" || context                            // context: 1 to 247 bytes, chosen per use
M'     = Prefix || Label || u8(len(ctx)) || ctx || SHA-512(M)
sig    = ML-DSA-65.Sign(mldsaSK, M', ctx = Label) || Ed25519.Sign(edSK, M')   // 3309 + 64 = 3373 bytes
pk     = mldsaPK || edPK                                  // 1952 + 32 = 1984 bytes
```

Verification computes M' once and requires both halves: ML-DSA-65 `Verify` with `Label` as its
context, and Ed25519 through `verify_strict`, which refuses a non-canonical `S`, a small-order `R`
and a small-order public key. A public key whose Ed25519 half is small-order is also refused when
it is parsed. A signature or key of any other length does not parse, nor does an ML-DSA half
whose hint is not canonical (FIPS 204 `sigDecode`), so every accepted encoding re-encodes to the
same bytes (the `composite_sig` fuzz target asserts it). An empty context, or one over 247 bytes,
signs nothing and verifies nothing.

**Choices the RFC leaves to us**, decided by the owner on 2026-12-08:

- **The Counted domain in ctx.** The RFC context is `"counted/"` followed by a per-use label, so
  no Counted signature verifies in another RFC 10073 application, and none verifies for another use
  inside Counted. One label per signed structure, a frozen list (decided by the owner on
  2026-12-08, at the step 1b freeze): `row`, `roster` (roster entries and box-key records, as the
  vectors of 16 pin), `cannot-open`, `convert` (a row converted from v1, 15.5), `format` (the
  account's format entry, 15.5.1) and `identity` (device certificates, 15.8.1); and, added on
  2026-12-09 before the freeze, `project-identity` (a project identity key's certificate, 15.8.1)
  and `account-keys` (the account's encryption keys under its identity key, 9.2); and, added on
  2026-12-10 before the freeze, `recovery-state` (the recovery record under the account identity key)
  and `device-list` (the own-device list under an install's list key), both 15.2.1. A structure signed later gets a label of its own, never one of these.
- **Hedged ML-DSA.** Signing draws 32 random bytes for ML-DSA's `rnd` (FIPS 204's default,
  hedged variant), from the `getrandom` 0.2 of section 3; Ed25519 stays deterministic. A device
  with a broken generator still gets the deterministic variant's security, not a key leak.
- **One seed.** A key is a 32-byte seed. RFC 10073 section 3.1.1 allows deriving both component
  keys from one seed; the derivation is ours:

  ```
  mldsaSeed = HKDF-SHA256(salt = none, IKM = seed, info = "counted/composite-sig/v1/ml-dsa-65", 32)
  edSK      = HKDF-SHA256(salt = none, IKM = seed, info = "counted/composite-sig/v1/ed25519", 32)
  ```

  The RFC private key `mldsaSeed || edSK` follows from it, and is never stored: the seed is.

**A device key per project** (decided by the owner on 2026-12-08, at the step 1b freeze). An
account member's device draws one 32-byte device seed when it is installed and keeps it in its own
store; its signing key in a project is the composite key whose seed is derived from it with the
project id, as box keys are from the master key (15.10.4):

```
seed_p = HKDF-SHA256(ikm = device seed, salt = "counted/v2/device-key", info = field(project id), L = 32)
```

and the account's project identity key (15.8.1) certifies that key in that project's roster. A link-only device draws
its key per project, as before. Each roster certifies its own devices anyway, so this costs no
entry, and the device keys in clear from the F2b floor (15.10.4) link none of a device's projects.
The project identity key that certifies them differs per project, and the account identity key that
certifies it sits only in sealed parts (decided by the owner on 2026-12-09, backlog 25.12), so the
certificates link none of an account's projects either; the memberships in clear still do, until
closed projects (14.6). A reinstall draws a new seed,
and with it new keys. One key per device across the account's projects was the other option.

**Interoperability.** The RFC's own vectors for `id-MLDSA65-Ed25519-SHA512` and `id-ML-DSA-65`
(Appendix E, both signatures, with and without its context) verify, and its private key gives its
public key (`the_rfc_10073_*` tests, vectors in `composite_sig/rfc10073.json`). They use the raw RFC
context; the public API always prepends the Counted domain.

**What the server newly learns:** nothing yet, since nothing calls it. Once rows carry it, a
device's signatures link the rows it signs in one project and none across projects, since its key
is per project; row signatures sit in the encrypted `sig` pair, so only the clear signed fields of
roster entries reach the server, from the F2b floor (15.6, 15.10.8).

## 16. Test vectors

All values below are pinned by known-answer tests in [`crypto.rs`](packages/ui/src/crypto.rs),
unless another file is named. The keys are test keys; the bytes are in the format production data
is stored in, so a change that breaks a vector breaks stored data. Byte arrays are written `[b; n]`
for n copies of byte b. Stored blobs are given as the pair that opens, since every nonce is
random; a derivation or a plaintext format is given as its exact output. There are no vectors for
v2, which is not built, beyond the composite signature (15.11), the pair (15.1), every AAD (15.2),
the escrow wrap and link (15.3), the canonical JSON of the notation, the device's `rev` pins (15.4),
the extension map (15.5.2), `k_manifest`, the manifest's entries, tree, ways and pin (15.8.2), the
version hash of a version with no `sig` pair with `k_pin` (15.4.1), the identity key, device
certificate, account keys and account format entry (15.8.1, 9.2, 15.5.1), one roster entry of each
kind with the box-key record and the confirmation and join tags (15.8.3, 15.5.1) and the signature
pair (15.4.1), all from code no build calls yet; those owed
for 15.1 to 15.8 and for 15.10 are listed at the end.

**v1 pair** (`stored_ciphertext_still_opens`). Key `[0x07; 32]`. The plaintext is the JSON string
`"Weekend trip"`, quotes included (14 bytes).

```
ct = /C2rdoVCtdYK3ZAej3L0eJOmwutfGEWl1v46733d
iv = CCqHN62xmXAe2DC7GSjfpPTREZeuOHm2
```

**Untyped wrap** (`a_stored_wrap_still_opens`). Account key `[0x07; 32]`. It opens as the private key
`[0x09; 32]`.

```
ct = RveOpblLHkKgFid5xZ0cHtR5kaqWQvHzqCuozAKfXoW+/sNVvKQR/vYp1hOD1iR7QwCbBKmouEXGclU=
iv = 8hX+KTHlA5Lnv0BUext3cE2sra5UKNw1
```

**Box** (`a_stored_box_still_opens`). Sender secret key `[0x01; 32]`, recipient secret key
`[0x02; 32]`. It opens as project key `[0x07; 32]`.

```
ct = D9WCNfn2fqB0KJnUUYlu62jNE+MhMBhBgXxPC38URyIYssGmA5YzUaKbcceqhN1Y4IsojuLVKlXcCjw=
iv = 3dibiCBYV3+7yGCn8BBp7Z/4zbNS5lki
```

**Derivations** (`derivations_are_unchanged`), outputs in standard base64:

```
claim_token([0x07; 32])                                   = 1KxVDogT+QG43nuv4CJUZaD2XTrcSRfgRtHfxV3loCg=
derive_account_key_v1("password", [0x11; 16])             = /SPWqp3PDq/+ghu8SN2qps4tQD8ZZkfH/Isz8fQXok8=
derive_login_proof(2, "password", [0x11; 16])             = DUkKmgemaxbhVxsKh20fRqjNBC/eb8WqiyQPJFKT7ic=
```

**Fingerprint** (`a_fingerprint_is_unchanged`): `key_fingerprint([0x00; 32]) = MZUH VLPY MK6X O3EP`.

**`rotatedFrom`** (`the_known_answer_for_rotated_from_is_pinned` in
[`rotation.rs`](packages/ui/src/rotation.rs)):
`rotated_from_hash([0x07; 32]) = qlxSNkAhIGk5XXSR7+HWwqugI9v848gRMGdmdZt52UA=`.

**Recovery derivation** (`the_derivation_matches_its_known_answer` in
[`recovery_key.rs`](packages/ui/src/auth/recovery_key.rs)). Recovery key `[0x01; 32]`, account
`00000000-0000-0000-0000-000000000002`:

```
rk_key = 7WPuQhHnKOkTShIg+MR9dnfOt/h2/B/EHoEvF3NzZOQ=
auth   = oWpyXzGTisnU5tMSLfOwkR9anADMPZlke6oqzYeNlUw=
```

**Hybrid box** (`the_construction_matches_its_known_answer` in
[`hybrid.rs`](packages/ui/src/hybrid.rs)). Recipient ML-KEM seed `[0x07; 64]` and X25519 secret
`[0x09; 32]`; context `counted-kat`, plaintext `kat plaintext`; ephemeral secret `[0x03; 32]`,
encapsulation message `[0x04; 32]`, nonce `[0x05; 24]`. The box is pinned by its digest:

```
SHA-256(ephemeral || kemCt || nonce || ct) = EsGlmnmZZnSBMZIDE+tgmIyLtUnNt0KDn0XKwQngE4g=
```

**Authenticated hybrid box** (`the_authenticated_construction_matches_its_known_answer` in
[`hybrid.rs`](packages/ui/src/hybrid.rs)). As above, plus sender X25519 secret `[0x02; 32]`:

```
SHA-256(ephemeral || kemCt || nonce || ct) = En87WjuyLSiVoWSs++KCKQsjpihTgLRFKCMUpJgKdcc=
```

**Typed wraps** (`stored_typed_wraps_still_open`). Wrapping key `[0x07; 32]` in every case; project
`00000000-0000-0000-0000-000000000001`, account `00000000-0000-0000-0000-000000000002`. Each pair
opens as the key `[0x09; 32]`, through its own function only: the escrow row does not open as a
private key, and the `amk` wrap does not open for epoch 2.

```
escrow       ct = 4EgoMjw6glRbGcADHVhU/+gkku6+Ro3JrxFUK4ecPoK87ID40NRoeEdXiUN6rTVR19oKvdoR+/6BRCthI2t7AfKMthCFwp4uyCx42Z56WHj00aPcMZNP7T0dj/XUgjGesMRunQvZ4Utq5+LxnRoBsPwmb7nCn2t6zrEGMa1BOB1kTX1llg==
             iv = eFBoH53JsWeknt68EbKTgQIccez8Or4J
account-sk   ct = +MWeqSq7YI3bZMMAl+ZXBjKMk0aW+M+MYBBtt3dFPiKtB2XfqD+ZPLNfdv55BsVTeMihStYuaM66vKeRcCpbwdQTArm7IRzgpqLCgBVb2oet8iva1oYKcg==
             iv = FsvOOstyX/DDggzcFwNVBpUDFtLPcPSI
amk, epoch 1 ct = xb/BOCpqw2zNvrInTfvUJN770eHJN7SE98Cz01p0zsPkrd48l/t4CMlPM8//LhXJzfOAzz5ag3fY+Nkla1CB9MwsQHyRxdcOnBQbQzdBgYXU1I0680R05ks0btwlDTWSBeAjGwWFgO/AKqghWLGVYGx83BDmvLUqsL7wnS9n6fKs1AceHs8UcO0B484=
             iv = j9A9HhA57ntuS+Sx2HGUo9NoU44KFcsg
amk-recovery ct = /K2Bfcg8Dm4DBQsep1jzC8TsTQkV+qRQydmDeU20SpjdSObcaNBqTlNrEFJ3jAlg7wBqUPDoDzKcu7fXYjYEYL3L+OTPKSVbpr+74vU1kYflNDcLjbgJLurDvlHakh4Bp6t4D7F0EtsDN3QmyjM6M0qnOWIkO/ua/npw8h1Fr5/wmkX7OeSI2Qukfg==
             iv = b+9DTnEXIF3segtubW/ohw6O1nVTqp9n
```

**ML-KEM seed wrap** (same test). Master key `[0x07; 32]`; opens as the seed `[0x07; 64]`.

```
ct = cyUY9NDec3e+y7oXyzeyK6JXGVngewz8lRc5e+BHU/BEd9izvss0ctSVod321pZ9M6ctRzsId73nyD06x81YJ1jx1k3tn7e7vagHlqpE0WgWGWxRP0Rg54Sf3yQ2Nm8VC5FB9jB169O0622wxq6/FT6BPsB8mxunq+8x8HMKbrVvydU/
iv = R0pZGQ7YYkGUZhQs9cUqzUdBWEndopkT
```

**Member-key entry and rotation plaintext**
(`the_member_key_entry_and_the_rotation_plaintext_are_pinned` in
[`rotation.rs`](packages/ui/src/rotation.rs)). Project key `[0x07; 32]`, account
`00000000-0000-0000-0000-000000000002`, X25519 public key `[0x01; 32]`, encapsulation key
`[0x02; 1184]`. The stored pair (its `ct` is 2,308 characters, in the test) has
`iv = 61ArW+WvBxSCi8QNg3nAOVScEustdYN6` and opens as

```
{"use":"member-key","account":"00000000-0000-0000-0000-000000000002","x25519":"AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=","kem":"AgIC...
```

and `recipient_keys` accepts it for a member served exactly those two keys. The plaintext a rotation
box carries, for project `00000000-0000-0000-0000-000000000001`, that account, epoch 1 and K2 =
`[0x07; 32]`, is exactly

```
{"use":"rotate","project":"00000000-0000-0000-0000-000000000001","to":"00000000-0000-0000-0000-000000000002","key_epoch":1,"key":"BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc="}
```

**Composite signature**, decided 2026-12-08 (`the_construction_matches_its_known_answer` in
[`shared/src/composite_sig.rs`](packages/shared/src/composite_sig.rs)). Seed `[0x07; 32]`, context
`kat` (so ctx `counted/kat`), message `kat message`, ML-DSA `rnd` `[0x05; 32]`. Large values are
pinned by their SHA-256, all in standard base64:

```
mldsaSeed               = wHsPhLTLsBLZcTD2KQwyBwBQStvWTDHMJKFGLagc0FY=
edSK                    = ZJUtqhRObJbxv7ZyTdAvFcZrm/xNkLcxKTEjoyXRCNs=
edPK                    = clbARLhVO4nOQ4P/rI06blaDHWs7TWzo8J+vT0axqPw=
SHA-256(pk)             = tj3bT/XBSQrG6CbmMYstM2gbczUYhiqYsV+84ORKEfM=
SHA-256(M')             = 2xd5WKbzEhljrMaageNokTejzfBxkMTCmJxHPyq6w0w=
Ed25519 half            = neUsHs1RO4yWsPSjaiWw/QLahDOXjONtK16UIZBylvWqxjUBT8sjtHngG97ntLSXehy3p5jOgfyWNf7N5AkhAg==
SHA-256(sig)            = RPW2IxVg/KwwrBz8W6AnyMOndjd3jzVDea6PDStXqs8=
```

The derivations, M' and the Ed25519 half were also computed with Node.js's OpenSSL
(`crypto.hkdfSync`, `crypto.sign`) and match. With `rnd` `[0x00; 32]` the ML-DSA half equals
ML-DSA-65's deterministic `Sign(mldsaSK, M', Label)`
(`the_ml_dsa_half_is_fips_204_ml_dsa_sign_with_the_label_as_its_context`).

**Padding** (`pad_json_doubles_from_256` in [`shared/src/lib.rs`](packages/shared/src/lib.rs)):
`pad_json("{}")` is `{}` followed by 254 spaces; 256 bytes stay 256, 257 become 512, 3000 become
4096.

**Occurrence id** (`the_occurrence_id_matches_its_known_answer` in
[`recurring/schedule.rs`](packages/ui/src/recurring/schedule.rs)). Seed `[0x07; 16]` as a UUID,
date 2026-01-31: `66a6c464-8843-8e0e-8282-42618503332b`.

**Claim tag** (15.2.1, backlog 25.18 S1; `the_claim_tag_and_the_secret_hash_match_their_known_answers`
in [`claim_tag.rs`](packages/shared/src/claim_tag.rs), cross-checked with Node.js `crypto`'s
`createHmac` and `createHash`). `claimTagSecret` `[0x1c; 32]`, written
`HBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBw`; project `00000000-0000-0000-0000-000000000001`; in hex:

```
claim_tag(row id 1)  = 45f058ffce751264e918e029f2e8f4c0abd466f5e75b9fffd727ff1f1b0df997
claim_tag(row id 2)  = 39deb1446722bd4c701c05433eb3e22229d6f1e44e3304c67be22af7ed0431e4
claim_secret_hash    = b75451dc7d0e2ca7722b4687e11e49fac8f6516c1216f3ef91f56e0d07cbe80f
```

**v2 pair** (15.1, 15.2; `the_pair_matches_its_known_answer` in
[`v2_pair.rs`](packages/ui/src/v2_pair.rs), which no build calls yet). Nonce `[0x05; 24]`. The
participant payload `{"name":"Alice"}`, padded to 256 bytes, entity id
`00000000-0000-0000-0000-00000000000b`, `rev` 1, in the `participant` slot of project
`00000000-0000-0000-0000-000000000001` under the key of epoch 1, `[0x08; 32]`; the commitment in
standard base64:

```
AAD    = 00000016636f756e7465642f76322f7061727469636970616e7400000010000000000000000000000000000000010000000400000001000000100000000000000000000000000000000b000000080000000000000001
commit = JXpOP0XC8Yl10X+azKurTul+fRnxsLu7N5Pxjt+FtY0=
ct     = v2:AAAAASV6Tj9FwvGJddF/msyrq07pfn0Z8bC7uzeT8Y7fhbWNvtJioknoixwpHGxC6kjN0B3yAB9adzY7eRwFxzkCPPXBTm10eL4yYVPuwWtX1H7xhvezKHqQ1dOLXwLTboizZ3eI3z5H22gbT7ogMXsw2S1kP1BICB0LEDNrz9Lm+J5WWW/PbTNqs0Cq4SknLZGY4bVj2itU7NEEBp7v6lGBDvF+ukZXJ1RbCvupLqCWeJ2Xvc2tAhT8d1TeYp6VfC7j4ZdH1maeTn6OFw5tHpQf5uB1m7ueEzlmDxlRXuO9tyVtdOXPomdnwH4Lfm+km2UtjF6jj25m1yUOaSfMiAMGzGdwm4Q1Ldn/wwYw2EPKkrzbtSa+ubSx2Nowb1q6dO7krF/tbzGR9jPw7Ck6u4y7qlk=
iv     = v2:BQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUF
```

The display name `"Alice"`, padded to 256 bytes, in the `display-name` slot under the account key
`[0x07; 32]`, with no epoch in front:

```
AAD    = 00000017636f756e7465642f76322f646973706c61792d6e616d65
commit = TLIF1721Rui5N47w8aizdFdaIFT1oH0ht3NRGJjWYII=
ct     = v2:TLIF1721Rui5N47w8aizdFdaIFT1oH0ht3NRGJjWYILT+xmEfhLrD/tehjPHu5joDcV5VcR4HVaGbKaAbqCGR3kz1z00pPbrFazcjmzX76T+FbGxny3JZLw9zapkZ+tsaHph9bHUd3Hf16sW388FrMP7IcFZHJvIQLl++52cD25/Cr/JcHLFw4/V9xxfFyxe8U5M5/DM+W6NjZvIX/G510h9HxXKzeCjqTLRSxwGFKGUWK4A+Bjh5ueXEguJ8g+XzVC3ElE8MoCV2NMScVcwn2iNgKf9IWgcasJdI6wytWYtPnR0X4KnCmJxeFK5l5qW5UDCmA4eUoxooISbVe392irfSHySQVAhzbELlBlMr0nbIcv+DyuUvIH6uEVq/LbCrTqrikY82a6a7XnZRTlAmQ==
iv     = v2:BQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUF
```

Both open through `open_slot`. A v1 reader refuses both at the base64 decode of `ct`
(`a_v1_reader_refuses_the_pair_at_the_base64_decode`). Each `ct` is 51 and 47 characters longer
than the v1 `ct` of the same plaintext, as 15.1 says
(`a_v2_ct_is_51_characters_longer_than_v1_under_a_project_key_and_47_otherwise`). The AADs,
commitments and both `ct` were also computed with Node.js's OpenSSL (`chacha20-poly1305` after an
HChaCha20 written for the check) and match.

**Pairs refused** (15.1; `pairs_refused_each_at_its_step`), each made from the participant pair
above unless named, refused at the step given and at none before it: `iv` without its marker, and
`ct` without its marker (step 1); `ct` without its final `=`, and with the unused bits of its last
base64 group set (step 2); `iv` = `v2:` and `b64([0x05; 23])` (step 3); `body` cut to its first 51
bytes, and the display-name `body` to its first 47 (step 4); the top bit of the epoch set, epoch
0x80000001 (step 5); one bit of the commitment flipped (step 6, before any decryption, where one
bit of the tag flipped instead fails at step 7); a v1 pair (5.1) of the same plaintext under
`[0x08; 32]` in the `sig` slot, and in the `participant` slot of a project whose format entry is
pinned at 2 (step 1), which without the pin is read as v1.

**Every AAD** (15.2; `every_aad_matches_its_known_answer` in
[`v2_pair.rs`](packages/ui/src/v2_pair.rs)), one per slot of the table, the reserved slots excepted,
as `aad` builds it. Project `00000000-0000-0000-0000-000000000001` at epoch 1 in every project-key slot but
`keyring`, at epoch 2, and `keyring-fill`, at epoch 4; account `00000000-0000-0000-0000-00000000000c` wherever the table
names an account id; participant `00000000-0000-0000-0000-00000000000b`; expense `00000000-0000-0000-0000-00000000000a`; `rev` 1 wherever
the table has one. The ids the inputs of this section fix nowhere are chosen here: rule
`00000000-0000-0000-0000-000000000010`, history entry `00000000-0000-0000-0000-000000000011`, friend request
`00000000-0000-0000-0000-000000000012` and `roster_hash` `[0x1f; 32]`. `sig` names the expense at `rev` 1;
`keyring` is the head of epoch 2 of the 15.10 vectors (a 0, no `prev`, `live` 0), the Keyring AAD
those vectors owed; `keyring-fill` is the gap fill of epoch 2 sealed under the key of epoch 4 (15.10
"A gap fill"); `escrow` wraps the key of epoch 2; `amk` is at `amk_epoch` 1. The `participant` and
`display-name` rows are those of the v2 pair above.

```
project         = 00000012636f756e7465642f76322f70726f6a65637400000010000000000000000000000000000000010000000400000001000000080000000000000001
participant     = 00000016636f756e7465642f76322f7061727469636970616e7400000010000000000000000000000000000000010000000400000001000000100000000000000000000000000000000b000000080000000000000001
expense         = 00000012636f756e7465642f76322f657870656e736500000010000000000000000000000000000000010000000400000001000000100000000000000000000000000000000a000000080000000000000001
rule            = 0000000f636f756e7465642f76322f72756c65000000100000000000000000000000000000000100000004000000010000001000000000000000000000000000000010000000080000000000000001
history         = 00000012636f756e7465642f76322f686973746f7279000000100000000000000000000000000000000100000004000000010000001000000000000000000000000000000011
claim-label     = 00000016636f756e7465642f76322f636c61696d2d6c6162656c00000010000000000000000000000000000000010000000400000001000000100000000000000000000000000000000b000000100000000000000000000000000000000c000000080000000000000001
payment-copy    = 00000017636f756e7465642f76322f7061796d656e742d636f707900000010000000000000000000000000000000010000000400000001000000100000000000000000000000000000000b000000100000000000000000000000000000000c000000080000000000000001
badge-copy      = 00000015636f756e7465642f76322f62616467652d636f707900000010000000000000000000000000000000010000000400000001000000100000000000000000000000000000000b000000100000000000000000000000000000000c000000080000000000000001
member-key      = 00000015636f756e7465642f76322f6d656d6265722d6b657900000010000000000000000000000000000000010000000400000001000000100000000000000000000000000000000c000000080000000000000001
sig             = 0000000e636f756e7465642f76322f7369670000001000000000000000000000000000000001000000040000000100000007657870656e7365000000100000000000000000000000000000000a000000080000000000000001
roster-sealed   = 00000018636f756e7465642f76322f726f737465722d7365616c656400000010000000000000000000000000000000010000000400000001000000201f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f1f
keyring         = 00000012636f756e7465642f76322f6b657972696e67000000100000000000000000000000000000000100000004000000020000000400000000000000000000000400000000
keyring-fill    = 00000017636f756e7465642f76322f6b657972696e672d66696c6c000000100000000000000000000000000000000100000004000000040000000400000002
escrow          = 00000011636f756e7465642f76322f657363726f7700000010000000000000000000000000000000010000000400000002
account-sk      = 00000015636f756e7465642f76322f6163636f756e742d736b000000100000000000000000000000000000000c
account-kem     = 00000016636f756e7465642f76322f6163636f756e742d6b656d000000100000000000000000000000000000000c
identity-key    = 00000017636f756e7465642f76322f6964656e746974792d6b6579000000100000000000000000000000000000000c
display-name    = 00000017636f756e7465642f76322f646973706c61792d6e616d65
preferences     = 00000016636f756e7465642f76322f707265666572656e636573000000080000000000000001
payment-methods = 0000001a636f756e7465642f76322f7061796d656e742d6d6574686f6473000000080000000000000001
friend-label    = 00000017636f756e7465642f76322f667269656e642d6c6162656c0000001000000000000000000000000000000012
friend-pins     = 00000016636f756e7465642f76322f667269656e642d70696e73000000080000000000000001
recovery-record = 0000001a636f756e7465642f76322f7265636f766572792d7265636f7264000000080000000000000001
device-list     = 00000016636f756e7465642f76322f6465766963652d6c697374000000080000000000000001
amk             = 0000000e636f756e7465642f76322f616d6b000000100000000000000000000000000000000c0000000400000001
amk-recovery    = 00000017636f756e7465642f76322f616d6b2d7265636f76657279000000100000000000000000000000000000000c
```

The test checks that the list is exactly the table's slots, with the prefix in the project-key slots
only. Every row was also computed with Node.js (`Buffer`, the fields written for the check) and
matches.

**The expense under changed AADs** (15.2; `the_expense_is_refused_under_each_changed_aad_field`). The
expense of "A row under an older key" below, padded to 512 bytes, entity id `00000000-0000-0000-0000-00000000000a`,
`rev` 1, in the `expense` slot of project `00000000-0000-0000-0000-000000000001` under the key of epoch 1,
`[0x08; 32]`, nonce `[0x05; 24]`. Its AAD is the `expense` row above, and its commitment that of the
participant pair (same key, same nonce):

```
ct = v2:AAAAASV6Tj9FwvGJddF/msyrq07pfn0Z8bC7uzeT8Y7fhbWNvtJhrEro0AQxJiJK5EKaw0nwGg5IYiY3e1ldl3xMb7C1Fz0xeqQwJAu+hCUEkXz9hKfycT/ChtGRJFnRPsH3ZW2Kzy5Xy3gLX6otIWsgySB0L0BYBQ0bACNm38L26I5GSX/ffSMosUyooGRoeN/M469yyD5EsawIBNqqqAXOXKJ8oD0MJQQSTvmzLLCGaI2Hrd29DwTsZ0TTco6FbCPz8YdX23aOXm6eBx59DoQPpOJ5mfrTXGwoWxtLT/Gop3gQKenN7CYqhXwRfAvt1Sto3lyvjSong2AMcyXemBEQwXZilpQtL9X9glNkkAyYkKbZpTauqaShyMo9f0qqZOP0vIcpDz8YVU0G2/CSV9RJDwu7vUKP34vCxsXUoL8uG/aXjR0y/HtSfMvwjb4xaJtzX9zOAYdjEYEniwfLVtFfPjP38UdkKx4wS8rjTBeBZJzg/OtWCAeLreiYVis/JAu4eDqncTSCfY4urgbIMdRvWg0+GXS+Mg1uDvaRJhMRfL3z2Ooy2sz2DEYHAmjrgs0sAzxVuhBsLtd6mZxIIV/i84heEQ9sISdkZALsIUNWeVVFd0S48hNjCDdVw7hv1+ypYnH3GaH/44hJHSiVsLA387noQ89Oh6r0vmj+5wlHJIfkjNq274qoq9lrzyU6F5I6rTR78U+oXw4AGKdNIt0ue9ued9QLV4tie6HeEnI5SKH7
iv = v2:BQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUF
```

It opens through `open_slot`. Sealed under the same key and nonce with one AAD field changed, it is
refused at step 7 by the reader, which builds the expense's AAD: the slot `participant`, the entity
id `00000000-0000-0000-0000-00000000000b`, the project `00000000-0000-0000-0000-000000000002`, the epoch 2 with the clear
epoch kept at 1 (so the commitment passes), and `rev` 2. The `ct` was also computed with Node.js's
OpenSSL and matches.

**Escrow wrap** (15.3; `the_escrow_wrap_matches_its_known_answer`, `escrow_wraps_refused`). The v2 wrap
of `[0x09; 32]` for epoch 2 of project `00000000-0000-0000-0000-000000000001` with `"min":2`, under the
wrapping key `[0x07; 32]` (that of "The escrow epoch" below), nonce `[0x05; 24]`, unpadded, written by
`escrow_plaintext` and `seal_escrow`:

```
plaintext = {"use":"escrow","project":"00000000-0000-0000-0000-000000000001","epoch":2,"key":"CQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQk","min":2}
AAD       = 00000011636f756e7465642f76322f657363726f7700000010000000000000000000000000000000010000000400000002
ct        = v2:TLIF1721Rui5N47w8aizdFdaIFT1oH0ht3NRGJjWYIKKmACeeFXzDb4NxWGI7JrkD5UrGo49XgKEdqSQfrCWV2kjxzAktOb7GLzMnnza/7TuBbyhjz3ZdKwt3bp0d/puZHgkpf6XP3PFxacUlIpcrtn5QrASdvi5C9Mditb2bB80YNy4OximssS/lG0UfU8vuiQvlrummh/G5/i5FPO11QU0URfQ373Ylr7V62MogpRhDXpY6FsI
iv        = v2:BQUFBQUFBQUFBQUFBQUFBQUFBQUFBQUF
```

`open_escrow` for that project and epoch 2 returns the key with `min` 2, and with `min` 1 for a wrap
without `min`; `seal_escrow` refuses `min` 0. Refused at step 8, each sealed correctly in the
`escrow` slot at epoch 2 so that only the reader's check refuses it: `epoch` -1, `account` present
(account `00000000-0000-0000-0000-00000000000c`, and `null`), `epoch` absent, `min` 0 and `min` `null`.
The pair above read for epoch 1 is refused at step 7; its plaintext sealed with the AAD's epoch 1 and
read for epoch 1 is refused at step 8, its `epoch` 2 not the AAD's. The plaintext, AAD and `ct` were
also computed with Node.js's OpenSSL (`chacha20-poly1305` after an HChaCha20 written for the check)
and match.

**Link** (15.3, 15.5.1; `a_link_takes_min_in_plain_decimal_only`). The link of `[0x09; 32]` is
`CQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQk`. `link_candidate` takes it with `min` 1 and with the
suffix `.2` with `min` 2, and refuses the suffixes `.02`, `.0`, `.`, `.+2`, `.2.` and `.65536`.

**Canonical JSON** (the notation of 15, 15.2.1; `the_writer_matches_its_known_answer`,
`the_reader_refuses_everything_off_the_writer_form`, `the_writer_escapes_exactly_the_rfc_8785_set`,
`no_integer_leaves_the_i_json_range`, `amounts_take_a_sign_before_a_non_zero_value_only`,
`rates_are_the_f64_display_string_only`, `integers_stay_within_the_notation_ranges`,
`every_json_key_takes_a_range_within_i_json`, `ids_base64_and_dates_take_their_one_form`,
`an_object_follows_its_layout`, `lists_and_keyed_objects_are_strictly_ascending`,
`padding_is_exactly_pad_json` and the property test `only_the_pad_json_length_reads` in
[`v2_json.rs`](packages/ui/src/v2_json.rs), which no build calls yet). `write` of the object whose
keys are a `-1`, b the list `true`, `null`, `"x"`, `false`, c an empty object, d an empty list and
e -(2^53 - 1):

```
{"a":-1,"b":[true,null,"x",false],"c":{},"d":[],"e":-9007199254740991}
```

`write` of the string of U+0022, U+005C, U+002F, U+0008, U+000C, U+000A, U+000D, U+0009, U+0000,
U+001F, U+007F, U+00E9, U+2028 and U+1F600 (backlog 0.139 (a)), in hex:

```
225c225c5c2f5c625c665c6e5c725c745c75303030305c75303031667fc3a9e280a8f09f988022
```

that is `"\"\\/\b\f\n\r\t\u0000\u001f`, then U+007F, U+00E9, U+2028 and U+1F600 as raw UTF-8,
then `"`. For every character from U+0000 to U+02FF and U+07FF, U+0800, U+2028, U+2029, U+D7FF,
U+E000, U+FEFF, U+FFFD, U+FFFF, U+10000, U+1F600 and U+10FFFF, `write` gives the escape of the 15
notation or the raw character, the bytes `serde_json::to_string` gives, and `read` takes it back.
After a backslash `read` accepts only `"`, `\`, `b`, `f`, `n`, `r`, `t`, and `u` with four lower-case
hex digits naming U+0000 to U+001F other than U+0008, U+0009, U+000A, U+000C and U+000D; it refuses
every other ASCII byte there and every other one of the 2 x 65,536 `\u` spellings, lower and upper
case. Node.js `JSON.stringify` (ES2019) writes the same bytes for this string and the object above.

`read` takes back exactly those bytes and refuses, each directly: whitespace before, inside or after
a value (` {}`, `{ }`, `{"a": 1}`, `{"a":1 }`, `{}` and a line feed); a key named twice
(`{"a":1,"a":2}`, and `{"a":1,"\u0061":2}` at its escape); the numbers `-0`, `-00`, `-01`, `01`,
`+1`, `-`, `1.0`, `12.5`, `.5`, `1e0` and `1E0`; an integer outside -(2^53 - 1) to 2^53 - 1
(backlog 0.140 (c)), alone or inside a list: `9007199254740991` and `-9007199254740991` read,
`9007199254740992`, `-9007199254740992`, 2^63 - 1 and -2^63 refused, where Node.js reads
`9007199254740993` as 2^53 with no error; the escapes `\/`, `\u00e9`, `\u001F`, `\u0008`,
`\u000a`, `\u0022` and `\ud83d\ude00`; a raw control character inside a string; bytes that are not
UTF-8, and a byte-order mark; anything after the value. A money amount (15.2.1, backlog 0.133): `-1`,
`0`, 10^14 and -10^14 accepted; `-0`, `-00`, `-01`, `+1`, a bare `-` and `12.5` refused by `read`,
10^14 + 1 and -(10^14 + 1) by `amount`. A rate: the strings `"12"`, `"0.5"`, `"0.0000001"`,
`"1.0815"` and `"1000000000"` accepted; `"1.08150"`, `"1.0815e0"`, `"+1.0815"`, `"01.0815"`,
`"12.0"`, `"1e-7"` and `"0.50"` refused as not what `Display` writes; `"0"`, `"-1"`, `"1000000001"`,
`"inf"` and `"NaN"` refused by `is_valid_rate`; the number `1.0815` refused by `read`. Refused by
`uint`: an epoch 2^31, a `mepoch` 0, a format number or extension type 0 or 65,536, `-1` where the
notation allows no sign, and 2^53 for `rev` and `mepoch`, whose binary range is wider. Each key of
15.2.1 at its bounds (backlog 0.140 (c)), the low and the high one read, one below and one above
refused: `at` 0 to 2^53 - 1, `interval` 1 to 2^32 - 1, `ends.value` 0 to 2^32 - 1, `next` 0 to
2^32 - 1, `target.rev` 1 to 2^53 - 1. Refused: a UUID in upper case, the nil UUID, braced, as a URN
or without hyphens; `b64url` `__4=`, `__5` and `//4`; `b64` `//4` and `//5=`; the dates `2026-1-08`
and `2026-02-30`. Read against the layout of a participant, `{"name":<string>,"removed":true?,"ext":[...]?}`:
`removed` before `name`, `name` missing, a key `eid`, `ext` before `removed`, and `ext` where the
layout does not list it, each refused; `null` where a string goes and `false` where `true` goes are
values of another type. An object keyed by ids, and a list of ids, out of order or with an id twice,
refused. Padding (backlog 37.42 (b)): the participant `{"name":"Alice"}`, 16 bytes, padded by
`pad_json` to 256 reads through `read_padded`, and `read` refuses it as whitespace; padded to 16
(none), 255, 257 or 512 bytes it is refused as malformed padding. A 256-byte JSON reads unpadded, a
257-byte one padded to 512 and not to 1,024. Content errors come first: `{"name": "Alice"}` padded
to 256 is refused as whitespace, 256 spaces as a syntax error. For any value and any run of trailing
spaces up to 600 either side of `pad_json`'s, `read_padded` reads it exactly when the run is
`pad_json`'s.

**Extension map** (15.5.2; `the_extension_map_matches_its_known_answer`, `extension_maps_refused`,
`an_understood_entry_has_no_effect` and `a_row_top_level_entry_reaches_every_group_of_the_row` in
[`v2_json.rs`](packages/ui/src/v2_json.rs)). Each map
in binary, in hex, then in JSON:

```
type 1, flags 0, empty value     = 00010000000000
                                   [{"type":1,"flags":0,"value":""}]
type 1, flags 1, value ff fe     = 00010100000002fffe
                                   [{"type":1,"flags":1,"value":"__4"}]
type 1, flags 2, empty value     = 00010200000000
                                   [{"type":1,"flags":2,"value":""}]
type 1, flags 0, empty value,
then type 2, flags 1, value ff fe = 0001000000000000020100000002fffe
```

Read by a device that does not know type 1, the first is skipped, the second makes the unit that
carries it read-only (the project, for a signed message) and the third hides it (the structure
unreadable); known, none has an effect. The empty map is no bytes, and no key in JSON. The
participant `{"name":"Alice","ext":[{"type":1,"flags":1,"value":"__4"}]}` reads with `effect`
`read_only` and is written back byte for byte. In a row payload (backlog 37.41 (b)), `group_effect`
of a group under a top-level map of unknown type 1 with flags 1 is `read_only` and with flags 2
`hidden` for every group, the group's own map empty, so the whole row; flags 0 there has no effect;
a group's own flags-1 map makes that group `read_only` with an empty top-level map; a top-level
flags 2 with a group's flags 1 gives both; known type 1, neither has an effect. The participant
`{"name":"Alice","ext":[{"type":1,"flags":2,"value":""}]}`, whose `ext` is its top-level one, is
hidden as a whole row and is written back byte for byte. Refused, in binary and in JSON: type 0; type 2 before
type 1; type 1 twice; flags 3. In binary also a truncated entry: six bytes, a value shorter than its
length, a byte after an entry. In JSON also an empty list, `type` 65,536 or a string, the keys out of
order, `value` missing or `null`, a fourth key, and `value` `__4=` or `//4`. The writer refuses the
same maps. The four maps above were also computed with Node.js (`Buffer`, `base64url`) and match.

**Revision** (15.4; `a_device_pinned_at_rev_2_refuses_rev_1_and_another_version_at_rev_2`,
`a_device_takes_any_higher_rev_up_to_the_ceiling` and `a_slot_without_rev_pins_one_version_hash` in
[`v2_rev.rs`](packages/ui/src/v2_rev.rs), which no build calls yet), for a slot that has `rev`, as
`check_rev` answers it. The version hashes, taken as inputs here, are chosen: `[0xa2; 32]` for the
version pinned at `rev` 2 and `[0xb2; 32]` for another. Pinned at `rev` 2: `rev` 1 is a rollback,
under either hash; `rev` 2 with `[0xb2; 32]` is a fork, with `[0xa2; 32]` the same version; `rev` 3,
2 + 2^16, 2 + 2^16 + 1 and 2^63 - 1 are each pinned in its place, since 15.4 bounds the jump at the
server only. With no pin, `rev` 1 and 2^63 - 1 are pinned. `rev` 0, 2^63 and 2^64 - 1 are refused as
out of range, pinned or not, and `seal_slot` and `open_slot` refuse `rev` 0 as they refuse 2^63
(`a_slot_the_table_does_not_allow_is_neither_sealed_nor_opened` in `v2_pair.rs`). Pinned at
2^63 - 1: the same version is the same, another hash a fork, 2^63 - 2 a rollback. A slot without
`rev` (`check_once`) pins `[0xa2; 32]`, takes it again, and reads `[0xb2; 32]` as a fork. A blob with
no `sig` pair pins its hash of M_u (15.4.1), keyed by `k_pin` for the account's blobs (backlog
37.43 (c), decided 2026-12-13), bare for `roster-sealed`, `keyring` and `keyring-fill` on every
device (backlog 0.146 (a), decided 2026-12-13), its vectors below.

**Manifest key** (15.8.2; `k_manifest_matches_its_known_answer` in
[`v2_rev.rs`](packages/ui/src/v2_rev.rs)). `k_manifest` for the key of epoch 2, `[0x09; 32]`, in hex:

```
k_manifest = 378ad18c448621211f5abf2da858aaf823315307aee60d8df3fcfac295094bb1
```

It differs from the key of epoch 2 and from `k_manifest` of the key of epoch 1. It was also computed
with Node.js's OpenSSL, as `hkdfSync` with an empty salt and as the two HMAC steps of RFC 5869 with
a salt of 32 zero bytes, and matches.

**A version with no `sig` pair** (15.4.1, 15.4; `an_unsigned_version_hash_matches_its_known_answer`,
`k_pin_and_the_account_pins_match_their_known_answer` and
`a_reseal_under_another_master_key_keeps_the_hash_and_moves_the_pin` in
[`v2_manifest.rs`](packages/ui/src/v2_manifest.rs), which no build calls yet). Three versions, each
payload padded to 256 bytes as `pad_json` pads: the v1 expense of entity id
`00000000-0000-0000-0000-00000000000a` in project `00000000-0000-0000-0000-000000000001` at `rev` 1,
its v1 payload, which `ExpensePayload` reads, with `eid`, `slot` and `kep` (15.9.2),
`{"name":"Dinner","amount":12.5,"expenseType":"expense","date":"2026-12-08","eid":"00000000-0000-0000-0000-00000000000a","slot":"expense","kep":1}`;
the `display-name` `"Carol"` of account c `00000000-0000-0000-0000-00000000000c`, no `rev`; and its
`preferences` `{"language":"fr"}` at `rev` 2. M_u is the bytes below in hex followed by
`field(payload)`, `00000100` and the 256 padded bytes:

```
M_u expense, before field(payload)      = 0000000f636f756e7465642f76322f626c6f62000000100000000000000000000000000000000100000007657870656e7365000000100000000000000000000000000000000a000000080000000000000001
version_hash                            = 865fe5761b26284e5aa1240f011fe535d076e8949bec52f140469906e57ed8e6
M_u display-name, before field(payload) = 0000000f636f756e7465642f76322f626c6f62000000100000000000000000000000000000000c0000000c646973706c61792d6e616d65
version_hash                            = 3492aae6ddb414075defb062cf5d90843e950fc196b70a8f5087b4c5c94e944c
M_u preferences, before field(payload)  = 0000000f636f756e7465642f76322f626c6f62000000100000000000000000000000000000000c0000000b707265666572656e636573000000080000000000000002
version_hash                            = 59221139c535c1f4398421211276f527e7794fe03007c22bd762ed3d6542c00c
k_pin, master key [0x07; 32]            = ac27bc6dc84d07e7c9427356c5ed64511fe7a6ccac5453330032963e3ec07fac
pin of the display-name                 = c7d41b346cdb6141c53f2e2f413200f71e87a489ea33e966659511e77ebcf6bf
pin of the preferences                  = 9afc123b3cf7eff012411e57c020b5ae7d06cf5dfcc492c4ccd7424cf587d70f
k_pin, master key [0x08; 32]            = 2e00c3e9ea4ef6998664cb4cd28b569fa7bf8512ffd8b10e3f804a227ad4769f
pin of the display-name under it        = f1d9afa9832c47b3d74b0b50faea0d5780d5253b4ff96b0ecfbfc768a011acb7
```

The `display-name` sealed by `seal_slot` under the master key `[0x07; 32]` and again under
`[0x08; 32]` opens under each to the same plaintext, so to the same M_u and hash: the reseal is the
same version, its pin carried over under the new key's `k_pin`. Every value above was also
computed with Node.js's OpenSSL (`createHash`, `createHmac`, `hkdfSync` with an empty salt) and
matches. A device pins `roster-sealed`, `keyring` and `keyring-fill` by the bare `version_hash` of
their M_u (backlog 0.146 (a)), which `check_rev` and `check_once` take as they take any hash;
`version_hash` and `version_pin` take any message and key.

**Manifest** (15.8.2; `the_tree_roots_match_their_known_answer`,
`a_history_entry_has_no_rev_and_a_v1_expense_entry_macs_its_m_u_hash`,
`a_path_and_an_absent_match_their_known_answer`, `an_update_moves_the_root_and_its_delta_rebuilds_it`,
`a_list_with_another_root_or_count_is_refused`, `the_manifest_bytes_and_mac_match_their_known_answer`,
`a_device_pins_epoch_mepoch_and_mac`, `a_refusal_after_a_pin_is_a_server_fault`,
`only_five_slots_are_listed`, `a_write_carries_one_entry_for_each_listed_row_it_writes_and_no_other`,
`a_row_is_checked_against_its_entry`, `malformed_entries_and_ways_are_refused` and the property tests
`the_root_does_not_depend_on_the_order_of_insertion`, `any_flipped_bit_of_a_listed_entry_or_a_way_is_refused`
and `a_delta_applied_equals_the_list_rebuilt` in [`v2_manifest.rs`](packages/ui/src/v2_manifest.rs),
which no build calls yet). Project 1, epoch 2 with the key `[0x09; 32]` and its `k_manifest` above.
The entries, whose version hashes are inputs chosen as in "Revision" but for the v1 expense, whose
hash is that of its M_u above:

- `project`: `rev` 1, hash `[0xa1; 32]`, `fmt` 2;
- `participant` `00000000-0000-0000-0000-00000000000b`: `rev` 1, hash `[0xa2; 32]`, `fmt` 2;
- `expense` `00000000-0000-0000-0000-00000000000a`, the v1 expense: `rev` 1, its M_u hash, `fmt` 1;
- `history` `00000000-0000-0000-0000-000000000010`: no `rev` field (backlog 0.142), hash `[0xa4; 32]`, `fmt` 2;
- `rule` `00000000-0000-0000-0000-000000000011`: `rev` 1, hash `[0xa5; 32]`, `fmt` 2;
- `expense` `00000000-0000-0000-0000-000000000013`: `rev` 1, hash `[0xa6; 32]`, `fmt` 2, its `key`
  sharing its first eight bits, `ae`, with the history entry's, so that the tree holds nodes with
  an `empty` child.

```
root, no entry (empty)           = e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855
the project entry                = 0000000770726f6a656374000000080000000000000001000000208e0ed50e50da415e9d6fbcf251184558c66b2e5fe5150dc840beff55631ed34c000000020002
root, the project entry alone    = 2c2d78bada8ae4dfd8a5ef4c2f28d93e32c8d7d565968e125e624b5c5eeff9c2
the participant entry            = 0000000b7061727469636970616e74000000100000000000000000000000000000000b00000008000000000000000100000020f37b236e1014850264f2b3184b083f030fd21591bfe248a440a73ffcc3899730000000020002
root, project and participant    = 5b6b28dca72a62f3a2884c5eca1f73f1839510856bf3e6cb8fddf1a280a2249a
```

The six as a whole list, ascending by `key`, each `key` then its entry:

```
2ec5aced7f0fdaebe693558394938d1550dca4f3afb531c711e048448749a207
  00000007657870656e7365000000100000000000000000000000000000000a00000008000000000000000100000020415f4e1e2177b5c1726bd55de679c7ddd40d444d65f7c63acf7e0c4fab2c948a000000020001
7b98aba7b7f3d6441b562174d883d44c33e8d7bb4c25c3256609f3068cc71b92
  0000000472756c65000000100000000000000000000000000000001100000008000000000000000100000020097bfb39e13a3e4fcefc82aa381bdaa1ce669ff5cffdec2ca37e5e8a100e9737000000020002
ae7f2ee5ae534bf4403cd388c53d4e2b53ef1ca8b47fa6448e2ca15ea89108d4
  00000007657870656e7365000000100000000000000000000000000000001300000008000000000000000100000020fe71d985c8b332ae31014f87708abb1acbdaeb688d22e7a57c6cd0a127d2837e000000020002
ae8c19ffe2b5c03ea29cc6831de9bc4ea1204122d934724636eab010ed9b9c43
  00000007686973746f72790000001000000000000000000000000000000010000000202e587b30048b8fa835046712c66d1518986d6ffb0ab62ef7b4de4af180f7802d000000020002
d0e39b00ef365cbc89477b3324e7bb46317c7fe7e6598ded10071a977b3d8464
  0000000770726f6a656374000000080000000000000001000000208e0ed50e50da415e9d6fbcf251184558c66b2e5fe5150dc840beff55631ed34c000000020002
e39bd2d93bc537c0b41a7fd378caebc8a03021addf2dab91c6735b89e7da3505
  0000000b7061727469636970616e74000000100000000000000000000000000000000b00000008000000000000000100000020f37b236e1014850264f2b3184b083f030fd21591bfe248a440a73ffcc3899730000000020002
```

```
root of the six                  = 272e87750917f9ca06b1b179645338a79266cf2cd247c27a75990576958dd72c
manifest, mepoch 1, count 6, empty ext
  = 00000013636f756e7465642f76322f6d616e696665737400000010000000000000000000000000000000010000000400
    00000200000008000000000000000100000008000000000000000600000020272e87750917f9ca06b1b179645338a792
    66cf2cd247c27a75990576958dd72c00000000
mac                              = 7ce50b026232be793f351eba2cbf972a8025484e6945fe99f4c6a9e2de43d50c
```

The `path` to the v1 expense, at depth 2:

```
0000005500000007657870656e7365000000100000000000000000000000000000000a00000008000000000000000100
000020415f4e1e2177b5c1726bd55de679c7ddd40d444d65f7c63acf7e0c4fab2c948a00000002000100000040974329
1f8d03bf312a251321de6e867fb85a63583d407a1d798568d7956c50a86892b65535f9e5b9bb64dadd9a75a40a2b6388
36492a23317485588153d47be8
```

Asked as the `path` of expense `00000000-0000-0000-0000-000000000014`, whose `key` is
`17d1d1f4d278485195c67c60f9522e6580746574a9d9722aaa26f5e2ed2fa07f`, the same bytes are refused, `key(x)` not being k, and they are that key's
`absent`, the v1 expense standing alone where its way ends; as an `absent` for the v1 expense's own
`key` they are refused. The `absent` of expense `00000000-0000-0000-0000-000000000018`, `key`
`ad7902833bb8a99ec737c786cb1f31355de78b8c1146fd2e347b8a6a11b513b5`, ends in an `empty` subtree at depth 7, under the two keys that share `ae`:

```
00000000000000e0868fedf9fcf1e56bdd5b5eec13f3148b55913bfe4690c2c4c41cea2a791f4babc25543763793dff2
19ae58ced99ee975b5f5c0371441333953fd081e0b92cdb2e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934c
a495991b7852b855e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855e3b0c44298fc1c14
9afbf4c8996fb92427ae41e4649b934ca495991b7852b855e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934c
a495991b7852b855a46dc16113680eea82d514c06145dd119da1facb666bb431da1f248e59bcee9f
```

It is refused as a `path`, as an `absent` against the root after the update below, and as the
`absent` of expense `00000000-0000-0000-0000-000000000014`. The update moves the participant to
`rev` 2 with hash `[0xb2; 32]`:

```
the participant entry at rev 2   = 0000000b7061727469636970616e74000000100000000000000000000000000000000b00000008000000000000000200000020b87b637ae0a41f1b090d6dbf3885fded40f2699e780450977e442d04596b26cd000000020002
root after                       = 7f1fe1af6135aef3948b745b8d8bbb765566f1c133b291fa0e9ae6b928133ab8
manifest, mepoch 2, count 6
  = 00000013636f756e7465642f76322f6d616e696665737400000010000000000000000000000000000000010000000400
    000002000000080000000000000002000000080000000000000006000000207f1fe1af6135aef3948b745b8d8bbb7655
    66f1c133b291fa0e9ae6b928133ab800000000
mac                              = c28c71b62e5c63bb1648310d346e4fe2c366142c45d3058e4758545e6a9a5473
```

The delta of that one entry, applied to the list of mepoch 1, gives the list of mepoch 2; an empty
delta is refused for its root, and a new entry against an unchanged `count` for its count. A
refused root: the six against a manifest naming the root after the update. Also refused: five of
them against `count` 6, a list with one entry twice (`Twice`), two entries swapped or a delta out of
order, an entry with a byte after it or one short, an id of 15 bytes or nil, `rev` 0 outside a v1
rule, `rev` 2^63, a 31-byte MAC, a 1-byte `fmt` or `fmt` 0, a `history` entry with a `rev` field, a
`project` entry with an id, an entry in an unlisted slot (`member-key`, `sig`, `roster-sealed`,
`keyring`, `keyring-fill`, an account slot) or in `claim-label`, `payment-copy` or `badge-copy`,
which `v2_manifest.rs` lists once backlog 0.152 fixes their entries' ids (0.145 (b)), and a
way whose siblings are not a multiple of 32 bytes or number more than 256. A v1 rule's entry takes `rev` 0.
The pin, a device at epoch 2: no pin takes (2, 1, `mac`); the same again is the same; mepoch 2 is
pinned in its place; mepoch 1 after it a rollback; another manifest at (2, 1) with a valid MAC a
fork; a pin (1, 2^63 - 1) gives way to (2, 1); a flipped bit of `mac`, or a MAC under the key of
epoch 1, refused; another project refused; at epoch 1 the device waits; at epoch 3 the manifest of
epoch 2 is refused; `mepoch` 0 or 2^63 and a truncated `ext` are malformed, while an `ext` of type 1,
flags 0 is read, and one of type 1, flags 1, is accepted, its effect left to 15.5.2. With type 1,
flags 2 at (2, 2), MACed under the key of epoch 2, the manifest is refused as hidden by a newer
writer (`Newer`, "update the app") with no pin and with the pin (2, 1); the same with its MAC
flipped or under the key of epoch 1, below a pin (2, 3), at (2, 2) against another pinned `mac`, or
for another project, is refused as before, a server fault on a pinned device (backlog 37.48 (a);
`a_manifest_hidden_by_a_newer_writer_asks_for_an_update_only_once_its_mac_and_pin_hold`). Any other
refusal with no pin reads the rows as 15.7 says; with a pin it is the server fault. A write that converts the v1 expense to `rev` 2 at `fmt` 2, writes a claim label and
creates the history entry carries exactly the two entries, in either order; missing one, adding
the project's, naming the expense twice, at `rev` 3 or at `fmt` 1, refused. A row at its entry's `rev`,
`fmt` and hash holds; any one of them changed, or no entry, is a server fault. Every value above
was also computed with Node.js's OpenSSL by an implementation of its own, the tree built as T(S, d)
over sets rather than from the sorted list, and the ways checked there too, and matches. The
property tests run 512 cases each: the root equals T(S, d) for any order and any insertion one
entry at a time; any one flipped bit of a listed entry or of a way is refused; a delta applied
equals the list rebuilt. Built around what is open: an entry with no row is left to the caller until
a `history` read of 500 rows is settled (0.148).
Every entry here names an entity id: a v1 row that has none takes one in the request that writes the
project's first manifest (backlog 0.147 (a)), a step of the v2 write path, owed with it.

**Payload shapes** (15.2.1; `the_row_payloads_match_their_known_answers`,
`the_account_payloads_match_their_known_answers`, `payloads_refused_each_by_the_reader`,
`an_extension_inside_money_with_flags_2_hides_the_group_from_balances`,
`a_tombstone_is_terminal_and_only_an_expense_or_a_rule_has_one`,
`a_history_entry_names_the_groups_of_its_target_in_layout_order`, `project_keys_take_their_forms`,
`rule_keys_take_their_ranges`, `the_sealed_part_takes_its_keys_only_as_the_entry_says`,
`a_record_or_a_list_entry_whose_signature_fails_counts_nothing`, `a_writer_refuses_what_its_reader_refuses`,
`every_object_of_a_row_payload_may_end_with_its_own_ext` and the property tests `a_written_row_reads_back`, `a_written_participant_reads_back`,
`a_mutated_row_is_refused_or_read_as_its_own_bytes` and `a_mutated_json_is_refused_or_read_as_its_own_bytes`
in [`v2_shapes.rs`](packages/ui/src/v2_shapes.rs), which no build calls yet). Each padded plaintext is
the JSON given followed by spaces to the length given, as `pad_json` pads. The project named `Trip`
in `EUR`, `ongoing`, `claimTagSecret` `[0x1c; 32]`, a default share of 2 for participant
`00000000-0000-0000-0000-00000000000b`, 256 bytes:

```
{"name":{"name":"Trip"},"currency":"EUR","status":"ongoing","defaultShares":{"00000000-0000-0000-0000-00000000000b":2},"claimTagSecret":"HBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBw"}
```

The expense of "A row under an older key" below is `write_expense`'s output byte for byte, padded
to 512. A monthly rule with `rate` `"1.0815"`, paid by participant b and split with
`00000000-0000-0000-0000-00000000000d`, seed `00000000-0000-0000-0000-000000000010`, 1,024 bytes:

```
{"template":{"name":"Rent","expenseType":"expense","amount":1600,"payers":{"exact":true,"entries":[{"pid":"00000000-0000-0000-0000-00000000000b","amount":1600}]},"debtors":{"exact":false,"entries":[{"pid":"00000000-0000-0000-0000-00000000000b","amount":0},{"pid":"00000000-0000-0000-0000-00000000000d","amount":0}]},"sourceCurrency":"USD","sourceAmount":1479,"rate":"1.0815","variable":false},"schedule":{"rule":{"freq":"monthly","interval":1,"anchor":"2026-12-08","ends":{"kind":"never"}},"next":0},"paused":false,"seed":"00000000-0000-0000-0000-000000000010","author":"00000000-0000-0000-0000-00000000000b"}
```

The history entry `updated` naming that expense at `rev` 2 with `changed` `["name"]`, 256 bytes:

```
{"summary":"Dinner","actor":"00000000-0000-0000-0000-00000000000b","action":"updated","target":{"slot":"expense","eid":"00000000-0000-0000-0000-00000000000a","rev":2},"changed":["name"],"at":1796688000}
```

The tombstone is `{"deleted":true}` in 256 bytes, from `write_expense` and `write_rule` alike, and
the participant `{"name":"Alice"}` of "v2 pair" above is `write_participant`'s. The account
structures, for account c `00000000-0000-0000-0000-00000000000c` with master key `[0x07; 32]`, the
identity key from the seed `[0x12; 32]` and the recovery key `[0x1a; 32]`, each signature with
ML-DSA's `rnd` `[0x13; 32]`; large values by their SHA-256, everything in hex:

```
seed_P, project 1                    = 82218eac834db87dd97b963eb683eb6ff66ff54f01627ee0b50a93b0ccf8f80f
pcert, 4,056 bytes, empty ext        = SHA-256 b029988cdf772f585e5c2a9d634a6e10e638a3dc0b4ec32d21048aefd943235e
pcert_sig                            = SHA-256 5ea89a24f64be76309aa01535784d5e7ae4f53d1a21f9c498465504638f53d88
c_P of rpk_0, project 1              = 400d42b097ac029d9baae356cb3d65b3b245f5b7316e740a067816808a898a2a
sealed, the sealed part's hash       = 1904c0f4402f266c9fc014daf49a8de89e87f7b27499b51e1c75a414941ebf3d
verifier_hash                        = 139e51b81797b13fc0e8bac45a6c46bb9d76697951de0095a6ea6fa8dec645ef
S, 2,089 bytes                       = SHA-256 adf371a00618f6789743944da7d5ff8332acf5942036d71447c9993bc82dc946
S, its first 57 bytes                = 00000019636f756e7465642f76322f7265636f766572792d7374617465000000100000000000000000000000000000000c000007e400000000
the record's signature               = SHA-256 5af84baf596f50e438947936377751859eddafd76e4b443d045e8c4e4c67e10e
the record, padded                   = SHA-256 e39ded059e0f6dc8e381976b2cf2db283fa0350dd25750d53e11c3cb3be25a1f
the list entry's message, 2,122 bytes = SHA-256 119088425c4fbd44eda3e6cb9a2508e72cd3e62e4cfcfb275d4d87e82809129e
the list entry's signature           = SHA-256 348d3de2e44de7b43b46a99df7952d40eca9bce3b32fc645e191a0eadd1a5992
the list, padded                     = SHA-256 279ae84e468c8f620188c183dc5f42288c0e734ec28ac4118a291dce503de3ac
```

The sealed part of c's member entry is
`{"salt":"<[0x1d; 32]>","name":"Carol","pcert":"<pcert>","pcertSig":"<pcert_sig>","rpk":"<rpk_0>","generation":0}`,
12,670 bytes padded to 16,384, `pcert` naming project 1, account c, c's project identity key (from
`seed_P` above) and c's identity key, signed under `project-identity`. The recovery record holds
`current` with generation 0, `rpk_0` and that verifier hash, no `pending`, both lists empty; it is
7,301 bytes padded to 8,192, and S is the label, the account id, `field(current)` of 2,020 bytes and
four empty fields. The own-device list holds one entry: install
`00000000-0000-0000-0000-00000000000f`, the list key from the seed `[0x1e; 32]`, label `Test`, added
`2026-12-08`, `certs` `[0x1f; 32]` alone, empty `ext`; it is 7,319 bytes padded to 8,192.

Refused, each sealed as a v2 pair in its slot and opened so that only the reader refuses it: the
expense, project, participant, rule and history entry naming `eid`, `slot` or `kep`; the expense
with one `pid` twice among its payers, its debtors out of order, `"author":null`, `date` before
`name`, the amount `12.5`, the rate `"1.08150"` or `1.0815`, or `at` `-1`; the rule with the rate
`"1.08150"` or `1.0815`, `"sourceAmount":null` or its debtors' entries out of order; the sealed
part above against the `c_P` of project 2 (`Commitment`); the record above with `"generation":1`,
whose signature fails, so that it counts no `rpk`; and the list above with the label `Tess`, which
reads but whose entry counts none of its hashes, label or date. The expense above with
`"ext":[{"type":1,"flags":2,"value":""}]` last inside `money` reads with that group hidden and is left
out of balances, counted again once type 1 is understood, and is written back byte for byte; the same
entry in a share's `ext` does the same, and flags 1 there makes `money` read-only and still counted. A
device holding a tombstone at `rev` 3 with version hash `[0xa3; 32]` reads a version at `rev` 4, or
one whose `parent` is `[0xa3; 32]`, as unreadable (`after_tombstone`); the participant, project and
history readers refuse `{"deleted":true}`, and the expense and rule readers `{"deleted":false}` and a
tombstone with any other key. With `"ext":[{"type":1,"flags":0,"value":"AQ"}]` last in the project's
`name`, in a `budgets` and in a category entry of each form, in the rule's first payer entry and its
`payers`, in `ends`, the schedule's `rule` and `schedule`, and in the history entry's `target`, each
row reads and is written back byte for byte (backlog 37.44 (c)); flags 2 in a side entry hides
`template`, in `ends` `schedule`, in a `target` the whole history entry, and `"ext":[]` in `name` is
refused (`Empty`). An object of any layout whose `?` key is present as `""`, `[]` or `{}` is refused,
a required key holding one is not (`a_present_optional_key_never_holds_an_empty_value` in
[`v2_json.rs`](packages/ui/src/v2_json.rs), backlog 37.45 (a)). The JSON vectors above are unchanged
by both. The expense and the rule read with `expenseType` `transfer` or `gain` and are refused with
`Expense`, `EXPENSE`, `refund` or `""` (`Form`); the expense with
`"ext":[{"type":7,"flags":2,"value":"AQ"}]` last inside `money` reads, left out of balances until
type 7 is understood, and is still refused with `refund` (backlog 37.46 (b);
`an_expense_type_is_one_of_three_values_and_a_new_kind_rides_on_a_flags_2_entry`). Every vector
here and in "The expense under changed AADs" and "Signature pair" was pinned again on 2026-12-13
with v1's lower-case `expense` (backlog 37.47 (a)), each value computed again with Node.js and
matching. The JSON of the four rows above, `seed_P`, the four composite public
keys from their seeds (the ML-DSA-65 half by Node.js's Web Crypto `raw-seed` import, the Ed25519 half
by its OpenSSL), `pcert`, `c_P`, `verifier_hash`, S, the list entry's message, the three padded
account plaintexts and `sealed` were also computed with Node.js and match, and both halves of each of
the three signatures verify there (ML-DSA-65 with the label as its context, Ed25519 over M'); S with
generation 1 verifies under neither.

**Identity key** (15.8.1, 9.2, 15.5.1; `the_identity_key_matches_its_known_answers`,
`the_account_format_entry_matches_its_known_answer`, `identity_wraps_refused`,
`certificates_refused`, `a_friend_code_is_26_base32_characters_of_its_128_bits_in_groups_of_five`, `the_friend_qr_carries_both_full_digests_sorted` and the property
tests `a_certificate_with_any_one_bit_flipped_is_refused`,
`an_account_structure_with_any_one_bit_flipped_is_refused` and
`an_identity_wrap_with_any_one_byte_changed_is_refused` in
[`v2_identity.rs`](packages/ui/src/v2_identity.rs), which no build calls yet). Account c
`00000000-0000-0000-0000-00000000000c`, its identity key from the seed `[0x12; 32]`, master key
`[0x07; 32]`, project 1, device seed `[0x14; 32]`, every signature with `rnd` `[0x13; 32]` through
`sign_for_vectors`. A composite public key is given by the SHA-256 of its 1,984 bytes and a
signature by that of its 3,373 bytes. The account keys are the X25519 public key of the secret
`[0x09; 32]` and the ML-KEM-768 key of the seed `[0x07; 64]`, those of "Hybrid box"; every `ext` is
empty.

```
identity key                            = SHA-256 a228faec535214a1d9365f2b0c5a6e6e2dc894a08a1ad9803a9242f1b6523907
identity wrap plaintext                 = {"use":"identity","account":"00000000-0000-0000-0000-00000000000c","key":"EhISEhISEhISEhISEhISEhISEhISEhISEhISEhISEhI"}
its AAD                                 = 00000017636f756e7465642f76322f6964656e746974792d6b6579000000100000000000000000000000000000000c
project identity key (seed_P)           = SHA-256 c788b1802297f5c87ed495649e813d157a8f2240a03d62c7e9c743b720edc1e3
pcert_sig                               = SHA-256 5ea89a24f64be76309aa01535784d5e7ae4f53d1a21f9c498465504638f53d88
device key seed in project 1            = 9d0feb28adbdb3e7db973818698df33696847c6d6a58b91ab770c86dd9404b73
device key                              = SHA-256 acbb7d6a509278f21ac33e44ef1c76926559560e5d303f160a5b326be246a29f
cert, 4,046 bytes, its first 84         = 00000016636f756e7465642f76322f6465766963652d636572740000001000000000000000000000000000000001000000100000000000000000000000000000000c000007c038d99ab63697121c481693719e83
cert                                    = SHA-256 3e9005d0fd254b3322176a0ccbbe0762e14732266b0071f2cf4294ed49d47673
cert_sig                                = SHA-256 0ea163c71b3ea8a083545f3259fe656cb58d357a222b3fcd5479f8eeeb7b5d75
cert_hash                               = 1ecf1eb187dcfaddde33fd163f0cc26faa69d2dd4d4487d43089ea9cf86fd0a6
signer of the device key                = 601d9804019ee6025fd62735b38b50d6f9ab9343666639f2752bdcc01bf5b5d0
keys_stmt, 1,275 bytes                  = SHA-256 aded8a9ea4d89007e7c5bbae147eb006ee0d3be7544914e840b0ab3b969a074e
keys_sig                                = SHA-256 ebcd5349a7895e9c37e3c0cafec8d684dbf0b12f981ada143612f0a93802297d
friend code                             = CIQAL-B5AUI-VCPTS-R33MJ-WGF2Y4
friend code of f, seed [0x30; 32]       = TZU6I-G24DJ-FMWGC-5EQDE-BYLB7E
QR of c and f, either friend's row      = counted-fc1:EiAFh6CiKifOUd7Ymxi6x9PBhqiQLZ1-wjL5X0adXaCeaeQbXBpKyxhdJAZA4WH5kxeYWFJA2K1l2C6w5uFUFA
account format entry F, format 2        = 00000019636f756e7465642f76322f6163636f756e742d666f726d6174000000100000000000000000000000000000000c00000002000200000000
its signature, context format           = SHA-256 c400904b44bf7df8238d07f8c14691d70a2ce007019ff97a4a1418f4e59421d8
```

`pcert` is that of "Payload shapes", signed under `project-identity`; `cert` under `identity` by
the project identity key, `keys_stmt` under `account-keys` by the identity key. The friend code is
the first 16 bytes of its digest in RFC 4648 base32 without padding, grouped 5-5-5-5-6 with
hyphens (backlog 37.49 (b)). The wrap sealed by `seal_slot` in the
`identity-key` slot under the master key opens; it is refused under `[0x08; 32]` (commitment), for
account e (AEAD) and as a v1 pair (marker), and its plaintext is refused with its keys out of order,
an unknown or repeated key, the account in upper case or null, `use` `account-sk`, a `key` whose
last character carries non-zero padding bits or that decodes to 31 bytes, or a space; naming account
e, or holding a seed whose key is not the served identity key, it is refused for its binding. A
`cert` is refused in project 2, for account e or against another project identity key (binding),
signed by another key, under `project-identity` or with one byte of its signature cut (signature),
with a trailing byte, cut short, with its label changed, with a device key whose Ed25519 half is
zero or with a nil account (form); `pcert` in project 2, against another project or account identity
key, and signed under `identity`, each refused; `keys_sig` verifies for no other ML-KEM key, account,
identity key or X25519 length. F is refused below a pinned format 3, for account e, under another
key, signed under `identity`, with `min` 0 and with a trailing byte. One flipped bit anywhere in
`cert`, `pcert`, `keys_stmt`, F or their signatures, and one changed byte of the wrap plaintext, is
refused (property tests).

**Roster entries** (15.8.3, 15.5.1, 15.8.4; `every_kind_matches_its_known_answer`,
`the_sealed_part_binds_its_entry`, `entries_refused_by_the_reader`, `chains_refused_by_the_walk`,
`a_revocation_replaces_the_key_and_its_certificates`,
`the_confirmation_tag_binds_the_key_and_the_entry`,
`a_vouch_counts_only_from_a_member_at_a_head_of_the_chain` and the property test
`an_entry_with_any_one_bit_flipped_is_refused` in [`v2_roster.rs`](packages/ui/src/v2_roster.rs),
which no build calls yet). Project 1, the keys of "Identity key" above, every entry with an empty
`ext`, each signed under `roster` with `rnd` `[0x13; 32]`. One chain, sequence 0 to 6, one entry of
each kind, walked as a whole:

- 0 `genesis`: c as admin and e `00000000-0000-0000-0000-00000000000e` as member, nothing omitted,
  the `cert` and `cert_sig` above, signed by c's device key;
- 1 `member`: c, index 0, role admin, its signing key c's project identity key, which signs it, box
  key 0 of the master key `[0x0e; 32]`, `c_P` of `rpk_0` from the recovery key `[0x1a; 32]`,
  `sealed` the hash of the sealed part below, no vouch and no trailer;
- 2 `format`: `min` 2, signed by c's device key;
- 3 `device`: the `cert` of a second device of c, device seed `[0x15; 32]`, signed by its key;
- 4 `role`: e made admin by c's device key;
- 5 `rotation` of kind switch from epoch 1 to 2: previous head zero, new head `[0x2b; 32]`, a 0,
  no `prev`, `live` 0, V_2 that of `[0x09; 32]`, one box naming box key 0 with `box_hash`
  `[0x2c; 32]` (the heads and `box_hash` stand in for those of 15.10), by c's device key, with the
  confirmation tag under `[0x09; 32]` as its trailer;
- 6 `revoke`: c's project identity key replaced by the key of the seed `[0x18; 32]`, which signs it,
  both device `cert_hash`es ascending, box key 0, generation 0, `c_P` next that of `rpk_1`, with the
  trailer of `rpk_0` and its signature over E under `rsk_0` (15.8.4).

```
kind      E bytes  SHA-256 of E                                                      SHA-256 of sig                                                    roster_hash
genesis   7,572    24ad8e68c590b9953bb185fc6f6092847d0fd63eec32d07232eba594921f1e37  927d72ead14f937d734213bbf82e9285b5481afc56feb2abd4f0b7ffe078415c  cef9698fa1b4526f1eb21e4301748dd1e9c62572376aeab98d6e01da94bb9601
member    3,426    83fe70c224f1a68e2e5a0b4a1093e4393260a471be5b6601d8fc8db02efa7ee9  fe745cc8ee77d7d27a0c653b21aee629a6691e5f7c680d9a5c58f588532dbc65  e2eb7aaa3c81f753d1214741cd4470da3f74c7170c9b694af26e7d0807b32752
format    142      01f880d010d134abfc8f39c6a64120c8497c780eb4571127a88f83c3b270c1be  c70c97149afe64828588f2425a0559606e103d8a10ea05704fc913a25c6a34e5  443ecc60e8f322786c3d43dd217718ea6b2b34164d527fca54101c5718fb1713
device    7,527    12b5e27b2ceea65ca41a45e5e914cc8f4c47fd29ad07dd8c87ee1b2a0f1f3dd5  f1faf7c604a5b7dd63e7bb5cc9b2d61017e67daabe4e8ee1fb2fc1cb271366bf  0a7c9becf3b880c1f16010bd7617bd5124c74b5c22601e81f144c0119a7cf265
role      160      d141a34bb3d61252403241556a6af522cbc006d9df6e5fbe45a629b8c51e1f0c  8df4306df4e03d1c07bf0bcfb3c64874b24a19f10fcb26eab4a4ed4c395fd88a  69e5a196b3740575de33511dd8d4ff3c78764b2e5b05826bbffcc8e71bad9989
rotation  371      79691d35e21123b6e37aa0a1b5a93db38f642b1cbe35292dca1712e8cee7fa1f  b558c9480843c0189682ab3daaa0a4c3f8c7868378229354569e380fc80b324c  217e68c2e0c886fbbf84631aa5b00593bf542db11a17462a7d97231959e6eab7
revoke    4,224    d6e64bb817229840ec850ee50e8bdead42c775e05ccd60fae89ca3a82b09c228  9fda74bde8cb2fbaba3047bd5ea4bb56de70f3b9b5b799123d92a15fe2e16850  41fabe13d5971bf93f0d6d3d813814937a4cf18ec0456b4a5f1e2c813b64d499
```

```
E of the format entry  = 00000018636f756e7465642f76322f726f737465722f666f726d6174000000100000000000000000000000000000000100000008000000000000000200000020e2eb7aaa3c81f753d1214741cd4470da3f74c7170c9b694af26e7d0807b3275200000020601d9804019ee6025fd62735b38b50d6f9ab9343666639f2752bdcc01bf5b5d000000002000200000000
E of the role entry    = 00000016636f756e7465642f76322f726f737465722f726f6c650000001000000000000000000000000000000001000000080000000000000004000000200a7c9becf3b880c1f16010bd7617bd5124c74b5c22601e81f144c0119a7cf26500000020601d9804019ee6025fd62735b38b50d6f9ab9343666639f2752bdcc01bf5b5d000000011010000000000000000000000000000000e000000010200000000
confirmation tag       = 4388a28b425c12d672f9ba11f4f8a46dbd8b680f0dc0b13b5bbead554d4da28e
join tag, key [0x08; 32], over the member entry
                       = b4ddb45dfeead43dbb885aeab0d14c59fa46c515f51acd2d722a9ba556021f2d
box key 0, X25519      = 6602e3493237d4abb0e48bd0a5377d51757a893f31db3c9942db5959ad424d77
box key 0, ML-KEM-768  = SHA-256 10b577340b51961af61185442667d3046475e0d5dcbae75fc33d999144f633ff
box_key_hash           = 43182b49d218558774865238f33b0c9405882611c9a28229e425aba8b47eeab0
box-key record R, 1,306 bytes
                       = SHA-256 7c044bfe784961b3654176def27bbcba13a41d8abd96d6920af0375967bbdfc6
its signature by c's project identity key
                       = SHA-256 a0e6c6ce49b6e83753f9129ad4b238bc92426eadc096dd15dec741e4fec4928d
genesis instance of c  = 6ecba6b39bbcd5948029bcd71b3742a86d05427b476f6d3f4f17a01612ed5472
sealed                 = 1904c0f4402f266c9fc014daf49a8de89e87f7b27499b51e1c75a414941ebf3d
```

The sealed part is c's: salt `[0x1d; 32]`, name `Carol`, `pcert` and `pcert_sig` above, `rpk_0` at
generation 0; sealed in `roster-sealed` under the key of epoch 1, `[0x08; 32]`, with the nonce
`[0x05; 24]`, its `ct` is 21,919 characters of SHA-256
`857ea80e06e262e85b7178b373c278dff744d117c7de9f065a50187cdf087864`; it opens there and not under the
`roster_hash` of another entry. Each entry reads back to its own bytes. The walk refuses an entry
at a sequence other than the next, another `prev`, a signature by another key or under `identity`,
a trailer on an entry that takes none, a member entry that starts an instance with neither vouch nor
join tag, another signing key for a running instance or a role above its genesis membership, a
`c_P` bound late without the recovery signing key, a format entry by a member while there is an
admin, or with `min` other than one above the counting one, a role entry by a key with no instance
or for an account with none; the revocation with `c_P` of another generation, without its trailer,
or signed by the key it replaces. After it, c's first device no longer counts and its signatures are
refused at a later head, and the counting format is 1 again, its entry's signer revoked. The reader
refuses an entry with a trailing byte, a list out of order, a `genesis` at sequence 1 or a member
entry at 0, a switch with a notice, a rotation of kind 3, a removal without `claim_secret_hash` or
without instances, a self-heal with its gap reversed or a notice of reason 7, an epoch above 2^31 -
1, a role 3, a member reference of kind 3, `min` 0, a link-only member without `fetch` or an
account with one, a signing key that does not parse, a `genesis` whose memberships and omitted
accounts meet, and an unknown kind. A vouch counts when signed at a head of the chain by the device
key of an account member there (any account member, backlog 37.50 (a)), for the
member and project its entry names, with a role not below the entry's, an admin role only from an
admin; it is refused for another member, from a key with no instance, at a head the chain does not
hold, signed under `identity`, or with a join tag beside it, and a join by link is refused as admin.
A vouch by c's first device at the head of entry 1 counts for an entry after entry 5 and not after
the revocation at 6, and one by c's second device at the head of entry 3 the same; the first counts
nothing either after a removal of c at 6 (backlog 37.52 (b);
`a_vouch_counts_only_while_its_voucher_still_counts_at_the_entry`). One flipped bit anywhere in an entry, its
signature or its trailer is refused, and in the rotation entry's tag fails the confirmation. The
vouch's own bytes are pinned below ("Forward epochs"), for an account f, since e's entry continues
its genesis instance and carries none (backlog 37.53 (a)); the server's `ENTRY_MISMATCH` checks of a
genesis stay owed with 15.10 below.

**Signature pair** (15.4.1; `the_signature_pair_matches_its_known_answers`,
`signature_pairs_refused` and the property test `a_signed_row_with_any_one_bit_flipped_is_refused`
in [`v2_sig.rs`](packages/ui/src/v2_sig.rs), which no build calls yet). The expense of "A row under
an older key" below, padded to 512 bytes, at `rev` 1 in project 1, author account c, signed by c's
device key above, `seq` 1, `parent` zero, `roster_head` the `roster_hash` of the genesis entry above,
empty `ext`, `rnd` `[0x13; 32]`. M is 742 bytes: the first bytes below, the 512 padded bytes, then
the last bytes below.

```
M, before the payload  = 0000000e636f756e7465642f76322f726f77000000100000000000000000000000000000000100000007657870656e7365000000100000000000000000000000000000000a00000008000000000000000100000200
M, after the payload   = 00000011010000000000000000000000000000000c00000020601d9804019ee6025fd62735b38b50d6f9ab9343666639f2752bdcc01bf5b5d000000008000000000000000100000020000000000000000000000000000000000000000000000000000000000000000000000020cef9698fa1b4526f1eb21e4301748dd1e9c62572376aeab98d6e01da94bb960100000000
version_hash           = bf81c82804e23e9b50fd5ac81c2bd0db9fb6401ea43c4da86ad3f078738239ef
signature, context row = SHA-256 9c2b021c2f33b898f79e2530124776260422a5804eb1b65d610cd34103387f60
sig_plain, 3,523 bytes = SHA-256 0910767c40f5825f73ba953893439ab710d03e037d25fe7094be75207afd4a35
its pair in `sig`, epoch 1, key [0x08; 32], nonce [0x05; 24]
                       = ct of 4,771 characters, SHA-256 fcfdec95de0c059e36d1ae3dee8d9f86af5a616c8a00baec3855c2b97ff19edd
rev 2, seq 2, parent the hash above
  version_hash         = 9a41073909dea1b4905f3b7f7fb5998122972701d40362ee3f68b3a9d1c13922
  signature            = SHA-256 ad64f43b146873e403327c46c3629d0ec752f0ffd1269347b8c4569bb08fc00e
kind 2 at rev 1, label counted/v2/convert, context convert
  version_hash         = 0a509cc6cc46a6dfb057984cbc1b59da8605608d1f0af06bb67b18f0d8c01e99
```

The `sig` slot's AAD names the signed slot as bytes, then its ids and `rev`: the pair opens for
`rev` 1 and not for `rev` 2. Refused: kind 2 with a non-zero `parent`; kind 1 signed under
`convert` and kind 2 under `row`; the second device's signature at a head before its `device`
entry (it counts at the head after it); an unknown `roster_head`; author account e for c's device;
a signature by the project identity key, which is no device key; any version at a head after a
`format {3}`; c's first device at a head after its revocation. A kind 2 reads `Unverified` once
the reader's roster holds a counting `format {2}`, whatever head it names: one naming the head of
entry 1, before the format entry, reads `Unverified` against entries 0 to 3 and verified against
entries 0 and 1 alone (backlog 37.51 (b)); the row above, read against the whole chain, is
`Unverified`, its signer revoked at 6.
M refuses the `history` slot with an id, the `sig` slot, an `expense` without `rev` or at `rev` 0;
`sig_plain` with a trailing byte, kind 3 or cut short. One flipped bit of the payload or of
`sig_plain` is refused.

Every value of "Identity key", "Roster entries" and "Signature pair", the composite public keys from
their seeds included (the ML-DSA-65 half by Node.js's Web Crypto `raw-seed` import, the Ed25519 half
by its OpenSSL), the HKDF and HMAC steps, base32, the X25519 and ML-KEM-768 box keys and the
XChaCha20-Poly1305 pairs with their commitments, was also computed with Node.js and matches; both
halves of every signature verify there (ML-DSA-65 with `counted/` and the context as its context,
Ed25519 over the prefixed message), and under another context neither does.

**Forward epochs** (15.10, 15.8.3, 7.1; `the_keyring_page_matches_its_known_answers`,
`keyrings_refused_by_the_reader`, `a_row_under_an_older_key_opens_through_the_keyring`,
`the_switch_rule`, `the_rotation_box_matches_its_known_answer`,
`the_sealed_epoch_matches_its_known_answers`, `live_bounds_every_served_row`,
`the_escrow_epoch_matches_its_known_answer`, `a_chain_of_pages_opens_one_page_per_512_epochs`,
`a_rewind_is_a_server_fault`, `a_repair_is_settled_by_the_rows_and_never_reverted`,
`the_signed_rotation_entry_matches_its_known_answers`, `a_device_follows_a_signed_chain`,
`live_moves_only_by_a_signed_removal`, `a_self_heal_and_its_gap_fill_match_their_known_answers`,
`a_long_gap_takes_one_entry`, `bound_pages_and_verifiers`,
`a_walk_crosses_a_role_grant_with_no_key_of_the_epochs_it_crosses`,
`a_rotation_box_with_any_one_bit_flipped_does_not_open` and the property tests
`every_row_opens_at_every_epoch_after_any_mix_of_switches_and_removals`,
`a_page_pair_with_any_one_bit_flipped_is_refused`,
`a_served_rewind_or_fork_never_lowers_a_pin_or_rewrites_a_held_key` and
`a_fresh_device_never_takes_a_roster_shorter_than_its_key` in
[`v2_keyring.rs`](packages/ui/src/v2_keyring.rs); `rotation_entries_follow_one_another`,
`a_vouch_and_the_member_entry_carrying_it_match_their_known_answers`,
`a_compromise_commit_writes_its_entries_in_order`, `a_cannot_open_notice_matches_its_known_answer`,
`the_box_keys_and_fetch_match_their_known_answers`, `a_genesis_is_checked_against_what_the_device_knows`
and the property test `a_compromise_entry_with_any_one_bit_flipped_is_refused` in
[`v2_roster.rs`](packages/ui/src/v2_roster.rs); `wrap_escrow_at` and `open_escrow_at` in
[`crypto.rs`](packages/ui/src/crypto.rs); no build calls them yet). Project
`00000000-0000-0000-0000-000000000001`; keys `[0x07; 32]` at epoch 0, `[0x08; 32]` at epoch 1,
`[0x09; 32]` at epoch 2 and, outside the Pages vector, `[0x20 + e; 32]` at every epoch e from 3 to
223 and `SHA-256("counted/v2/test-key" || u32_be(e))` from 224; nonce `[0x05; 24]` wherever one is
drawn; account `00000000-0000-0000-0000-00000000000c` as the recipient of account boxes; the
composite keys of "Identity key" and "Roster entries" above, each signature with ML-DSA's `rnd`
`[0x13; 32]` and the context `roster` for roster entries, box-key records and vouches, `identity`
for device certificates and `cannot-open` for the notice. Every box uses the ephemeral X25519
secret `[0x03; 32]` and the ML-KEM-768 encapsulation message `[0x04; 32]`, and is sealed to box key 0
below unless it names another recipient. JSON payloads are padded with spaces as `pad_json` does
([`lib.rs`](packages/shared/src/lib.rs)). The signed rotation entries follow entries 0 and 1 of
"Roster entries" above: the switch from epoch 0 to 1 at sequence 2 (previous head zero, the head of
epoch 1 below), then the entries from epoch 1 to 2 at sequence 3, each by c's device key with one
box, that of its key to box key 0, and its confirmation tag as its trailer.

- **Keyring plaintext and pair** (15.10.2): the head of epoch 2 below, sealed under `[0x09; 32]`,
  opens through the keyring reader only, and not as an escrow wrap, not under the key of epoch 1,
  not with epoch 1 or 3 in its AAD, and not with a, `prev` or `live` changed in its clear fields.
- **A row under an older key**: the expense pair of "The expense under changed AADs" at epoch 1
  opens at epoch 2 with the keyring below; with its clear epoch changed to 0 or 2 it fails; a reader
  holding only the key of epoch 0 treats it as a key change to follow.
- **Keyrings refused**, each sealed correctly so that only the reader's checks refuse it: a missing
  epoch (0 and 2 under epoch 3), a repeated epoch, a listed key equal to the sealing key or to
  another listed key, another project, an `epoch` field other than the AAD's, `live` above
  `epoch` or below f, an unknown field, a 31-byte key, an empty `keys`, 513 entries, a `prev` on
  the page that lists f and none on a page above it. A page's `ext` reads back.
- **The switch rule** (15.10.4): a device at epoch 1 takes the key of epoch 2 with the head below,
  and refuses it when the keyring lists another key at epoch 1, when the box names epoch 3, and once
  it has pinned epoch 2, its state unchanged.
- **The rotation box** (15.10.4): its plaintext, below, opens under box key 0 for that project,
  account and epoch only; the box to the link-only device `00000000-0000-0000-0000-00000000000d`,
  `to` `device:00000000-0000-0000-0000-00000000000d`, is refused by an account with those 16 bytes,
  and `to` in upper case or without hyphens is refused. One flipped bit of its ephemeral key,
  encapsulation or `ct` does not open.
- **The sealed epoch and more sealed epochs** (15.10.1): the participant payload with `kep` 1,
  padded to 256 bytes, opens at epoch 1; with `kep` 2, `"1"`, `01`, `1.0`, `-1`, `1e0`,
  `2147483648` or `kep` named twice, each sealed v1 under `[0x08; 32]`, it is refused; without
  `kep` it is refused when served with a stored epoch and read otherwise. The staged rewrite to
  epoch 2 replaces the value in place; `{}` becomes `{"kep":3}`, only the top-level `kep` is
  replaced, a JSON array is resealed as it is. The member-key entry of "Member-key entry and rotation
  plaintext" with `kep` 1 is that entry with `,"kep":1` before its closing brace, padded again. A
  v1 row with no stored epoch, sealed under `[0x07; 32]`, is read at epoch 0 by a device at epoch 2.
- **`live`** (15.10.2): a fresh device that opens the head of epoch 2 with `live` 1 reads no row
  below epoch 1, its own sealed epochs aside, and refuses a later head with `live` 0. Before F2b a
  device that follows one step takes a `live` other than its own only at the new epoch.
- **The escrow epoch** (7.1): the typed escrow wrap of `[0x09; 32]` under `[0x07; 32]`, plaintext
  below, opens as a candidate for epoch 2 and for no other, nor for another project; a wrap with no
  epoch is no candidate for epoch 2.
- **Pages** (15.10.2): the key of epoch e being `u32_be(e)` repeated eight times, the closed page of
  epoch 512 listing 0 to 511, and the head of epoch 514 listing 512 and 513 with `prev` its
  `keyring_hash`, `live` 0. A device holding the keys of 513 and 514 opens the head, fetches the
  closed page by hash and reads a row at epoch 3; the chain is refused when another closed page is
  served, when the head lists another key at 512 than the device held, when `prev` names a page,
  correctly hashed, of epoch 511, and when the key of epoch 3 is listed again at 513.
- **`live` in a switch** (15.10.2, 15.10.4): a head of epoch 3 with `live` 3 after the head of epoch
  2 with `live` 0 is accepted under the signed entry of kind removal by c's device (an admin's), its
  epoch 2 then unreadable, and refused under one of kind switch; a head with `live` 0 after one with
  `live` 3 is refused.
- **A rewind** (15.10.7): the head of epoch 1 served to a device pinned at 2 is refused as a server
  fault, the device keeping its key and pin; a rotation entry from epoch 1 to 3 is refused by the
  walk, as the server refuses it with `ENTRY_MISMATCH` (owed below).
- **The signed rotation entry and the entry in clear** (15.10.4): the entries below; each walks; a
  copy whose V_2 is the verifier of `[0x0a; 32]` is refused (and self-heals), as is a head whose
  clear fields the entry does not bind, an entry whose tag fails, and the walk to epoch 2 with the
  entry of epoch 2 missing. The removal binds the head of epoch 2 with `live` 2 and names e's
  genesis instance and `claim_secret_hash` `[0x2d; 32]`.
- **The confirmation tag** (15.10.4): `k_confirm` and the tag below; the entry is refused with one
  bit of its tag flipped. A fresh device holding the key of epoch m takes its roster view from the
  entry of m, which it confirms, or from the head its vouch names, and refuses a roster served
  shorter, for m from 1 to 6 and any cut of an 8-entry chain that keeps its first rotation.
- **A repair** (15.10.4): a device that held `[0x08; 32]` at epoch 1 and opened the head of epoch 2
  is served a head of epoch 3 listing `[0x0c; 32]` at 1, with the expense above, which opens under
  `[0x08; 32]` and not under `[0x0c; 32]`: a repair, due at epoch 1. A fresh device that took
  `[0x0c; 32]` as listed accepts the repair head of epoch 4 listing `[0x08; 32]`. Served a second
  row at epoch 1 that opens under `[0x0c; 32]`, the device finds a fork; a head of epoch 5 listing
  `[0x0c; 32]` at 1 again is refused by both devices.
- **The box keys and `fetch`** (15.10.4): for master key `[0x0e; 32]`, box key 0 is that of
  "Roster entries" above with the `okm` below, and box key 1 below; `fetch` for `fetch_secret`
  `[0x0b; 32]`.
- **A self-heal** (15.10.4): a device holding `[0x08; 32]` at epoch 1 that followed neither 2 nor 3
  writes the head of epoch 4 under `[0x24; 32]`, built from the head of epoch 1, with the marker
  `{"from":2,"to":3,"gap":true}`, below, under a self-heal entry with gap run 2 to 3 after the
  switches to 1, 2 and 3. A device at epoch 1 follows it, epoch 2 unreadable. A self-heal entry whose
  gap run does not end at the epoch before its own, or that raises `live`, is refused by the walk,
  as is a head whose run does not start after a listed key at or above `live`; a marker with `gap`
  false, and one over an epoch the page also lists, are refused by the reader.
- **A gap fill** (15.10.4): the fill of epoch 2 with `[0x09; 32]` under `[0x24; 32]`, below; a
  device at epoch 4 takes it, and refuses a fill of epoch 2 with `[0x0a; 32]`, whose verifier is not
  V_2, and a fill of an epoch the chain does not mark. The head of epoch 5 under `[0x25; 32]` that a
  switch then writes, below.
- **A missed self-heal** (15.10.2): a device pinned at epoch 1 that never saw the head of epoch 4
  follows to the head of epoch 5 and reads epoch 2; the same head with a marker over epoch 1 is
  refused.
- **A long gap** (15.10.2): the head of epoch 700 under its key, listing `[0x07; 32]` at 0,
  `[0x08; 32]` at 1 and `{"from":2,"to":699,"gap":true}`, accepted under one self-heal entry at
  sequence 2 from epoch 699 (previous head `[0x0d; 32]`) with gap run 2 to 699.
- **Bound pages and verifiers** (15.10.2, 15.10.4): a head of epoch 3 listing `[0x0c; 32]` at 1, which
  a device that verified the entry of epoch 1 refuses since its verifier is not V_1, and from which
  it self-heals; a head of first epoch 2 whose `prev` names the head of epoch 1, refused.
- **A walk across a role grant** (15.10.4): a device holding only `[0x08; 32]` walks from epoch 1 to
  4 across a role grant at sequence 4, reading epochs 2 and 3 from the head.
- **A cannot-open notice** (15.10.4): the signed bytes of the notice of box key 0 at epoch 2 by c's
  device key, and its signature, below; it verifies under `cannot-open` and not under `roster`.
- **A compromise commit's entries** (15.10.5): after entries 0 to 6 of "Roster entries" (6 being
  the revocation by the key of `[0x18; 32]`), 7 the certificate under that key of the device key of
  seed `[0x19; 32]` (derived for project 1 as 15.11 says), signed by that device key; 8 c's member
  entry under the new identity key, index 1, box key 1, `c_P` of `rpk_1`, no `sealed`; 9 the
  rotation from epoch 2 to 3 by the new device key, previous head `[0x2b; 32]` (entry 5's), new head
  `[0x2e; 32]`, V_3 that of `[0x23; 32]`, box key 0 with `box_hash` `[0x2c; 32]`, tag under
  `[0x23; 32]`; and the record of box key 1 signed by the new identity key. Accepted; the same
  rotation by the old device key, a certificate signed by the old identity key after the revocation,
  and the rotation with the new certificate missing, each refused, as is one flipped bit of any of
  the three.
- **A genesis** (15.10.4): a device that recorded e's membership as deleted, that is not named, or
  that can open a membership the genesis leaves out, refuses the genesis of "Roster entries" as a
  fork; one that knows e as admin keeps it and reports e.
- **The vouch** (15.8.3): c's device vouches for account `00000000-0000-0000-0000-000000000017`
  (f), identity key of seed `[0x30; 32]`, as member at the genesis head; f's member entry at
  sequence 1, signed by its project identity key from master key `[0x31; 32]`, box key 0 of that
  master key, no `c_P` or `sealed`, carries it. The vector names f and not e, as first asked here,
  since e's first member entry continues its genesis instance and carries no vouch (decided by
  the owner on 2026-12-13, backlog 37.53 (a)). Its `pcert` checks against f's
  identity key; one by another identity key, one naming another project key, or one whose signature
  fails, is refused.

```
head of epoch 2, live 0 = {"use":"keyring","project":"00000000-0000-0000-0000-000000000001","epoch":2,"live":0,"keys":[{"epoch":0,"key":"BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc"},{"epoch":1,"key":"CAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAg"}]}
its pair, commitment    = 3ede9acc1f4d0285e182d3adca149f7b50a888c26f32133f1f4ad48c344ea7c6
its ct                  = v2:AAAAAj7emswfTQKF4YLTrcoUn3tQqIjCbzITPx9K1Iw0TqfGv+QB49IkmJOmPjgqgN0SOTqoQyOKtnVdHl3HkN93HoQhIWcF1dYu2Cmjzc1VRULXpkhHSTQ1E0S9O4Z/yktPGJJ2QOhRCqFX+1pDZHQxlleQgwuSnlz9OjaI63y0bS1CpQ/lOK9A0wD1dqwVHsHPmLOThZpbfMOm+tQE9355u9Ax7L+gROkY8VBy//LV0+wSxtzU7jE45dya5kEOYXZmNmRPkE7BNaOnXJr3HSnyw6lyDHypLA2R0h2wELH6Z8dPDN/nR36BtvfpDqVhsoASdh4gmpw3EXdO+9KqRHfgS+fXB+mVhuLW9c+nHEX2OQ==
its keyring_hash        = 402d70d39dcc812aa1d7e61ecacdf9acf0a89e6b379f9eeeb2b8036966893344
head of epoch 1         = {"use":"keyring","project":"00000000-0000-0000-0000-000000000001","epoch":1,"live":0,"keys":[{"epoch":0,"key":"BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc"}]}
its keyring_hash        = 0c0d1c6945e5a2f40f7e3a22b11cff7512f506611d37f4f96073b44519a5fcc3
head of epoch 2, live 1 = {"use":"keyring","project":"00000000-0000-0000-0000-000000000001","epoch":2,"live":1,"keys":[{"epoch":0,"key":"BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc"},{"epoch":1,"key":"CAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAg"}]}
closed page 512         = 33,778 bytes, SHA-256 0187f1758a3bf9f16980d95f002ddecda3a61ffc7ab645745b9c0a35809481b0, keyring_hash 48be514a956ce6947805041f1d8f2a3716099ed357b9fd91b38bff032e49ecbe
head of epoch 514       = 281 bytes, SHA-256 d0039b0eb8a83284b39e740a8d707d20171029d7903985c03d4746053eef0f51, keyring_hash 2001926048edbebe7c389b28278c7326c8b9a58a6195d1f88371d1c2348425ea
rotation box plaintext  = {"use":"rotate","project":"00000000-0000-0000-0000-000000000001","to":"00000000-0000-0000-0000-00000000000c","key_epoch":2,"key":"CQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQk="}
its ephemeral key       = 5dfedd3b6bd47f6fa28ee15d969d5bb0ea53774d488bdaf9df1c6e0124b3ef22
its encapsulation       = SHA-256 4ff6f348d5cfbb88b40f5b1a07dd21b8962f95f5cb879ef89a5669b70d185daa
its ct                  = dd8a3b0d3d2b9546ce301e0dcb993ea7063843cad96fae9b8c8f25766a924d2986889638b14bd35c9b255bc7d11a709e89480a2ef7f6ee53cedbf1f6dc6de391873847dd3903a7fb3f86989d6286c6775cd0f783f7c46d5d85362f810ca565cc7c6414f91e0046cb57f7de5ea5163e9742a2e3b178aec43673520a9abf7e23fee8b465e4cee0b72846a6c4d4b5216bc5b8bb81b7ab060a662e7030f931bf92dfe047f1d266028fd0d5bee20ca03178ff4f3ad12dc72570b6b9784d97358d46d2
its box_hash            = 067b38d4f0fe3346d08b58e3815206ca03ae6ae9675f039ddb3c2e75b96b2768
to the link-only device = {"use":"rotate","project":"00000000-0000-0000-0000-000000000001","to":"device:00000000-0000-0000-0000-00000000000d","key_epoch":2,"key":"CQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQk="}
its box_hash            = b0313d8c99099d89e626a37249fc1509cb8d387d41c89948546bc4a7a121bc74
participant, kep 1      = {"name":"Alice","eid":"00000000-0000-0000-0000-00000000000b","slot":"participant","kep":1}
participant, kep 2      = {"name":"Alice","eid":"00000000-0000-0000-0000-00000000000b","slot":"participant","kep":2}
member-key entry, kep 1 = 2,048 bytes, SHA-256 78362cb8a63031145b200aa1b7542af7146da6b266992c7306ec1de04708ac58
escrow wrap, epoch 2    = {"use":"escrow","project":"00000000-0000-0000-0000-000000000001","epoch":2,"key":"CQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQk"}
box key 0, okm          = bd0cd6db23c89210e84262737f3bd4e1a12c1ab7a18b8a1515aef3def4e42bc9a2d2f3d2c3452f49920f3d7ac66e4fe40df451f98387f3efae64657a25029035baec0ce8c44ff2fb6cf3d4c74a63b6e691ddd7b531230e5c0af680544e1e3e10
box key 1, okm          = 8eeb0a94061d8930dec50292443056b4649b40913dacfb5e8a9a4f287fc0219004312eb5e17e5d8950a72a0171762673bdf3ab8a00425af9d78e612e9bec222e76264c15bdcabe4c86f062b9f048bc4bfbb8f2cda026ff11f43bdd20b6d99c94
box key 1, X25519       = 9886cc1c9ecad209c277390b9bf89a9d841a1b9f96de6a887e00ec2a8331513f
box key 1, ML-KEM-768   = SHA-256 0bfdbe53e47d307a6a062cbe3a47136623c698a605b324d824b65161c98ef9fb
box key 1, box_key_hash = fb7886ffc7272fb659f2b66f5f9c0a5d598bb81c6de64779370b5c9bf5d845d6
fetch                   = 2df363a5446fe98c6b93c5641516f252a058753b73962728b1e8b579a6ca3a34
k_confirm, epoch 2      = 3eb8c92c85cfd58ad7a5820c518d1ca7b8c600b70e412eb66d0ce4ea2ed174d6
tag of the switch 1-2   = 85a8ab3104b4dfecf64e42a3058f3bf55e785009b3bc884aaf8a295077dcaf9a
E of the switch 1-2     = 0000001a636f756e7465642f76322f726f737465722f726f746174696f6e0000001000000000000000000000000000000001000000080000000000000003000000200b66ad4816f1be5fcd71aa728d7be6eff5634872f703562b158e0b8d214be1de00000020601d9804019ee6025fd62735b38b50d6f9ab9343666639f2752bdcc01bf5b5d000000001010000000400000001000000200c0d1c6945e5a2f40f7e3a22b11cff7512f506611d37f4f96073b44519a5fcc3000000040000000200000020402d70d39dcc812aa1d7e61ecacdf9acf0a89e6b379f9eeeb2b8036966893344000000040000000000000000000000040000000000000020c7d71b34e0bc546eeeb242052f4bdee3a81b9ac6245b378ac3d4a76a119897e60000004043182b49d218558774865238f33b0c9405882611c9a28229e425aba8b47eeab0067b38d4f0fe3346d08b58e3815206ca03ae6ae9675f039ddb3c2e75b96b27680000000000000000000000000000000000000000
self-heal head, epoch 4 = {"use":"keyring","project":"00000000-0000-0000-0000-000000000001","epoch":4,"live":0,"keys":[{"epoch":0,"key":"BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc"},{"epoch":1,"key":"CAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAg"},{"from":2,"to":3,"gap":true}]}
its keyring_hash        = 4d895d32a08ff701ffc49a37b46765841f0f3c36ff69cf176c722964416aa959
gap fill of epoch 2     = {"use":"fill","project":"00000000-0000-0000-0000-000000000001","epoch":2,"key":"CQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQk"}
its AAD                 = 00000017636f756e7465642f76322f6b657972696e672d66696c6c000000100000000000000000000000000000000100000004000000040000000400000002
its ct                  = v2:AAAABGPYTTX0fldxMLOWG4zAf04m6DGM52zVNEzSE6tAeAPeQmlq+1Z1k+QPcbzdSl6g8fOJPdn/UFk7HSUJO9CKfqBD721IAm75xGk568lbNmX2tJbL3flgZvC01ivN0+RrFbGUUFyD2JyFNK3ty1676WE/BIbSU1tVQ5hi0TcxzGiPtxy3mOWVOAkZi7cWrxv5cBosNCofcGJydM8XJtrLxfoKZaujBOLvMrycIPfj
head of epoch 5         = {"use":"keyring","project":"00000000-0000-0000-0000-000000000001","epoch":5,"live":0,"keys":[{"epoch":0,"key":"BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc"},{"epoch":1,"key":"CAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAg"},{"epoch":2,"key":"CQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQk"},{"from":3,"to":3,"gap":true},{"epoch":4,"key":"JCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQ"}]}
its keyring_hash        = 34665b782150b7157e77a71f237db61e20cc8a070bec03d943f8bf60f85d2448
head of epoch 700       = {"use":"keyring","project":"00000000-0000-0000-0000-000000000001","epoch":700,"live":0,"keys":[{"epoch":0,"key":"BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc"},{"epoch":1,"key":"CAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAg"},{"from":2,"to":699,"gap":true}]}
its keyring_hash        = ff0dc5794f36fa09e547e82ba11b3c8d515b398098a1fc973b9a01afad50e6b5
cannot-open notice      = 00000016636f756e7465642f76322f63616e6e6f742d6f70656e000000100000000000000000000000000000000100000004000000020000002043182b49d218558774865238f33b0c9405882611c9a28229e425aba8b47eeab0
its signature           = SHA-256 f8d8686fbeaceeeb94b48569517ba8743162fe2a73a019c851eb3caf253394db
vouch message           = 2,109 bytes, SHA-256 c564f14895b2bf938c2db8a66236afbaf4a8f8b7372953fdf713885bfaf341bb
vouch                   = 5,526 bytes, SHA-256 7874b4923609df6d6d28f2bd4d05eeef4735f85b20deee9982372aab1f6be717, signature SHA-256 f3ee855e75eac0157523e068f0e274c2b6345ee0f577b83faca9f86964eeb0b2
f's member entry        = 8,888 bytes, SHA-256 bb4f84615e86e636d3318f14f446aa7a64d71bbb861d437c01596fd7d99662aa, signature SHA-256 006d43cce866aa85f73e2e7c434e60f60e562787b3e4af4f46eed5a2554f285d
its roster_hash         = 1e14cfc464466b8298688b795f970fa01f7aee3bfd5abc7ed1c67071ccac67ea
record of box key 1     = SHA-256 776780ab9489949dc9aa3965a75a21ccc92d57f720d5cde1c4163522f255d1ae, signature SHA-256 35094104975e406b8ad34307812d12758127d45cf8f0df85e761edbeabbfe023
```

```
entry       E bytes  SHA-256 of E                                                      SHA-256 of sig                                                    roster_hash
switch 0-1  371      98bc3ee9a1d308670b74ab2172409e2dd7d228a55163cb44b0e577c698cd69dd  67bfd65298b75697506483e0b24d337293b22f74fc6dee832d3c5a5816d2d81e  0b66ad4816f1be5fcd71aa728d7be6eff5634872f703562b158e0b8d214be1de
switch 1-2  371      0aa84483395d4d31b6f1b1b1505f02440abb42239ddfd7b9aa8aaabef6c302b9  bab5a24e6a9447249b2c140da183604e410dc9f5c9fa5d014d119644501a00c0  48cb3e6112187e89173cae136fdc37675f74369ac3779156d5fd190f10158640
removal     435      62b7590dbf976ef6cf6f6bba9248b778f7c743e171994521327949d3faf27ce5  c94929929900fcc0a91b5c0b9d9e4e6ecaa5b45ed90c92b28f2218059ffbcf25  6ea285217ca69cf465bda4900d43cb153515d5e1122878f85bce5d8a2cc739ef
repair      371      1763da76ea44761c257db9b97faac02c78f32fdf0ee446c517ecb335a4f59a4a  05a2ece7a646499a1b2213fcf23e56a663ab2354e1d49bc00fecc70f02597eb2  3600bdd650768b3e68140ac766c9270e58520836d6de0679cb2a8c5d7d68d40f
7 device    7,527    0704c5912e009dbc0480841a8a0a40493279380e28dd92bbc0bd5e0a780bbf89  a8c6e405302164ab64aa73257273359b5150b81ad21789912e308f2fd698191c  d58f6c2c877927e740f77f1698b00910db6a3ffc28381481996a655186e32f70
8 member    3,394    73770a41077c1a3ee2a47fc7fec4c17dcf8eff5f2569ddaff1310820197e4f7e  b9139d8e9da7137e55b4857b14b4472f29dc9c9fb59020842687facb370e4046  28f548013bfdb4f2fde0136814d04a2e7228e9f4494b94df64082f6ba4f85f3f
9 rotation  371      1f22185cd5b8bb8e1cb87d1f455440370a2ef5f2300ac2d6118831cc61d3ff23  98d24be57af1efa90028ffeb4215ccd4cffb0b4fedd64a484c8cdd742ea5f1b7  1a25d1137efeba24f653caa511d5c168868dffdb3f1c22b7da91744440f02683
```

Every value above, the page and fill pairs, the box (decapsulated with Web Crypto's `raw-seed`
ML-KEM-768, the X25519 secret and the combiner, then resealed to the same `ct`), the box keys,
`fetch`, `k_confirm` and the tags, the clear bytes of every entry, the vouch and the notice rebuilt
from their fields, was also computed with Node.js and matches; both halves of every signature verify
there under its context, and neither under another context or by another key.

**Owed for 15.10, not pinned yet.** The server's side, with the api tests of 37.10 and the v2
write path, from the inputs above:

- **A rewind** (15.10.7): a rotation entry from epoch 1 to 3, refused with `ENTRY_MISMATCH`.
- **The old-head fetch** (15.10.4): the request for the head of epoch 2 with the token of `[0x09;
  32]`, answered with the keyring pair above (`live` 0) and its clear a and `prev`, and with the
  token of `[0x08; 32]`, refused with `KEYRING_HEAD_NOT_FOUND`.
- **Self-heals refused** (15.10.4): one from an epoch whose entry its member signed, one with the
  token of a key whose verifier is not V_h, and one whose head's `live` is lower than the `live` of
  the verified entry of m, each refused.
- **A cannot-open notice** (15.10.4): with the notice above, a rescue box of `[0x09; 32]` to box key
  0 at epoch 2 is accepted although the rotation box above exists, and a notice at epoch 1 is refused
  with `KEY_EPOCH_NOT_CURRENT`.
- **A genesis** (15.10.4): the genesis of "Roster entries" accepted against a server that stores
  those two memberships and roles, and refused with `ENTRY_MISMATCH` when it leaves account e out or
  names it admin.

**Owed for 15.1 to 15.8, not pinned yet.** Made with the v2 code before the freeze of step 1b, from
the inputs above; values come from code, never written here first. Each is owed until its test
pins it. The pair and the pairs refused of 15.1, every AAD of 15.2, the payload shapes of 15.2.1,
the escrow wrap and link of 15.3, the canonical JSON of the notation, the device's side of 15.4, the
extension map of 15.5.2, the version hash of a version with no `sig` pair and `k_pin` of 15.4.1,
`k_manifest` and the manifest of 15.8.2, the identity key of 15.8.1 and 9.2, the roster entries of
15.8.3, the format entries of 15.5.1 and the signature pair of 15.4.1 are pinned above.

- **Revision** (15.4): the server answer for `rev` stored + 2^16 (applied) and stored + 2^16 + 1
  (refused), in the api tests of 37.10; the device's side is pinned above.
- **The manifest** (15.8.2): the server's 400 `INVALID_PAYLOAD` for a manifest whose `root`
  differs from that of its stored entries with the request's applied, and its other checks of a
  write, in the api tests of 37.10 with the v2 write path; the device's side is pinned above.

Beside the vectors, also owed: the property tests, api tests, fuzz target and seeds, restore drill
and ProVerif model that 15.10.10 lists, word for word.

## 17. Source map

| Topic | Files |
| --- | --- |
| Primitives, wraps, box, claim token, fingerprint, KDFs, test vectors | [`packages/ui/src/crypto.rs`](packages/ui/src/crypto.rs) |
| `EncryptedPair`, payload structs, `pad_json`, request and response types | [`packages/shared/src/lib.rs`](packages/shared/src/lib.rs) |
| Decrypting rows into what the screens show | [`packages/ui/src/decrypted.rs`](packages/ui/src/decrypted.rs), [`packages/ui/src/expenses/helpers/project_data.rs`](packages/ui/src/expenses/helpers/project_data.rs) |
| Share links | [`packages/ui/src/common/share_link.rs`](packages/ui/src/common/share_link.rs), [`packages/ui/src/expenses/hooks/use_project_store.rs`](packages/ui/src/expenses/hooks/use_project_store.rs) |
| Membership, key adoption, escrow push | [`packages/ui/src/common/membership.rs`](packages/ui/src/common/membership.rs) |
| Escrow pull | [`packages/ui/src/common/account_sync.rs`](packages/ui/src/common/account_sync.rs) |
| Login, account key, keypair | [`packages/ui/src/auth/credentials.rs`](packages/ui/src/auth/credentials.rs) |
| Master key, password change, compromise rotation, recovery key | [`packages/ui/src/auth/account_key.rs`](packages/ui/src/auth/account_key.rs), [`packages/ui/src/auth/account_rotation.rs`](packages/ui/src/auth/account_rotation.rs), [`packages/ui/src/auth/recovery_key.rs`](packages/ui/src/auth/recovery_key.rs) |
| Hybrid X25519 + ML-KEM-768 box | [`packages/ui/src/hybrid.rs`](packages/ui/src/hybrid.rs) |
| Composite ML-DSA-65 + Ed25519 signatures | [`packages/shared/src/composite_sig.rs`](packages/shared/src/composite_sig.rs) |
| Format v2 sealed pair (15.1, 15.2), escrow wrap and link (15.3), no caller yet | [`packages/ui/src/v2_pair.rs`](packages/ui/src/v2_pair.rs) |
| Format v2 canonical JSON (15, 15.2.1) and extension map (15.5.2), no caller yet | [`packages/ui/src/v2_json.rs`](packages/ui/src/v2_json.rs) |
| Format v2 payload shapes (15.2.1), no caller yet | [`packages/ui/src/v2_shapes.rs`](packages/ui/src/v2_shapes.rs) |
| Format v2 revision pins (15.4) and `k_manifest` (15.8.2), no caller yet | [`packages/ui/src/v2_rev.rs`](packages/ui/src/v2_rev.rs) |
| Format v2 manifest: entries, tree, ways, lists, deltas and pin (15.8.2); version hash of a version with no `sig` pair and `k_pin` (15.4.1), no caller yet | [`packages/ui/src/v2_manifest.rs`](packages/ui/src/v2_manifest.rs) |
| Format v2 identity wrap, device certificate, `pcert`, account keys, friend code and account format entry (15.8.1, 9.2, 15.5.1), no caller yet | [`packages/ui/src/v2_identity.rs`](packages/ui/src/v2_identity.rs) |
| Format v2 roster entries, chain walk, box keys, tags and vouch (15.8.3, 15.5.1, 15.8.4), no caller yet | [`packages/ui/src/v2_roster.rs`](packages/ui/src/v2_roster.rs) |
| Format v2 signature pair: `sig_plain`, M, version hash and the reader's checks (15.4.1), no caller yet | [`packages/ui/src/v2_sig.rs`](packages/ui/src/v2_sig.rs) |
| Project token | [`packages/ui/src/common/project_token.rs`](packages/ui/src/common/project_token.rs) |
| Proof of creator | [`packages/ui/src/common/creator_proof.rs`](packages/ui/src/common/creator_proof.rs) |
| Key rotation, member-key directory, rotation boxes | [`packages/ui/src/rotation.rs`](packages/ui/src/rotation.rs), [`packages/ui/src/rotation_flow.rs`](packages/ui/src/rotation_flow.rs), [`packages/api/src/projects/rotation_controller.rs`](packages/api/src/projects/rotation_controller.rs) |
| Friends, invitations, synced pins | [`packages/ui/src/friends/friends_service.rs`](packages/ui/src/friends/friends_service.rs), [`packages/ui/src/friends/friend_pins.rs`](packages/ui/src/friends/friend_pins.rs) |
| Payment methods | [`packages/ui/src/payment_methods.rs`](packages/ui/src/payment_methods.rs) |
| Recurring rules | [`packages/ui/src/recurring/`](packages/ui/src/recurring) |
| Hostile-input property tests and fuzz targets | [`packages/ui/src/common/hostile.rs`](packages/ui/src/common/hostile.rs), [`packages/ui/src/fuzz.rs`](packages/ui/src/fuzz.rs), [`packages/ui/fuzz`](packages/ui/fuzz) |
| Local store, offline queue | [`packages/ui/src/common/local_storage.rs`](packages/ui/src/common/local_storage.rs), [`packages/ui/src/common/offline_queue.rs`](packages/ui/src/common/offline_queue.rs) |
| API routes | `packages/api/src/**/*_controller.rs` |

## 18. Reporting

Report a flaw in this design or its implementation as described in [SECURITY.md](SECURITY.md).
