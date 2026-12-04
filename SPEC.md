# Counted - cryptographic specification

This document describes how the Counted client encrypts, distributes and stores data, what the
server can and cannot learn, and what is planned next. It is written for cryptographers and
security researchers who want to review the design against the code in this repository.

## 1. Scope, status and evidence

It covers the client: the web app (Rust compiled to WebAssembly, served at counted.fr) and the
Android and iOS apps (the same Rust crate in a WebView). Both run the same code from
[`packages/ui`](packages/ui) and [`packages/shared`](packages/shared).

- **Format v1** (sections 3 to 13) is what runs in production.
- **Format v2** (section 15) is a draft. Nothing in it is built.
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
  go through `reqwest` on `rustls`, which takes the process-wide provider when one is installed,
  and the app installs aws-lc's before building its client (`install_tls_provider` in
  [`packages/mobile/src/main.rs`](packages/mobile/src/main.rs)), which offers `X25519MLKEM768`
  first. Mobile installs older than 3.2.8 use reqwest's fallback, ring, which offers no ML-KEM group, so
  they negotiate X25519 alone.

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
- **The AEADs are not key-committing.** Several checks treat "the project row opens under K" (AEAD
  check passed and the plaintext parsed as `ProjectPayload`, `decrypt_project` in
  [`decrypted.rs`](packages/ui/src/decrypted.rs)) as evidence that K is the project's key: key
  adoption (section 6), the escrow pull (7.2), the invitation check (9.1), and the missing-key
  screen. The rotation switch (8.5) relies on it too, with a weaker parse: any JSON whose
  `rotatedFrom` names the held key. Ciphertexts that pass Poly1305 under two chosen keys are known to be easy to build (Len,
  Grubbs and Ristenpart, "Partitioning Oracle Attacks", USENIX Security 2021). Whether one can also
  parse as a `ProjectPayload` under both keys has not been analysed. In practice the active server
  does not need one: it can serve a row encrypted under its own key and offer that key (section
  9.1). Partitioning oracles against the password key give the server nothing
  beyond the offline search it already has (section 4).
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
[`shared/src/lib.rs`](packages/shared/src/lib.rs).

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
  (`master_key`). It pins the highest epoch it has opened for the account and refuses a lower one.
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
  a fresh master key, with a fresh X25519 key and ML-KEM-768 key, and, if a recovery key is set, a
  new one that replaces it 72 hours later. Friends see this account's code change (9.2), and
  pending invitations are dropped **[Not independently verified]**. Whoever had the password keeps
  the project keys they opened; only each project's key rotation (8.5) cuts them off from later
  rows.
- **Recovery key.** With the account id (its 16 bytes) as salt, so that one search does not cover
  every account:

  ```
  rk_key            = HKDF-SHA256(salt = account_id, ikm = recovery_key, info = "counted-recovery-v1")       // 32 bytes
  auth              = HKDF-SHA256(salt = account_id, ikm = recovery_key, info = "counted-recovery-auth-v1")  // 32 bytes
  recovery_wrap     = the amk-recovery wrap of 7.1, under rk_key
  recovery_verifier = SHA-256(auth)                                                                          // stored by the server
  ```

  Setting a key needs the password's proof (at epoch 0 the account first moves to a fresh master
  key, as above); replacing one takes effect 72 hours later, and the current key's `auth` cancels
  the replacement. Recovering takes the emailed link and `auth`; the server then serves the wrap,
  and the client sets a new password over the same master key **[Not independently verified]**.
  The wrap carries no epoch, so a wrap kept from an earlier generation still opens.
- **Reset without the recovery key** gives the account new keys, 72 hours after the request.
  What it supersedes is kept 30 days and served only after the old password's proof **[Not
  independently verified]**. The new keys open none of the old escrow rows: a project comes back
  from a device that still holds its key, or from a share link.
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
independently verified]**.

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
   commit fail. The app asks whoever is refused to try again in a moment.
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
row kept from an epoch the device has moved past does not roll it back. The candidates are the account's own escrow row for the project (typed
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
people compare them out of band (`key_fingerprint`):

```
code = base32(SHA-256(public_key)[0..10])     // 80 bits, RFC 4648 alphabet A-Z 2-7, most significant bit first,
                                              // 16 characters in four groups of four
```

Faking a code means finding an X25519 key whose code matches a given one: a preimage search on an
80-bit truncation of SHA-256, about 2^80 work against one target, about 2^80 / N against any one
of N targets. A code over both keys was rejected, because the server picks both substitutes,
which turns forging into a birthday search at half the bits.

Each device pins a friend's key the first time the friends list serves one
(`LocalStorageState.friend_keys`, `pin_keys` in
[`friends_service.rs`](packages/ui/src/friends/friends_service.rs)), and the friend's ML-KEM key
the same way (`friend_kem_keys`); a change of either takes that key off and flags the friend. A keypair changes only through
a compromise rotation (7.5), and only a verified account can log in to become a friend **[Not
independently verified]**, so a changed key is either that or a substitution. A key that differs
from the pin is taken off that friend on this device: nothing is boxed to it, no box opens with it,
and the row says the code changed and shows the new one. Once the two people have compared it out
of band, "The code matches" pins the new key (`trust_key`); removing the friend and adding them
again does the same. Limits: the pin is per device and is lost when the device is erased; a key
substituted before a device first sees the friend is pinned as is, which only a code comparison
catches; and there is no "verified" state. Codes cover the X25519 keys in the friends list: the
only keys a received box opens with (9.1), and one of the two a hybrid box is sealed to. They do
not cover the ML-KEM key. One substituted before first sight, or pinned through "The code matches"
after a change, leaves that friend's invitations at X25519 strength, never below the classical box.
A code over both keys stays rejected: beyond the birthday argument above, every friend's code would
change when their ML-KEM key first appears, invalidating every comparison already made.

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
  (5.3): preferences (which grow with the groups counted in personal tracking), payment methods and
  typed friend labels. Written by clients up to mobile 3.2.7 and web v1.24.3, and not saved since,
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
administer each project, when each account joined it, and each promotion and succession; for each
rotation, which account rotated, which memberships it removed and which accounts got a box, so who
stays and who was removed; which members wrote a directory entry, and so roughly which client they
run; co-members' account ids and public keys, served to admins; the ids of rows set aside at a
rotation, for 30 days; which projects were created without an account by a key-lifecycle client
(their creator verifier), and which account claims the role with it; and, through Apple's push
service, that one of an account's projects changed its key.

A Tricount import is fetched by the server on the client's behalf and passes through it **in
clear**, before the client encrypts it.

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
- Tricount import: an RSA key pair that the Tricount API requires to register a client (`rsa`).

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
  rotation boxes use an ephemeral sender share but the recipient's static keys.
- **Roles are in clear and enforced by the server only** (8.4).
- **A rotation does not take back what a former member read or saved** (8.5).
- **Escrow is mandatory** for account holders (7.4): the database and a guessed password reveal
  every project key the account holds.
- **Keys at rest are not encrypted on the web** (section 11), and the account key stays on the
  device for the session. On mobile they are sealed from 3.3.1 against a copy of the files only.

### 14.2 Fixed by format v2 (section 15)

- **No associated data** (5.1): rows within a project can be duplicated, swapped or replayed. v2
  binds each ciphertext to its slot, and the mutable ones to a revision (15.4). A device that has
  never seen the newer revision, and a row left out, stay undetected (15.7).
- **Account-key blobs are interchangeable** (7.3): untyped wraps, display name, preferences, payment
  methods and friend labels can be served in another's slot. v2 leaves the same first-sight gap as
  typed wraps: a device that has never opened the account flag accepts v1 (15.5, 15.7).
- **The AEADs are not key-committing** (5.1), while key adoption, escrow and invitations treat "opens
  under K" as proof of K. Fixed by the key commitment of 15.8, adopted for v2 and not built.

### 14.3 Open

- **Projects without an admin cannot change their key** (8.4): one created without an account
  before the key lifecycle, or left with no key-holding account member, stays exposed to a leaked
  key or a former member for as long as it exists.
- **A former member colluding with the server** can get a key of their own adopted by a device that
  has not switched yet, or boxed to through a forged directory entry (8.5, 8.6). Key commitment
  (15.8) would not change this: the forged row really opens under the forged key.
- **Anonymous members have no recovery**: a lost device leaves only the share link, and after a
  rotation only the new link reaches them.
- **A friend key substituted before a device first sees that friend** is pinned as is (9.2); only a
  code comparison catches it, and through it a forged invitation can make the device adopt a key the
  server chose for a project it holds no key for, or, if its user confirms the switch, one it holds
  an unproven key for (9.1).
- **Classical invitation boxes fall to a quantum adversary** (3.1), and with them every project key
  sent in one, until that project rotates; they were written until the 3.2.10 floor. Hybrid
  invitation boxes and rotation boxes do not (9.1, 8.6). An accepted invitation leaves no row, so
  no one can tell which projects got one, and such a project stays exposed until an admin changes
  its key.
- **The hybrid floor is the server's word for 3.2.10 installs** (9.1): a server can withhold
  `Account.hybrid_invitations` from a fresh or erased 3.2.10 install, which then writes classical
  boxes the server stores, and other 3.2.10 installs open them. 3.3.0 and the web build that ships
  with it write and open only the hybrid box; the gap closes when `MIN_APP_VERSION` reaches 3.3.0.
  A classical invitation still pending when a recipient updates to 3.3.0 can only be declined.
- **Invitations carry no key epoch** (9.1): a server can serve an old invitation again after the
  project rotated, and a device holding no key for that project adopts the old key, as with a
  classical invitation or an old share link.
- **The gain rule is not yet the same on every device** (15.9.6): until `MIN_APP_VERSION` reaches the
  build that writes `gainsDebitReceiver`, an older build a server admits, a 3.4.1 device that has
  never seen the key, or a member who writes it early can leave two members' devices counting a gain
  with opposite signs, so that one settles the wrong way.
- **A friend's ML-KEM key is not covered by codes** (9.2): one substituted before first sight
  leaves that friend's hybrid invitations at X25519 strength.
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
  The version floor (3.2.10) refuses them, but the attacker here is the server, which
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

## 15. Format v2 (draft, not built)

v2 binds every ciphertext to the slot it belongs to among the blobs under the same key, so that a
moved or swapped blob fails the AEAD check. It makes rows refer to each other by ids the
ciphertext binds, and adds a revision counter the server enforces. The symmetric cipher does not
change.

### 15.1 Marker

`ct` and `iv` both begin with `v2:`. `:` is outside the standard base64 alphabet, so a v2 pair can
never be read as v1: a v1 client fails to base64-decode it (`ct` first) rather than misreading it.

### 15.2 Associated data

```
AAD      = field(label) || field(id_1) || ... || field(id_n) || field(rev)
field(x) = u32_be(len(x)) || x
label    = ASCII "counted/v2/" || slot
rev      = u64_be                                  // only in the slots listed in 15.4
```

UUIDs are their 16 bytes in RFC 9562 order. Every field is length-prefixed and the label comes
first, so the encoding is injective across all slots: the label fixes the number and types of the
fields that follow.

**Which ids.** The key already scopes a blob to its project or account: a blob moved to another
project or account fails anyway (section 5.1). The AAD therefore binds only what tells apart the
blobs under one key, and only ids the client knows **before** it encrypts. Project and account ids
are assigned by the server after the first encryption (the project row, the display name and the
private-key wrap are encrypted before they exist), so they are not bound where the key already
scopes them.

| Slot | Key | Ids after the label |
| --- | --- | --- |
| `project` | project | none (one project row per key) |
| `participant`, `expense`, `rule`, `history` | project | the row's entity id |
| `claim-label`, `payment-copy` | project | the claimed participant's entity id, the claimant's account id (known at claim time; the project key does not scope accounts, and without it a server could serve a former claimant's label or IBAN as the current one's) |
| `escrow` | account | project id (the project exists when its key is escrowed) |
| `account-sk`, `display-name`, `preferences`, `payment-methods` | account | none (one blob of each per account) |
| `friend-label` | account | a request id the client draws |

The entity id is 16 bytes the client draws before its first encryption of the row, or derives (15.9.1). Expenses have
an optional `client_op_id`, set on every add that goes through the client's write queue (all of them since the native-feel build, older builds only offline) and on recurring occurrences; v2
makes it mandatory. The other tables need a new column. The offline queue (local only) and
`PaymentPayload` (no longer written) get no slot.

**References between rows.** Today an expense names its payers, debtors and author, and a history
entry its actor and entity, by server row id. In v2 every such reference is the referenced row's
entity id, and server ids become transport only. Without this, swapping two participant rows
together with their entity ids would still reassign every share.

**Invitation boxes cannot take AAD** (section 9.1). In v2:

- The invitation names its sender account, and the recipient opens the box only with the public key
  of that account from its own friends list. Current clients already refuse any key that is not a
  friend's (9.1), but accept any friend's.
- The plaintext is a typed object,
  `{"use":"invite","project":"<uuid>","from":"<account uuid>","to":"<account uuid>","key":"<base64url>"}`.
  It opens only if `to` is the recipient's own account, `project` the invitation's project and
  `from` the friend whose key opened it. This defeats reflection (9.1). Built ahead of v2 for the
  hybrid box, from floor 3.2.10.
- An invitation for a project the device already holds is shown as "already a member" and never
  adopted.

### 15.3 Key adoption

Built ahead of v2, as it does not depend on the format: a held key that has opened the project on
the device is never replaced (section 6), except under the rotation rule (8.5). A held key that
never has is replaced by a candidate that opens the cached row, or the served row when nothing is
cached, only once the user confirms the switch (2026-11-06), which keeps a wrong link correctable
without letting a served row decide; this answers the question formerly in 15.8. The server
learns nothing new from it: the question is local, and the candidate's claim token it sees on the
check is the one it already saw when a held key refused a new link.

### 15.4 Revision

`rev` is present in the `project`, `participant`, `expense`, `rule`, `claim-label`,
`payment-copy`, `preferences` and `payment-methods` slots, and absent from `history`, `escrow`,
`account-sk`, `display-name` and `friend-label`, whose content never changes once written. It is an unsigned 64-bit
integer, **in clear** on the row and bound in the AAD, and a row is created with `rev` = 1. The
server accepts a write only if its `rev` is the stored one plus one, the same compare-and-swap that
`expected_version` and `expected_iv` already provide; a concurrent writer gets a conflict and retries
from the newer row. A device keeps the highest `rev` it has opened per (slot, ids) and treats a
lower one as unreadable.

Without the server's check, a stale writer would produce a lower `rev` and other devices would drop
its genuine edit, and two writers at the same `rev` would fork. With it, an honest server prevents
forks. A hostile server can still serve a lower `rev` (refused by a device that has seen the higher
one), or accept two writes at the same `rev` and serve each to different devices; a device accepts an
equal `rev`.

What a v1 write does with `rev` from 3.4.1, and the refusal a stale write gets, are frozen in
15.9.3. Rules start at 0 there, and a key change moves the `rev` of the rows it rewrites.

### 15.5 Rollout

1. Clients that read v1 and v2 and write v1 ship, and the minimum client version the server
   accepts is raised to them.
2. Clients from a later version write v2 unconditionally: no server switch, which would reopen the
   downgrade of section 7.3. Step 2 starts only once the minimum version is a step-1 build.
3. Once the minimum version is a v2 writer, projects are converted in batches (conversion is capped
   per request today), each a compare-and-swap on `data_version`, with the project row written last
   and carrying a `converted` flag. Account blobs are re-encrypted at login, `preferences` last,
   carrying the account flag in its `extra` map (the display name is a bare JSON string and cannot
   carry one). From the first conversion, the server refuses v1 writes to a converted project (it
   sees the marker).
4. A device that has opened a project's flag, or the account flag, records it locally and refuses v1
   for it from then on.

### 15.6 What the server newly learns

- The entity ids: random, one per row, linking nothing the row id does not.
- `rev`, per row: how many times the row was written, which the server already observes as write
  requests.
- The marker: which rows are converted.

Each new plaintext column gets its row in the list of what the server sees before it ships.

### 15.7 What v2 does not fix

- **Deletion and withholding.** Leaving a row out stays undetectable without a per-project manifest
  authenticated under the project key.
- **Rollback on first sight.** The `rev` rule protects only a device that has already seen the newer
  revision. A fresh device, or one whose store was cleared, accepts any revision.
- **The conversion flag is itself a payload.** A server that keeps serving a project's last v1 rows
  to a device that has never seen the converted project row leaves that device reading v1.
- **Members.** A key holder can still write any slot.

### 15.8 Questions answered

Answered from the decisions of 2026-11-04 and the review that followed (the roadmap's wave 2),
except the invitation binding, still open. None of it is built.

- **Manifest: adopted, then superseded.** Each project gets a manifest listing every live entity id
  with its `rev`, MACed under a key derived from K by HKDF with its own label, so the key that
  seals rows never MACs. It carries a monotonic epoch that each device pins per project. It covers
  deletion and withholding (15.7) for a device that has seen a later manifest; a fresh device
  accepts the first one it is served. Every key holder can compute the MAC, so it stops the
  server, not a member. Signed roster heads replace it once rows are signed.
- **Key commitment: adopted.** `commit = SHA-256("counted/v2/commit" || K || nonce)` is stored in
  each v2 pair and checked before decrypting, so "opens under K" means "was written under K"
  (14.2). It commits to the key only (CMT-1), not to the context: the slot and ids are bound by the
  AAD (15.2). It is left out of the signed message, so a rotation's byte-for-byte reseal keeps
  every signature.
- **Client-drawn project ids: required.** A signature must bind its project, or a member of two
  projects could reseal a signed row from one into the other; the AAD binds the project id too.
  Account ids stay drawn by the server, which enforces their uniqueness at registration: authorship
  is proven by the device key the account identity key certifies, not by the id, so a client-drawn
  account id would bind nothing more (proposed, for reviewers).
- **Invitation construction: open.** The hybrid box of 9.1 is built: the box of 8.6 with the
  sender's static X25519 share as a third combiner input and `pk_s` in the info, the typed
  plaintext of 15.2, opened only with a friend's pinned key. Whether `pk_s` belongs in the info
  rather than the ikm, and the order `ss_k || ss_e || ss_s`, is a computational question: the
  symbolic model of the box (ProVerif, which treats the KDF as a hash) cannot settle it, so it is
  argued from the KEM-combiner literature before the audit. Sender authentication stays classical
  until invitations are signed, and a compromised recipient X25519 key can forge a
  box from any sender (key-compromise impersonation). It does nothing for the classical boxes
  already stored (3.1): only a rotation of those projects closes that.
- **An unproven held key: answered (2026-11-06).** A held key the device has never seen open the
  project is kept, cached row or not, and replaced only when the user confirms the new key
  (15.3, section 6). That closes the silent case of 9.1, and a wrong link stays correctable at the
  cost of one question.

### 15.9 What 3.4.x already writes (frozen ahead of the rest of this section)

v2 has to agree with three things clients write before it exists: two fields sealed inside v1 rows,
the meaning of the revision a write names, and the shapes of the write queue, which two builds can
hold on one device. They are fixed here, ahead of the rewrite of 15.1 to 15.8. Where those disagree
with this subsection, this subsection holds until they are rewritten. A later version may add to
what is frozen here and may not change it; the parts marked provisional are the exception. None of
it is built. 15.9.1 and 15.9.2 are written from 3.4.0, 15.9.3 and 15.9.4 from 3.4.1; 3.4.0 follows
the rules of 15.9.5 and 3.4.1 writes its new types. 15.9.6 is read from 3.4.1 and written from the
build after it.

#### 15.9.1 Entity ids

An entity id is 16 bytes. The client draws it at random before the row's first encryption, in the
UUID v4 layout, or derives it: an occurrence of a recurring rule takes the id of section 10, a
version 8 value, so that two devices materialising one occurrence write one id. From 3.4.1 the
history entry of an edit or a remove replayed from the write queue (15.9.5) takes 16 bytes of
HKDF-SHA256 with the 16 bytes of the queue entry's id as input keying material, no salt, and as
info `counted.write_fresh.history.v2` then its generation as 8 bytes big-endian, in the version 4
layout: every attempt of one replay names one entry, before and after a switch of project key, the
server leaves the repeats out, and the queue entry's id is never sent. The history entry of a
creation replayed from the queue takes an id drawn at random at each send, since a creation's id is
sent as its row's. A reader treats the
16 bytes as opaque and never tests the version or variant bits. The all-zero value is not an entity
id, and the server refuses a creation that names it.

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

The server never changes a stored id on its own; only a client's write names one. A creation that
names a taken id is never stored twice. A history entry that names a taken id is left out, and the
write it came with is applied without it: a replayed write carries its entry again. An expense add
is answered with the row stored under that id in the same project, which is how a replayed add finds
its first attempt, and the client takes the returned row, not its own copy, as what landed. A
materialisation leaves out an occurrence whose id is taken, with its history entry, and an expense
batch each expense whose id is taken; both apply the rest. One id twice in one request is refused
with 400 `DUPLICATE_BATCH_ITEM`. A participant, rule or project creation that names a taken id is
refused with 409 `ID_TAKEN` ("This id is already in use"). A client older than 3.4.0 sends no id
where it sent none before: its participant, history entry or expense then has none, and its rule has
the id the server drew, which is that rule's entity id.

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
is still stored, by 403 `PROJECT_KEY_ROTATED` against 404. This is a limit of 3.4.x, taken up with
the rewrite of 15.1 to 15.8.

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

**Readers that read v2: provisional, settled with the rewrite of 15.1 to 15.8.** Given here so that
what 3.4.x writes can be judged against it. A row is *bound* to its `eid` when both keys are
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
to 3.4.0 that is the stored request itself. The queue is specified because two builds can hold one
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
the write on (15.9.3), so the server does not refuse that type with `REV_REQUIRED`.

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
  is there or not, writes `true` into every project payload it opens that lacks it, the personal
  project included, and creates every project with it. It ships, its web build included, only once
  `MIN_APP_VERSION` is 3.4.1, so no build that ignores the key is still admitted when the first one
  is written (15.5 step 2: no server switch).
- **What the server learns**: one project payload write per project around the release of that
  build, and possibly a padding bucket up (section 12). Writing it on every project, not only on
  those holding a gain, keeps the write from telling which do.
- **Residuals**, until `MIN_APP_VERSION` reaches the build that writes the key: a server that admits
  builds below 3.4.1 leaves them on the old rule; a 3.4.1 device that has never seen the key, fresh
  or with its store cleared, keeps the old rule when it is served the project row from before the key
  or a member removes it, as with the conversion flag (15.7); a member who writes the key before that
  build ships turns 3.4.1 devices to the new rule while older builds are still admitted. All three
  end when the floor reaches the build that writes the key.

## 16. Test vectors

All values below are pinned by known-answer tests in [`crypto.rs`](packages/ui/src/crypto.rs),
unless another file is named. The keys are test keys; the bytes are in the format production data
is stored in, so a change that breaks a vector breaks stored data. Byte arrays are written `[b; n]`
for n copies of byte b. Stored blobs are given as the pair that opens, since every nonce is
random; a derivation or a plaintext format is given as its exact output. There are no vectors for
v2, which is not built.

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

**Padding** (`pad_json_doubles_from_256` in [`shared/src/lib.rs`](packages/shared/src/lib.rs)):
`pad_json("{}")` is `{}` followed by 254 spaces; 256 bytes stay 256, 257 become 512, 3000 become
4096.

**Occurrence id** (`the_occurrence_id_matches_its_known_answer` in
[`recurring/schedule.rs`](packages/ui/src/recurring/schedule.rs)). Seed `[0x07; 16]` as a UUID,
date 2026-01-31: `66a6c464-8843-8e0e-8282-42618503332b`.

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
| Project token | [`packages/ui/src/common/project_token.rs`](packages/ui/src/common/project_token.rs) |
| Proof of creator | [`packages/ui/src/common/creator_proof.rs`](packages/ui/src/common/creator_proof.rs) |
| Key rotation, member-key directory, rotation boxes | [`packages/ui/src/rotation.rs`](packages/ui/src/rotation.rs), [`packages/ui/src/rotation_flow.rs`](packages/ui/src/rotation_flow.rs), [`packages/api/src/projects/rotation_controller.rs`](packages/api/src/projects/rotation_controller.rs) |
| Friends, invitations | [`packages/ui/src/friends/friends_service.rs`](packages/ui/src/friends/friends_service.rs) |
| Payment methods | [`packages/ui/src/payment_methods.rs`](packages/ui/src/payment_methods.rs) |
| Recurring rules | [`packages/ui/src/recurring/`](packages/ui/src/recurring) |
| Hostile-input property tests and fuzz targets | [`packages/ui/src/common/hostile.rs`](packages/ui/src/common/hostile.rs), [`packages/ui/src/fuzz.rs`](packages/ui/src/fuzz.rs), [`packages/ui/fuzz`](packages/ui/fuzz) |
| Local store, offline queue | [`packages/ui/src/common/local_storage.rs`](packages/ui/src/common/local_storage.rs), [`packages/ui/src/common/offline_queue.rs`](packages/ui/src/common/offline_queue.rs) |
| API routes | `packages/api/src/**/*_controller.rs` |

## 18. Reporting

Report a flaw in this design or its implementation as described in [SECURITY.md](SECURITY.md).
