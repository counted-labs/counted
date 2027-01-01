import { createHash, generateKeyPairSync, randomBytes, sign as edSign } from 'node:crypto';

/**
 * The composite ML-DSA-65 + Ed25519 signature of `shared::composite_sig` (RFC 10073,
 * `id-MLDSA65-Ed25519-SHA512`, SPEC 15.11), signing only, ported from scripts/v2-vectors.mjs:
 * Node 22, which CI runs, has no ML-DSA in WebCrypto.
 */

type Poly = number[];

const Q = 8380417, N = 256, K = 6, L = 5, TAU = 49, BETA = 196, G1 = 1 << 19, G2 = (Q - 1) / 32, OMEGA = 55;

const cat = (...xs: Uint8Array[]): Buffer => Buffer.concat(xs);
const u8 = (n: number): Buffer => Buffer.from([n]);
const shake = (alg: 'shake128' | 'shake256', x: Uint8Array, outputLength: number): Buffer =>
  createHash(alg, { outputLength }).update(x).digest();
const mod = (a: number): number => ((a % Q) + Q) % Q;
const mulq = (a: number, b: number): number => Number((BigInt(a) * BigInt(b)) % BigInt(Q));

const ZETAS = (() => {
  const brv = (k: number) => parseInt(k.toString(2).padStart(8, '0').split('').reverse().join(''), 2);
  const pow = (b: number, e: number) => {
    let r = 1n, x = BigInt(b), k = BigInt(e);
    while (k) { if (k & 1n) r = (r * x) % BigInt(Q); x = (x * x) % BigInt(Q); k >>= 1n; }
    return Number(r);
  };
  return Array.from({ length: 256 }, (_, k) => pow(1753, brv(k)));
})();

const ntt = (a: Poly): Poly => {
  const w = a.map(mod);
  let m = 0;
  for (let len = 128; len >= 1; len >>= 1)
    for (let start = 0; start < 256; start += 2 * len) {
      const z = ZETAS[++m];
      for (let j = start; j < start + len; j++) { const t = mulq(z, w[j + len]); w[j + len] = mod(w[j] - t); w[j] = mod(w[j] + t); }
    }
  return w;
};
const intt = (a: Poly): Poly => {
  const w = a.map(mod);
  let m = 256;
  for (let len = 1; len < 256; len <<= 1)
    for (let start = 0; start < 256; start += 2 * len) {
      const z = mod(-ZETAS[--m]);
      for (let j = start; j < start + len; j++) { const t = w[j]; w[j] = mod(t + w[j + len]); w[j + len] = mulq(z, mod(t - w[j + len])); }
    }
  return w.map((x) => mulq(x, 8347681));
};
const pmul = (a: Poly, b: Poly): Poly => a.map((x, i) => mulq(x, b[i]));
const padd = (a: Poly, b: Poly): Poly => a.map((x, i) => mod(x + b[i]));
const psub = (a: Poly, b: Poly): Poly => a.map((x, i) => mod(x - b[i]));
const centered = (x: number, m: number): number => { let r = x % m; if (r > m / 2) r -= m; return r; };
const signed = (x: number): number => (x > (Q - 1) / 2 ? x - Q : x);
const inf = (vec: Poly[]): number => Math.max(...vec.flat().map((x) => Math.abs(signed(mod(x)))));

const rejNtt = (seed: Buffer): Poly => {
  for (let len = 1024; ; len *= 2) {
    const s = shake('shake128', seed, len), out: Poly = [];
    for (let i = 0; i + 3 <= len && out.length < N; i += 3) { const z = s[i] | (s[i + 1] << 8) | ((s[i + 2] & 127) << 16); if (z < Q) out.push(z); }
    if (out.length === N) return out;
  }
};
const rejBounded = (seed: Buffer): Poly => {
  for (let len = 512; ; len *= 2) {
    const s = shake('shake256', seed, len), out: Poly = [];
    for (let i = 0; i < len && out.length < N; i++)
      for (const z of [s[i] & 15, s[i] >> 4]) if (z < 9 && out.length < N) out.push(mod(4 - z));
    if (out.length === N) return out;
  }
};
const bitPack = (coeffs: Poly, bits: number): Buffer => {
  const out = Buffer.alloc((coeffs.length * bits) / 8);
  let acc = 0n, n = 0, o = 0;
  for (const c of coeffs) { acc |= BigInt(c) << BigInt(n); n += bits; while (n >= 8) { out[o++] = Number(acc & 255n); acc >>= 8n; n -= 8; } }
  return out;
};
const expandA = (rho: Buffer): Poly[][] =>
  Array.from({ length: K }, (_, r) => Array.from({ length: L }, (_, s) => rejNtt(cat(rho, u8(s), u8(r)))));
const mulA = (A: Poly[][], vhat: Poly[]): Poly[] =>
  A.map((row) => intt(row.reduce((acc, a, s) => padd(acc, pmul(a, vhat[s])), new Array<number>(N).fill(0))));
const highLow = (x: number): [number, number] => {
  const r = mod(x), r0 = centered(r, 2 * G2);
  if (r - r0 === Q - 1) return [0, r0 - 1];
  return [(r - r0) / (2 * G2), r0];
};

type MlDsaKey = { pk: Buffer; A: Poly[][]; key: Buffer; tr: Buffer; s1h: Poly[]; s2h: Poly[]; t0h: Poly[] };

const mldsaKey = (xi: Buffer): MlDsaKey => {
  const h = shake('shake256', cat(xi, u8(K), u8(L)), 128);
  const rho = h.subarray(0, 32), rhoP = h.subarray(32, 96), key = h.subarray(96, 128);
  const A = expandA(rho);
  const s1 = Array.from({ length: L }, (_, r) => rejBounded(cat(rhoP, Buffer.from([r, 0]))));
  const s2 = Array.from({ length: K }, (_, r) => rejBounded(cat(rhoP, Buffer.from([r + L, 0]))));
  const t = mulA(A, s1.map(ntt)).map((p, i) => padd(p, s2[i]));
  const t1: Poly[] = [], t0: Poly[] = [];
  for (const p of t) { const r0 = p.map((x) => centered(x, 1 << 13)); t0.push(r0.map(mod)); t1.push(p.map((x, j) => (x - r0[j]) / (1 << 13))); }
  const pk = cat(rho, ...t1.map((p) => bitPack(p, 10)));
  return { pk, A, key, tr: shake('shake256', pk, 64), s1h: s1.map(ntt), s2h: s2.map(ntt), t0h: t0.map(ntt) };
};
const sampleInBall = (ct: Buffer): Poly => {
  const s = shake('shake256', ct, 4096), c = new Array<number>(N).fill(0);
  const signs = s.readBigUInt64LE(0);
  let pos = 8;
  for (let i = N - TAU; i < N; i++) {
    let j;
    do { j = s[pos++]; } while (j > i);
    c[i] = c[j];
    c[j] = (signs >> BigInt(i + TAU - N)) & 1n ? Q - 1 : 1;
  }
  return c;
};
const mldsaSign = (sk: MlDsaKey, msg: Buffer, ctx: Buffer, rnd: Buffer): Buffer => {
  const mu = shake('shake256', cat(sk.tr, u8(0), u8(ctx.length), ctx, msg), 64);
  const rhoPP = shake('shake256', cat(sk.key, rnd, mu), 64);
  for (let kappa = 0; ; kappa += L) {
    const y = Array.from({ length: L }, (_, r) => {
      const index = Buffer.alloc(2);
      index.writeUInt16LE(kappa + r);
      const v = shake('shake256', cat(rhoPP, index), 640), out: Poly = [];
      let acc = 0n, n = 0, i = 0;
      while (out.length < N) { while (n < 20) { acc |= BigInt(v[i++]) << BigInt(n); n += 8; } out.push(mod(G1 - Number(acc & 0xfffffn))); acc >>= 20n; n -= 20; }
      return out;
    });
    const w = mulA(sk.A, y.map(ntt));
    const w1 = w.map((p) => p.map((x) => highLow(x)[0]));
    const ct = shake('shake256', cat(mu, ...w1.map((p) => bitPack(p, 4))), 48);
    const ch = ntt(sampleInBall(ct));
    const cs1 = sk.s1h.map((s) => intt(pmul(ch, s)));
    const cs2 = sk.s2h.map((s) => intt(pmul(ch, s)));
    const z = y.map((p, i) => padd(p, cs1[i]));
    const wcs2 = w.map((p, i) => psub(p, cs2[i]));
    if (inf(z) >= G1 - BETA || Math.max(...wcs2.flat().map((x) => Math.abs(highLow(x)[1]))) >= G2 - BETA) continue;
    const ct0 = sk.t0h.map((t) => intt(pmul(ch, t)));
    const hint = wcs2.map((p, i) => p.map((x, j) => (highLow(x)[0] !== highLow(mod(x + ct0[i][j]))[0] ? 1 : 0)));
    if (inf(ct0) >= G2 || hint.flat().reduce((a: number, b) => a + b, 0) > OMEGA) continue;
    const hb = Buffer.alloc(OMEGA + K);
    let idx = 0;
    hint.forEach((p, i) => { p.forEach((v, j) => { if (v) hb[idx++] = j; }); hb[OMEGA + i] = idx; });
    return cat(ct, ...z.map((p) => bitPack(p.map((x) => G1 - signed(x)), 20)), hb);
  }
};

const PREFIX = Buffer.from('CompositeAlgorithmSignatures2025');
const LABEL = Buffer.from('COMPSIG-MLDSA65-Ed25519-SHA512');

export type CompositeKey = { publicKey: Buffer; sign: (context: string, message: Buffer) => Buffer };

/** A fresh key: `publicKey` is `mldsaPK || ed25519PK`, 1,984 bytes; a signature 3,373 bytes. */
export function compositeKey(): CompositeKey {
  const ml = mldsaKey(randomBytes(32));
  const { privateKey, publicKey } = generateKeyPairSync('ed25519');
  const edPublic = Buffer.from(publicKey.export({ format: 'jwk' }).x!, 'base64url');
  return {
    publicKey: cat(ml.pk, edPublic),
    sign: (context, message) => {
      const ctx = Buffer.from(`counted/${context}`);
      const representative = cat(PREFIX, LABEL, u8(ctx.length), ctx, createHash('sha512').update(message).digest());
      return cat(mldsaSign(ml, representative, LABEL, randomBytes(32)), edSign(null, representative, privateKey));
    },
  };
}

const field = (x: Uint8Array): Buffer => {
  const length = Buffer.alloc(4);
  length.writeUInt32BE(x.length);
  return cat(length, x);
};

/** `keys_stmt` of SPEC 9.2 with an empty `ext`, as `shared::account_keys::keys_stmt`. */
export function keysStmt(accountId: string, x25519: number[], kem: number[]): Buffer {
  const account = Buffer.from(accountId.replace(/-/g, ''), 'hex');
  return cat(...[Buffer.from('counted/v2/account-keys'), account, Buffer.from(x25519), Buffer.from(kem), Buffer.alloc(0)].map(field));
}
