import { randomBytes, randomUUID } from 'node:crypto';
import { request, type APIRequestContext, type APIResponse } from '@playwright/test';
import {
  BASE_URL,
  bytes,
  claimToken,
  expect,
  isRefused,
  json,
  pair,
  register,
  sessionCookie,
  test,
  uniqueEmail,
  verificationToken,
  withCookie,
} from '../lib/api';
import { compositeKey, keysStmt } from '../lib/composite-sig';

type Call = { name: string; send: (api: APIRequestContext) => Promise<APIResponse> };

const someId = randomUUID();

/** ML-KEM-768 sizes (FIPS 203), as `shared::KEM_PUBLIC_KEY_LENGTH` and `KEM_CIPHERTEXT_LENGTH`. */
const KEM_PUBLIC_KEY_LENGTH = 1184;
const KEM_CIPHERTEXT_LENGTH = 1088;

/** `shared::account_keys`: the `identity-key` v2 pair's body, 32 + 119 + 16 bytes, and `keys_sig`. */
const IDENTITY_WRAP_BODY_LENGTH = 167;
const KEYS_SIG_LENGTH = 3373;

const base64 = (length: number) => randomBytes(length).toString('base64');
/** `shared::NAME_BOX_LENGTH`. */
const nameBox = () => base64(1544);

function identityKeyWrite(identityPublicKey: Buffer, keysSig: number[]) {
  return {
    identityWrap: {
      ct: `v2:${randomBytes(IDENTITY_WRAP_BODY_LENGTH).toString('base64')}`,
      iv: `v2:${randomBytes(24).toString('base64')}`,
    },
    identityPublicKey: [...identityPublicKey],
    keysSig,
    amkEpoch: 0,
  };
}

const wellFormedKey = compositeKey().publicKey;

/** Every endpoint scoped to the signed-in account, with a body it accepts once signed in. */
const accountScoped: Call[] = [
  { name: 'GET /account/projects', send: (api) => api.get('/api/v1/account/projects') },
  { name: 'POST /account/projects', send: (api) => api.post('/api/v1/account/projects', { data: { projectId: someId, userId: null } }) },
  { name: 'GET /friends', send: (api) => api.get('/api/v1/friends') },
  { name: 'GET /friends/in-project/{id}', send: (api) => api.get(`/api/v1/friends/in-project/${someId}`) },
  { name: 'POST /friends/requests', send: (api) => api.post('/api/v1/friends/requests', { data: { email: uniqueEmail(), label: pair(32) } }) },
  { name: 'POST /friends/requests/{id}/accept', send: (api) => api.post(`/api/v1/friends/requests/${someId}/accept`) },
  { name: 'DELETE /friends/requests/{id}', send: (api) => api.delete(`/api/v1/friends/requests/${someId}`) },
  { name: 'DELETE /friends/{id}', send: (api) => api.delete(`/api/v1/friends/${someId}`) },
  { name: 'PUT /friends/pins', send: (api) => api.put('/api/v1/friends/pins', { data: pair(64) }) },
  { name: 'POST /friends/requests/keys', send: (api) => api.post('/api/v1/friends/requests/keys', { data: { requestIds: [someId] } }) },
  { name: 'PUT /friends/requests/names', send: (api) => api.put('/api/v1/friends/requests/names', { data: [{ requestId: someId, keyId: someId, box: nameBox() }] }) },
  { name: 'POST /friends/requests/stock', send: (api) => api.post('/api/v1/friends/requests/stock', { data: { keypair: base64(32), stock: [], bound: [] } }) },
  { name: 'PUT /friends/names', send: (api) => api.put('/api/v1/friends/names', { data: { nameIv: base64(24), amkEpoch: 0, names: [] } }) },
  { name: 'POST /friends/in-projects', send: (api) => api.post('/api/v1/friends/in-projects', { data: { ids: [someId], tokens: [null] } }) },
  { name: 'PUT /auth/display-name', send: (api) => api.put('/api/v1/auth/display-name', { data: { displayName: pair(64), expectedIv: base64(24), amkEpoch: 0 } }) },
  { name: 'GET /projects/invitations', send: (api) => api.get('/api/v1/projects/invitations') },
  { name: 'DELETE /projects/invitations/{id}', send: (api) => api.delete(`/api/v1/projects/invitations/${someId}`) },
  { name: 'GET /projects/{id}/invitations/sent', send: (api) => api.get(`/api/v1/projects/${someId}/invitations/sent`) },
  { name: 'POST /reminders', send: (api) => api.post('/api/v1/reminders', { data: { projectId: someId, userId: 1, payload: pair(272) } }) },
  { name: 'GET /reminders', send: (api) => api.get('/api/v1/reminders') },
  { name: 'POST /reminders/seen', send: (api) => api.post('/api/v1/reminders/seen', { data: { ids: [someId] } }) },
  { name: 'PUT /auth/preferences', send: (api) => api.put('/api/v1/auth/preferences', { data: pair(64) }) },
  { name: 'PUT /auth/payment-methods', send: (api) => api.put('/api/v1/auth/payment-methods', { data: { ...pair(64), shared: [] } }) },
  { name: 'POST /distinctions/sign', send: (api) => api.post('/api/v1/distinctions/sign', { data: { badge: 1 } }) },
  { name: 'PUT /distinctions', send: (api) => api.put('/api/v1/distinctions', { data: { copies: [] } }) },
  { name: 'PUT /auth/identity-key', send: (api) => api.put('/api/v1/auth/identity-key', { data: identityKeyWrite(wellFormedKey, bytes(KEYS_SIG_LENGTH)) }) },
  { name: 'PUT /auth/keypair', send: (api) => api.put('/api/v1/auth/keypair', { data: { publicKey: bytes(32), privateKey: pair(48) } }) },
];

async function refusedEverywhere(api: APIRequestContext): Promise<void> {
  for (const call of accountScoped) {
    const res = await call.send(api);
    expect.soft(res.status(), `${call.name} without a valid session`).toBe(401);
  }
  const me = await api.get('/api/v1/auth/me');
  expect(await me.json(), 'GET /auth/me without a valid session').toBeNull();
}

test.describe('A - account boundaries', () => {
  test('A1 every account endpoint refuses a request without a session, and serves one with it', async ({ anon, account }) => {
    await refusedEverywhere(anon);

    const garbage = await withCookie(`session_id=${randomUUID()}`);
    await refusedEverywhere(garbage);
    await garbage.dispose();

    const { api } = await account();
    for (const call of accountScoped) {
      const res = await call.send(api);
      expect.soft(res.status(), `${call.name} with a session`).not.toBe(401);
    }
  });

  test('A1 a session ends at logout', async ({ account }) => {
    const { api, cookie } = await account();
    expect((await api.post('/api/v1/auth/logout')).ok()).toBe(true);

    const stale = await withCookie(cookie);
    await refusedEverywhere(stale);
    await stale.dispose();
  });

  test('A1 a name write naming another account than the session is refused as a changed key', async ({ account }) => {
    const a = await account();
    const b = await account();
    const writes = [
      (amkAccount: string) => b.api.put('/api/v1/auth/display-name', { data: { displayName: pair(64), expectedIv: base64(24), amkEpoch: 0, amkAccount } }),
      (amkAccount: string) => b.api.put('/api/v1/friends/names', { data: { nameIv: base64(24), amkEpoch: 0, amkAccount, names: [] } }),
    ];
    for (const write of writes) {
      const named = await write(a.id);
      expect(named.status()).toBe(409);
      expect(await named.text()).toContain('The account key changed on another device');
      expect(await (await write(b.id)).text(), 'its own account goes on to the next check').not.toContain('The account key changed on another device');
    }
  });

  test('A2 a third account can neither withdraw nor accept a friend request between two others', async ({ account }) => {
    const a = await account();
    const b = await account();
    const c = await account();

    await json(await a.api.post('/api/v1/friends/requests', { data: { email: b.email, label: pair(32) } }), 'A asks B');
    const outgoing = async () =>
      (await json<{ outgoing: { id: string }[] }>(await a.api.get('/api/v1/friends'), 'A friends')).outgoing;
    const [requestOfA] = await outgoing();
    expect(requestOfA, 'A sees its request').toBeTruthy();

    expect(isRefused((await c.api.delete(`/api/v1/friends/requests/${requestOfA.id}`)).status())).toBe(true);
    expect(isRefused((await c.api.post(`/api/v1/friends/requests/${requestOfA.id}/accept`)).status())).toBe(true);
    expect((await outgoing()).map((r) => r.id), 'the request survives C').toContain(requestOfA.id);

    const keys = (api: APIRequestContext) => api.post('/api/v1/friends/requests/keys', { data: { requestIds: [requestOfA.id] } });
    expect(await json(await keys(c.api), 'C asks a key for the request of A')).toEqual([]);
    const [issued] = await json<{ requestId: string; keyId: string; x25519: string; kem: string }[]>(await keys(a.api), 'A asks a key');
    expect(issued.requestId).toBe(requestOfA.id);
    expect(Buffer.from(issued.kem, 'base64')).toHaveLength(KEM_PUBLIC_KEY_LENGTH);
    const named = [{ requestId: requestOfA.id, keyId: issued.keyId, box: nameBox() }];
    await json(await c.api.put('/api/v1/friends/requests/names', { data: named }), 'a name from C is dropped');
    await json(await a.api.put('/api/v1/friends/requests/names', { data: named }), 'A sends its name');
    const incomingOfB = await json<{ incoming: { id: string; name?: unknown }[] }>(await b.api.get('/api/v1/friends'), 'B friends');
    expect(incomingOfB.incoming[0].name, 'B left no key, so nothing it can open').toBeUndefined();

    const friendsOfC = await json<{ friends: unknown[] }>(await c.api.get('/api/v1/friends'), 'C friends');
    expect(friendsOfC.friends).toHaveLength(0);
  });

  test('A5 an unverified account gets no session, from login or from a link without the password', async ({ anon }) => {
    const email = uniqueEmail();
    const proof = bytes(32);
    await register(anon, email, proof);

    const login = await anon.post('/api/v1/auth/login', { data: { email, proof } });
    expect(login.status(), 'login before verification').toBe(403);
    expect(sessionCookie(login)).toBeUndefined();

    const token = await verificationToken(anon, email);
    const wrongPassword = await anon.post('/api/v1/auth/verify-email', { data: { token, proof: bytes(32) } });
    expect(wrongPassword.status()).toBe(401);
    expect(sessionCookie(wrongPassword)).toBeUndefined();

    const linkOnly = await anon.post('/api/v1/auth/verify-email', { data: { token } });
    expect(linkOnly.status(), 'the link alone verifies nothing').toBe(400);
    expect(sessionCookie(linkOnly), 'the link alone mints no session').toBeUndefined();

    const verified = await anon.post('/api/v1/auth/verify-email', { data: { token, proof } });
    expect(verified.ok(), 'the link and the password verify').toBe(true);
    expect(sessionCookie(verified)).toBeTruthy();

    const afterwards = await anon.post('/api/v1/auth/login', { data: { email, proof } });
    expect(afterwards.status()).toBe(200);
    expect(sessionCookie(afterwards)).toBeTruthy();
  });

  test('A6 a deleted account cookie opens nothing', async ({ account }) => {
    const { api, cookie, email, proof } = await account();
    expect((await api.post('/api/v1/auth/account/delete', { data: { proof } })).ok()).toBe(true);

    const stale = await withCookie(cookie);
    await refusedEverywhere(stale);
    await stale.dispose();

    const anon = await request.newContext({ baseURL: BASE_URL });
    const login = await anon.post('/api/v1/auth/login', { data: { email, proof } });
    expect(login.status()).toBe(401);
    await anon.dispose();
  });

  test('A7 deleting an account needs the password, and a session alone is refused once the floor is reached', async ({ account }) => {
    const { api, email, proof } = await account();
    const wrong = await api.post('/api/v1/auth/account/delete', { data: { proof: bytes(32) } });
    expect(wrong.status(), 'a wrong proof is refused like a wrong password').toBe(401);
    expect((await api.get('/api/v1/auth/me')).ok(), 'and the account is still there').toBe(true);

    const me = await json<{ keyLifecycle: boolean }>(await api.get('/api/v1/auth/me'), 'me');
    const sessionOnly = await api.delete('/api/v1/auth/account');
    if (me.keyLifecycle) {
      expect(sessionOnly.status(), 'from the floor, the session-only route is refused').toBe(400);
      expect((await api.get('/api/v1/auth/me')).ok()).toBe(true);
      expect((await api.post('/api/v1/auth/account/delete', { data: { proof } })).ok()).toBe(true);
    } else {
      expect(sessionOnly.ok(), 'below the floor, older clients still delete with the session').toBe(true);
    }
    const anon = await request.newContext({ baseURL: BASE_URL });
    expect((await anon.post('/api/v1/auth/login', { data: { email, proof } })).status()).toBe(401);
    await anon.dispose();
  });

  test('A8 an invitation carries exactly one key box, the hybrid one', async ({ account, project }) => {
    const a = await account();
    const b = await account();
    for (const { api } of [a, b]) {
      await json(await api.put('/api/v1/auth/keypair', { data: { publicKey: bytes(32), privateKey: pair(48) } }), 'keypair');
    }
    await json(await b.api.put('/api/v1/auth/kem-key', { data: { publicKey: bytes(KEM_PUBLIC_KEY_LENGTH), privateKey: pair(96) } }), 'KEM key');

    await json(await a.api.post('/api/v1/friends/requests', { data: { email: b.email, label: pair(32) } }), 'A asks B');
    const [incoming] = (await json<{ incoming: { id: string }[] }>(await b.api.get('/api/v1/friends'), 'B friends')).incoming;
    await json(await b.api.post(`/api/v1/friends/requests/${incoming.id}/accept`), 'B accepts');

    const p = await project(a.api);
    await json(
      await a.api.post('/api/v1/account/projects', { ...p.withKey, data: { projectId: p.id, userId: null, claimToken: claimToken(p.key) } }),
      'A holds the project',
    );

    const { hybridInvitations } = await json<{ hybridInvitations: boolean }>(await a.api.get('/api/v1/auth/me'), 'me');
    expect(hybridInvitations, 'served true: a 3.2.10 app picks its box from it').toBe(true);
    const classical = { key: pair(48) };
    const hybrid = { hybrid: { ephemeral: bytes(32), kemCt: bytes(KEM_CIPHERTEXT_LENGTH), nonce: bytes(24), ct: bytes(80) } };
    const invite = (box: object) =>
      a.api.post(`/api/v1/projects/${p.id}/invitations`, { ...p.withKey, data: { toAccountId: b.id, ...box } });
    const pending = async () => (await json<unknown[]>(await b.api.get('/api/v1/projects/invitations'), 'B invitations')).length;

    expect((await invite({ ...classical, ...hybrid })).status(), 'both boxes').toBe(400);
    expect((await invite({})).status(), 'no box').toBe(400);
    expect((await invite(classical)).status(), 'a classical box, whatever the floor').toBe(400);
    const batch = await a.api.post(`/api/v1/projects/${p.id}/invitations/batch`, {
      ...p.withKey,
      data: [{ toAccountId: b.id, ...classical, ...hybrid }],
    });
    expect(await json<string[]>(batch, 'batch with both boxes'), 'the batch refuses it too').toEqual([b.id]);
    expect(await pending(), 'nothing refused reached B').toBe(0);

    expect((await invite(hybrid)).ok(), 'the hybrid box').toBe(true);
    const [received] = await json<{ key?: unknown; hybrid?: unknown }[]>(await b.api.get('/api/v1/projects/invitations'), 'B invitations');
    expect([received.key !== undefined, received.hybrid !== undefined], 'B receives that box alone').toEqual([false, true]);
  });

  test('A9 asking to mail an invitation answers alike whether or not the address has an account', async ({ account, anon }) => {
    const a = await account();
    const b = await account();
    const ask = (email: string) =>
      a.api.post('/api/v1/friends/requests', { data: { email, label: pair(32), sendMail: true, lang: 'en' } });
    const known = await ask(b.email);
    const unknown = await ask(uniqueEmail());
    expect([known.status(), await known.text()]).toEqual([unknown.status(), await unknown.text()]);

    const forged = 'ab'.repeat(64);
    expect((await anon.post(`/api/v1/mail/unsubscribe/${forged}`, { data: 'List-Unsubscribe=One-Click' })).status()).toBe(400);
    expect(isRefused((await anon.post('/api/v1/mail/unsubscribe', { data: { token: forged } })).status())).toBe(true);
  });

  test('A10 the session cookie is HttpOnly, Secure, SameSite=Lax and lasts 45 days', async ({ anon }) => {
    const email = uniqueEmail();
    const proof = bytes(32);
    await register(anon, email, proof);
    const token = await verificationToken(anon, email);
    const verified = await anon.post('/api/v1/auth/verify-email', { data: { token, proof } });
    const login = await anon.post('/api/v1/auth/login', { data: { email, proof } });

    for (const [what, res] of [['verify-email', verified], ['login', login]] as const) {
      expect(res.status(), what).toBe(200);
      const sessions = res
        .headersArray()
        .filter((h) => h.name.toLowerCase() === 'set-cookie' && h.value.startsWith('session_id='));
      expect(sessions, `${what} sets one session cookie`).toHaveLength(1);
      const [, ...attributes] = sessions[0].value.split(';').map((a) => a.trim().toLowerCase());
      expect(attributes, what).toEqual(
        expect.arrayContaining(['httponly', 'secure', 'samesite=lax', 'path=/', `max-age=${45 * 24 * 60 * 60}`]),
      );
      const lifetimeOrSite = attributes.filter((a) => /^(max-age|expires|samesite|domain)=/.test(a));
      expect(lifetimeOrSite, `${what}: no second lifetime, SameSite or Domain`).toHaveLength(2);
    }
  });

  test('A11 the identity key is written once under a keys_sig over the account keys, and friends get it without its wrap', async ({ account, anon }) => {
    const a = await account();
    const b = await account();
    const x25519 = bytes(32);
    const kem = bytes(KEM_PUBLIC_KEY_LENGTH);
    for (const { api } of [a, b]) {
      await json(await api.put('/api/v1/auth/keypair', { data: { publicKey: x25519, privateKey: pair(48) } }), 'keypair');
      await json(await api.put('/api/v1/auth/kem-key', { data: { publicKey: kem, privateKey: pair(96) } }), 'KEM key');
    }

    const key = compositeKey();
    const keysSig = [...key.sign('account-keys', keysStmt(b.id, x25519, kem))];
    const write = identityKeyWrite(key.publicKey, keysSig);
    const put = (api: APIRequestContext, data: object) => api.put('/api/v1/auth/identity-key', { data });

    expect((await put(anon, write)).status(), 'no session').toBe(401);
    const otherKem = [...kem];
    otherKem[0] ^= 1;
    const overOtherKeys = await put(b.api, identityKeyWrite(key.publicKey, [...key.sign('account-keys', keysStmt(b.id, x25519, otherKem))]));
    expect([overOtherKeys.status(), await overOtherKeys.text()], 'a keys_sig over keys the account does not hold').toEqual([400, expect.stringContaining('SIGNATURE_INVALID')]);
    const ofAnother = await put(a.api, write);
    expect([ofAnother.status(), await ofAnother.text()], 'B’s keys_sig on A’s account, holding the same keys').toEqual([400, expect.stringContaining('SIGNATURE_INVALID')]);

    expect((await put(b.api, write)).ok(), 'the first write').toBe(true);
    const other = compositeKey();
    for (const [what, again] of [
      ['another key', identityKeyWrite(other.publicKey, [...other.sign('account-keys', keysStmt(b.id, x25519, kem))])],
      ['the same key', write],
    ] as const) {
      const res = await put(b.api, again);
      expect([res.status(), await res.text()], what).toEqual([409, expect.stringContaining('IDENTITY_KEY_STORED')]);
    }
    const me = await json<{ identityKey?: { identityPublicKey: number[]; keysSig: number[] } }>(await b.api.get('/api/v1/auth/me'), 'me');
    expect([me.identityKey?.identityPublicKey, me.identityKey?.keysSig], 'the first stays').toEqual([[...key.publicKey], keysSig]);

    await json(await a.api.post('/api/v1/friends/requests', { data: { email: b.email, label: pair(32) } }), 'A asks B');
    const [incoming] = (await json<{ incoming: { id: string }[] }>(await b.api.get('/api/v1/friends'), 'B friends')).incoming;
    await json(await b.api.post(`/api/v1/friends/requests/${incoming.id}/accept`), 'B accepts');
    const friendOf = async (api: APIRequestContext) =>
      (await json<{ friends: Record<string, unknown>[] }>(await api.get('/api/v1/friends'), 'friends')).friends[0];
    const bForA = await friendOf(a.api);
    expect(Object.keys(bForA).sort(), 'no wrap').toEqual(['accountId', 'email', 'id', 'identityPublicKey', 'kemPublicKey', 'keysSig', 'label', 'owesName', 'publicKey']);
    expect([bForA.identityPublicKey, bForA.keysSig]).toEqual([[...key.publicKey], keysSig]);
    expect(Object.keys(await friendOf(b.api)).sort(), 'a friend with no identity key, as before').toEqual(['accountId', 'email', 'id', 'kemPublicKey', 'owesName', 'publicKey']);
  });
});
