# Reviewing Counted's cryptography

We are asking for a review of the client cryptography: the design in [SPEC.md](SPEC.md) and the
code it cites. This is a request for review, not an audit we commissioned; no independent audit
has been done ([SECURITY.md](SECURITY.md) section 6). This page says where your time is best spent
and what we already know.

## Start here

1. [SPEC.md](SPEC.md) sections 1 and 2: what the client claims, the threat model, and which
   statements about the server nobody outside can check.
2. Section 14: the known limitations, grouped by what would close each. You do not need to report
   them again.
3. The section that interests you, and the files its source map row lists (section 17).

## Already answered

Questions reviewers have asked before, and where the SPEC answers them:

- **Can a hostile server and a former member make a device adopt a key they know?** Yes, a
  device that has not switched yet, through the rotation switch rule or a forged directory entry
  (8.5, 8.6, 14.3). It follows from unauthenticated members and closes with signed rotations
  (14.6). An attack that needs less than a former member and a hostile server together is what we
  want to hear about.
- **Why an HKDF combiner rather than X-Wing or HPKE?** Section 8.6, after the box.
- **Why no forward secrecy?** Section 14.1, with what ephemeral recipient keys would and would not
  add while escrow is mandatory.
- **Can a hostile server batch password guesses across accounts?** Yes, by serving one
  `login_salt` to many accounts (section 4, last bullet).
- **What of format v2 already runs?** Section 1, then 15.9.
- **What is planned, and what it closes?** Section 14.6.

Everything runs from one Rust crate, [`packages/ui`](packages/ui), compiled to WebAssembly for
counted.fr and to native code for the Android and iOS apps. What counted.fr serves can be rebuilt
from this repository byte for byte ([README.md](README.md)).

## Where we most want your eyes

1. **The open questions of section 15.8**, on the format v2 draft: a per-project manifest instead of
   per-row revisions, an HKDF-based invitation construction in place of `crypto_box`, key
   commitment, and binding project and account ids (keeping an unproven held key is answered and
   built: it is replaced only when the user confirms, section 6). v2 is not built, so a better
   design costs little, except for what 3.4.x already writes (15.9), which is frozen. The hybrid invitation of 15.8 is now built (section 9.1,
   `seal_auth`/`open_auth` in `packages/ui/src/hybrid.rs`), written from the 3.2.10 floor: the
   rotation box with the sender's static X25519 share in the combiner and a typed plaintext. We
   most want to know whether that sender binding is right (item 6). For a later format: should
   per-sender keys replace the shared project key?
2. **Key adoption and invitations** (sections 6, 9.1, 9.2): when a device replaces a project key,
   and what an active server can still make it adopt.
3. **Key rotation and the hybrid box** (sections 8.5, 8.6): the switch rule built on
   `rotatedFrom` and the `chain_seen` pin, what a former member colluding with the server can
   still make a device adopt, the member-key directory and how each entry is derived from the
   device's own private halves, and the X25519 + ML-KEM-768 combiner.
4. **Escrow, typed wraps and the master key** (section 7): the downgrade window of 7.3, what a fresh
   device accepts, and the epochs and recovery-key derivation of 7.5.
5. **Reliance on "opens under K"** without key commitment (section 5.1): whether a ciphertext can
   open as a `ProjectPayload` under two keys, and whether any check depends on it.
6. **The invitation combiner** (sections 9.1, 15.8): frozen as built on a written argument, not a
   proof. The argument itself is not in this mirror; ask and we send it.
   - Does GHP18 Theorem 1, with Lemma 6 and Example 3, carry over to an authenticated KEM whose
     third secret is the static share `X25519(sk_s, pk_r)`, with `pk_s` in the HKDF info?
   - Does the DH-AKEM proof of ABHKLR20 (gap DH, random oracle) survive the ML-KEM secret prefixed
     to the DH secrets, the ML-KEM digests in the info and an unlabelled HKDF-Extract?
   - The post-quantum case is a random oracle argument over HKDF-SHA256. Does it hold in the QROM?
     Or is there a standard-model argument for `HMAC(0, ss_k || y)` as a PRF keyed by its first 32
     message bytes, the assumption TLS 1.3's X25519MLKEM768 also leans on?
   - The account X25519 key was also the classical `crypto_box` key, whose raw shared value is
     `ss_s`, and draft-irtf-cfrg-hybrid-kems section 5.2 forbids that reuse. No client has opened a
     classical box since 3.3.0. Is the reuse acceptable, and what does it cost the sender
     authentication argument?
7. **Forward key epochs** (section 15.10, a draft): is the self-heal with gap markers and fills
   (15.10.4) sound against a server that withholds, and is convergence provable in ProVerif or
   Tamarin (the proofs owed are listed in 15.10.10)? A key change lost to a server restore (15.10.7):
   decided on 2026-12-09, a roster or key fact is acknowledged only once durable and a rewind seen
   by a device is a server fault handled as a fork, as Certificate Transparency, Keybase and KEYTRANS
   refuse a log that went backwards; the earlier carry entry and n + 4 jump are gone. A second
   failure domain is required before the F2a floor, decided on 2026-12-11 and not built: both WAL
   receivers on Hetzner Volumes, since under `FIRST 1 (wal_a, wal_b)` only `wal_a` acknowledges
   (15.10.7, A2). Are the revocation under a
   recovery-derived signing key (15.8.4), the invite-time vouch and link join tag (15.8.3), and the
   confirmation tag with its fresh-device rule (15.10.4) sound together?
8. **The ML-KEM implementation** (sections 2, 14.5): we use `ml-kem` 0.3.4 and could move to the
   portable backend of `libcrux-ml-kem` 0.0.12. Both gave byte-identical keys, ciphertexts and
   shared secrets on x86_64 and wasm32, the section 16 vectors included (aarch64 not run), so the
   choice is about assurance only, and we would like you to make it.
   - Is libcrux's partial hax/F* verification of its portable path (`ind_cpa`, sampling, the matrix
     and SHA-3 are outside the proofs, and its default API runs the unverified NEON backend on
     phones) worth a second crypto dependency family over a RustCrypto crate that is unaudited and
     unverified but has no advisory, given the X25519 half of the combiner?
   - `hybrid.rs` calls `encapsulate_deterministic` with a 32-byte `m` it draws from the same
     `getrandom` as every other key (FIPS 203 section 6 says the internal functions "should not" be
     exposed). Does that raise anything beyond the shared generator?
   - How should constant time be measured on wasm and aarch64 for whichever crate stays (14.5 says
     it is not measured)?
9. **Everything else in sections 3 to 13**, and any statement in the SPEC that the code does not
   match.

An attack that goes further than section 14 says is in scope, even if the limitation it builds on
is listed.

## Out of scope

- The limitations accepted by design (section 14.1): members are not authenticated, the project id
  is a capability, no forward secrecy, mandatory escrow, unencrypted keys at rest.
- The server, which is closed source. Its behaviour is marked **[Not independently verified]**
  in the SPEC; section 13 lists its cryptography for context.
- Clients older than the current release (section 14.4).
- Denial of service, social engineering, and the publisher's own release pipeline (section 2 says
  what the stores and the reproducible builds do and do not catch).

## What we already check

- Known-answer vectors for every stored format and derivation, pinned by tests (section 16).
- Property tests that feed hostile plaintext to the payload decoders and every page's computations,
  and the same checks under libFuzzer (section 5.5).
- Reproducible builds of the web bundle and the F-Droid APK, and a public monitor comparing what
  counted.fr serves with the signed release ([README.md](README.md)).

## Sending findings

A vulnerability goes through [SECURITY.md](SECURITY.md) section 1, encrypted if you like. Anything
else (answers to section 15.8, a design objection, an inaccuracy in the SPEC) can go to the same
address without the "security" subject. With your permission, we credit reviewers in
SECURITY.md section 6 and say what they reviewed, and we never present a review as an audit.
