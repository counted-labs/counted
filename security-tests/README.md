# Security tests

Black-box tests of the boundaries the Counted server must enforce. They talk to the API over HTTP
only, with synthetic accounts and random ciphertext. The server never decrypts anything, so it
cannot tell that ciphertext from a real client's. There is no test-only code path in the server:
accounts are verified through the mail the server sends, read from a local Mailpit.

The server code is not public. These tests are how you can see what it is held to.

## What a green run proves

That the invariants below held, on the release they ran against, for the requests the tests make.
It does not prove that nothing else is broken.

| # | Invariant |
| --- | --- |
| A1 | Every account endpoint refuses a request with no session, a made-up session or one ended by logout, and serves the same request with a session |
| A2 | A third account can neither withdraw nor accept a friend request between two others |
| A5 | An unverified account gets no session: not from login, not with a wrong password, and the verification link alone is refused (400); the link with the password verifies and signs in |
| A6 | A deleted account's session opens nothing, and its credentials no longer sign in |
| A7 | Deleting an account needs the password's proof: a wrong proof is refused and the account stays; once the server's floor is `KEY_LIFECYCLE_FROM`, the session-only route is refused too |
| A8 | A project invitation carries exactly one key box, the hybrid one, whatever the floor (the server refuses to start below `HYBRID_INVITATIONS_FROM`), and `hybridInvitations` is served true. The classical box, both boxes, or none are refused, by the single and the batch route |
| A9 | Asking for an invitation mail (`sendMail`) gets the same status and body for an address with an account and one without; a forged unsubscribe token is refused by the one-click route and by the page's endpoint |
| A10 | The session cookie set by verification and by login is `HttpOnly`, `Secure`, `SameSite=Lax`, `Path=/`, with a `Max-Age` of 45 days and no other lifetime or `Domain` |
| A11 | The account identity key's first write is refused without a session, and with a `keys_sig` that does not verify over the account's own id and two encryption keys (400 `SIGNATURE_INVALID`); once written, any other write is refused (409 `IDENTITY_KEY_STORED`) and the first stays. A friend is served the identity public key and `keys_sig`, never the wrap, and a friend with no identity key none of these fields |
| B1 | No endpoint lists projects |
| B2 | Holding project A's key gives nothing in project B: B's expenses, participants, payment rows, recurring rules and history cannot be read, edited, deleted or materialized through A, and a rule or history entry in A cannot name B's participants |
| B3 | Claiming a participant, or converting a project, needs proof of the project key |
| B5 | What a project serves is ciphertext plus the fields documented in SECURITY.md |
| B6 | Below the `KEY_LIFECYCLE_FROM` floor, by design, an id holder without the key can write rows (SECURITY.md 5.6); from it, the id alone, or a made-up token, reads and writes nothing |
| B7 | A creation under the id of a stored project is refused with 409 and the bare message `This id is already in use`, the same for any taken id, and the project is unchanged; the all-zero id and an id in another form than the canonical one are refused; a fresh id is stored as sent |
| B8 | Only an admin of the project changes its key: a member who joined with the key, or a key holder without an account, can neither start a rotation nor read, stage, list, commit or abort the admin's |
| C2 | Failed passwords count, but do not lock the owner out |
| C3 | Payloads over 64 KiB, nonces that are not 24 bytes, and batches over 500 are refused, and nothing of a refused batch is written |
| D1 | Malformed bodies are refused with a 4xx and no internal detail; unknown fields have no effect |
| E1 | Every route in `packages/api/src/**/*_controller.rs` is tested, public by design, or listed as still owed |

Below the `KEY_LIFECYCLE_FROM` floor the project id is an access token, so "account A reads B's
project" is allowed by design: whoever holds a share link can read that project's ciphertext. See
SECURITY.md 5.6. From the floor, every project route also needs the token derived from the project
key (`X-Project-Token`), which the tests send as a key holder would. A test that depends on the
floor reads it from the server, so the suite runs at any `MIN_APP_VERSION`.

Still owed, listed route by route in `tests/routes.spec.ts`: rate limits (they live in nginx, which
the test stack does not run), push tokens, invitations to someone who is not a friend, read-only
and demo projects, and the Tricount proxy. A creation under a deleted project's id is not tested
here: no route deletes a project (the daily sweep does, in the database), so the suite cannot
make one over HTTP.

## Running

Against a local stack with Mailpit, never against production:

```sh
npm ci
eval "$(make -s -C .. e2e-env)"   # BASE_URL and MAILPIT_URL of this worktree's stack
npx playwright test
```

`results/security-tests.json` holds the outcome of each test.
