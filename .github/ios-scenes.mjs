// Checks the scene life cycle on a booted simulator through Appium's XCUITest driver, reading the
// debug-only #scene-probe (packages/mobile/src/scene_probe.rs) off the page: the window shows, the
// key-window lookup the share sheet and alerts use finds it, one scene, `counted://` links reach
// Rust warm and cold, and coming back to the app fires `Resumed`. docs/plans/ios-uiscene.md §3.3.
// Usage: node ios-scenes.mjs <udid> <iPhone|iPad> [out dir]; an Appium server on 127.0.0.1:4723.
import { execFileSync } from 'node:child_process';
import { mkdirSync, writeFileSync } from 'node:fs';

const [udid, kind, out = 'scenes-out'] = process.argv.slice(2);
if (!udid || !['iPhone', 'iPad'].includes(kind)) {
  console.error('usage: node ios-scenes.mjs <udid> <iPhone|iPad> [out dir]');
  process.exit(2);
}
mkdirSync(out, { recursive: true });

const base = 'http://127.0.0.1:4723';
const ELEMENT = 'element-6066-11e4-a52e-4f735466cecf';
const BUNDLE = 'fr.counted.app';
const LINK = 'counted://add';
let session;
let step = 'session';
const lane = process.env.LANE || udid;
const notes = [];
const annotate = (title, message) => notes.push(`${title}: ${message}`);
const level = (failed) => (!failed ? 'notice' : step === 'session' && !process.env.LAST_TRY ? 'warning' : 'error');
const flush = (failed) =>
  console.log(
    `::${level(failed)} title=${`${lane} scenes`.replace(/[%\r\n:,]/g, encodeURIComponent)}::${(notes.join('\n').slice(0, 8000) || 'no output').replace(/[%\r\n]/g, encodeURIComponent)}`,
  );
setTimeout(() => {
  annotate('deadline', `no result after 10 min, stuck at ${step}`);
  flush(true);
  writeFileSync(`${out}/report.json`, JSON.stringify(report, null, 2));
  process.exit(1);
}, 10 * 60000).unref();

async function call(method, path, body) {
  const res = await fetch(base + path, {
    method,
    headers: { 'content-type': 'application/json' },
    body: method === 'POST' ? JSON.stringify(body ?? {}) : undefined,
    signal: AbortSignal.timeout(path === '/session' ? 290000 : 120000),
  });
  const json = await res.json();
  if (!res.ok) throw new Error(`${method} ${path}: ${json.value?.error}: ${json.value?.message}`);
  return json.value;
}
const s = (method, path, body) => call(method, `/session/${session}${path}`, body);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const mobile = (script, args = {}) => s('POST', '/execute/sync', { script: `mobile: ${script}`, args: [args] });
const alertText = () => s('GET', '/alert/text').catch(() => null);
const where = async () =>
  `active app ${await mobile('activeAppInfo').then((a) => a.bundleId, (e) => `unknown (${e})`)}, alert ${JSON.stringify(await alertText())}`;
async function openUrl(url) {
  execFileSync('xcrun', ['simctl', 'openurl', udid, url], { timeout: 60000 });
  let text = null;
  for (const end = Date.now() + 15000; text === null && Date.now() < end; ) {
    await sleep(1000);
    text = await alertText();
  }
  if (text === null) return annotate('link alert', 'none in 15 s');
  annotate('link alert', `${JSON.stringify(text)}, accepted`);
  await s('POST', '/alert/accept').catch((e) => annotate('link alert', `accept failed: ${e}`));
}

const TOUCH_SPY =
  "const d = document.documentElement; if (d.dataset.touches === undefined) for (const t of ['touchstart', 'pointerdown', 'click']) document.addEventListener(t, (e) => { const p = e.touches ? e.touches[0] : e; d.dataset.touches += `${t} ${e.target.id || e.target.tagName} @${Math.round(p.clientX)},${Math.round(p.clientY)}; `; }, true); d.dataset.touches = ''; return 'on';";
const TOUCH_SEEN =
  "const d = document.documentElement; const v = d.dataset.touches; if (v === undefined) return 'no spy'; d.dataset.touches = ''; return v || 'nothing';";
const JS_CLICK = (id) => `const b = document.getElementById('${id}'); if (b) b.click(); return !!b;`;
async function inPage(script) {
  const contexts = await s('GET', '/contexts');
  const web = contexts.find((c) => c.startsWith('WEBVIEW'));
  if (!web) throw new Error(`no webview context in ${contexts}`);
  await s('POST', '/context', { name: web });
  try {
    return await s('POST', '/execute/sync', { script, args: [] });
  } finally {
    await s('POST', '/context', { name: 'NATIVE_APP' });
  }
}

const PAGE_GEOMETRY =
  "const s = getComputedStyle(document.querySelector('.safe-page') || document.body); const b = document.getElementById('welcome-skip'); const r = b && b.getBoundingClientRect(); return { inner: [innerWidth, innerHeight], screen: [screen.width, screen.height], dpr: devicePixelRatio, scale: visualViewport.scale, pad: [s.paddingTop, s.paddingRight], skip: r && [r.x, r.y, r.width, r.height].map(Math.round), hit: r && (document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2) || {}).id, probeTopInsets: ((document.getElementById('scene-probe') || {}).dataset || {}).topInsets };";
async function geometry() {
  const bar = await s('POST', '/execute/sync', { script: 'mobile: deviceScreenInfo', args: [{}] }).then(
    (i) => i.statusBarSize,
    (e) => `${e}`,
  );
  return JSON.stringify({ statusBar: bar, page: await inPage(PAGE_GEOMETRY).catch((e) => `${e}`) });
}
async function measureWelcome() {
  const win = await s('GET', '/window/rect').catch((e) => `${e}`);
  const device = await s('POST', '/execute/sync', { script: 'mobile: deviceInfo', args: [{}] }).then(
    (d) => ({ model: d.model, name: d.name, idiom: d.userInterfaceIdiom }),
    (e) => `${e}`,
  );
  const web = await s('POST', '/element', { using: 'class name', value: 'XCUIElementTypeWebView' }).then(
    (w) => s('GET', `/element/${w[ELEMENT]}/rect`),
    (e) => `${e}`,
  );
  const page = await inPage(PAGE_GEOMETRY).catch((e) => `${e}`);
  const next = await element('Next', 'Button', 3000)
    .then((n) => s('POST', `/element/${n}/click`))
    .then(() => 'sent', (e) => `${e}`);
  await sleep(2000);
  const nextSeen = await inPage(TOUCH_SEEN).catch((e) => `${e}`);
  return JSON.stringify({ window: win, device, webView: web, page, nextTap: `${next}, page saw ${nextSeen}` });
}
async function pastWelcome() {
  const either = 'type == "XCUIElementTypeButton" AND label IN {"Skip", "Share with friends"}';
  const end = Date.now() + 60000;
  while (!(await s('POST', '/element', { using: '-ios predicate string', value: either }).catch(() => null))) {
    if (Date.now() > end) throw new Error(`neither Skip nor Share with friends after 60 s; ${await where()}`);
    await sleep(500);
  }
  await sleep(2000);
  let skip = await element('Skip', 'Button', 3000).catch(() => null);
  if (!skip) return 'no welcome';
  const geo = await geometry();
  const tries = [`spy ${await inPage(TOUCH_SPY).catch((e) => `failed: ${e}`)}`];
  for (let attempt = 1; attempt <= 4; attempt++) {
    const how = attempt <= 2 ? 'click' : 'coordinate tap';
    const rect = await s('GET', `/element/${skip}/rect`).catch(() => null);
    const sent = await Promise.resolve()
      .then(() =>
        how === 'click'
          ? s('POST', `/element/${skip}/click`)
          : mobile('tap', { x: rect.x + rect.width / 2, y: rect.y + rect.height / 2 }),
      )
      .then(() => 'sent', (e) => `${e}`);
    const start = await element('Get started', 'Button', 10000).catch(() => null);
    const seen = await inPage(TOUCH_SEEN).catch((e) => `unreadable (${e})`);
    tries.push(`${how} ${sent} at ${JSON.stringify(rect)}, page saw ${JSON.stringify(seen)}`);
    if (start) {
      await s('POST', `/element/${start}/click`);
      return `${attempt === 1 ? 'welcome skipped' : `welcome skipped on try ${attempt}: ${tries.join('; ')}`}; geometry ${geo}`;
    }
    skip = await element('Skip', 'Button', 3000);
  }
  const systemTop = (JSON.parse(geo).page?.probeTopInsets || '').startsWith('0/');
  failed ||= !systemTop;
  tries.push(`measured ${await measureWelcome()}`);
  const clicked = await inPage(JS_CLICK('welcome-skip')).catch((e) => `${e}`);
  await element('Get started', 'Button', 10000);
  const started = await inPage(JS_CLICK('welcome-start')).catch((e) => `${e}`);
  // iOS gives this window no top inset, so the page follows it; the probe's top hit says who takes the touch.
  const verdict = systemTop ? 'WARN: the window has no top safe area and the band above y 80 takes no touch' : 'FAIL: no Skip touch moved the page';
  if (systemTop) console.log(`::warning title=${lane} top band::geometry ${geo}`);
  return `${verdict}: geometry ${geo}; ${tries.join('; ')}; went on by JS click (Skip ${clicked}, Get started ${started}); ${await where()}`;
}

async function element(label, type, timeout = 60000) {
  const named = `(label == "${label}" OR name == "${label}")`;
  const value = type ? `type == "XCUIElementType${type}" AND ${named}` : named;
  const end = Date.now() + timeout;
  for (;;) {
    try {
      return (await s('POST', '/element', { using: '-ios predicate string', value }))[ELEMENT];
    } catch (e) {
      if (Date.now() > end) throw e;
      await sleep(500);
    }
  }
}
async function shot(name) {
  writeFileSync(`${out}/${name}.png`, Buffer.from(await s('GET', '/screenshot'), 'base64'));
}

async function dump(title) {
  try {
    const contexts = await s('GET', '/contexts');
    const source = await s('GET', '/source');
    const tree = [...source.matchAll(/<XCUIElementType(\w+)([^>]*)>/g)].map(([, type, attrs]) => {
      const label = /\blabel="([^"]*)"/.exec(attrs) || /\bname="([^"]*)"/.exec(attrs);
      return label ? `${type}:${label[1]}` : type;
    });
    annotate(`${title} screen`, `contexts ${JSON.stringify(contexts)}\n${tree.join('\n').slice(0, 6000) || source.slice(0, 6000)}`);
  } catch (e) {
    annotate(`${title} screen`, `no source: ${e}`);
  }
}

async function probe() {
  const contexts = await s('GET', '/contexts');
  const web = contexts.find((c) => c.startsWith('WEBVIEW'));
  if (!web) return null;
  await s('POST', '/context', { name: web });
  try {
    return await s('POST', '/execute/sync', {
      script: "const p = document.getElementById('scene-probe'); return p && { ...p.dataset };",
      args: [],
    });
  } finally {
    await s('POST', '/context', { name: 'NATIVE_APP' });
  }
}

async function until(what, test, timeout = 30000) {
  const start = Date.now();
  const end = start + timeout;
  let last;
  for (;;) {
    last = await probe().catch((e) => ({ error: String(e) }));
    if (last && !last.error && test(last)) return { ...last, waited: `${Math.round((Date.now() - start) / 1000)} s` };
    if (Date.now() > end) throw new Error(`${what}: probe stayed ${JSON.stringify(last)}`);
    await sleep(1000);
  }
}

const report = [];
let failed = false;
let dumped = false;
async function check(name, run) {
  step = name;
  try {
    const detail = await run();
    report.push({ name, ok: true, detail });
    console.log(`ok   ${name} ${JSON.stringify(detail)}`);
    annotate(`ok ${name}`, JSON.stringify(detail));
  } catch (e) {
    failed = true;
    report.push({ name, ok: false, error: String(e) });
    console.log(`FAIL ${name}: ${e}`);
    annotate(`FAIL ${name}`, `${e}; ${await where()}`);
    if (!dumped) {
      dumped = true;
      await dump(name);
    }
  }
  await shot(name.replace(/\W+/g, '-')).catch(() => {});
}

try {
  session = (
    await call('POST', '/session', {
      capabilities: {
        alwaysMatch: {
          platformName: 'iOS',
          'appium:automationName': 'XCUITest',
          'appium:udid': udid,
          'appium:isHeadless': true,
          'appium:simulatorStartupTimeout': 300000,
          'appium:bundleId': BUNDLE,
          'appium:processArguments': { args: ['-AppleLanguages', '(en)', '-AppleLocale', 'en_US'] },
          'appium:newCommandTimeout': 600,
          'appium:webviewConnectTimeout': 30000,
          'appium:additionalWebviewBundleIds': ['*'],
          'appium:usePrebuiltWDA': true,
          'appium:derivedDataPath': process.env.WDA_DERIVED_DATA,
          'appium:wdaLaunchTimeout': 60000,
          'appium:wdaConnectionTimeout': 90000,
          'appium:wdaStartupRetries': 1,
          'appium:showXcodeLog': true,
        },
      },
    })
  ).sessionId;

  step = 'welcome';
  annotate('welcome', await pastWelcome());

  await check('launch shows the window in one scene', async () => {
    await element('Share with friends', 'Button');
    return until('key window in one scene', (p) => p.keyWindow === 'true' && p.scenes === '1');
  });

  await check('warm link reaches Rust', async () => {
    const before = Number((await until('probe', () => true)).opened);
    await openUrl(LINK);
    return until('Opened after a warm link', (p) => Number(p.opened) >= before + 1, 90000);
  });

  await check('returning to the app fires Resumed', async () => {
    const before = Number((await until('probe', () => true)).resumed);
    await mobile('backgroundApp', { seconds: 3 });
    return until('Resumed after background', (p) => Number(p.resumed) >= before + 1);
  });

  if (kind === 'iPad') {
    await check('rotation keeps one scene and its key window', async () => {
      await s('POST', '/orientation', { orientation: 'LANDSCAPE' });
      await sleep(2000);
      const turned = await until('key window after rotation', (p) => p.keyWindow === 'true' && p.scenes === '1');
      await s('POST', '/orientation', { orientation: 'PORTRAIT' });
      return turned;
    });
  }

  await check('cold link reaches Rust', async () => {
    await mobile('terminateApp', { bundleId: BUNDLE });
    await sleep(2000);
    await openUrl(LINK);
    return until('Opened after a cold link', (p) => Number(p.opened) >= 1 && p.keyWindow === 'true', 90000);
  });
} catch (e) {
  failed = true;
  annotate('FAIL', `${step}: ${e}${e?.cause ? ` (cause: ${e.cause.code || e.cause})` : ''}`);
  if (session && !dumped) await dump(step);
} finally {
  writeFileSync(`${out}/report.json`, JSON.stringify(report, null, 2));
  if (session) await s('DELETE', '').catch(() => {});
}
flush(failed);
// 3: no session, which the workflow retries once.
process.exit(!failed ? 0 : step === 'session' ? 3 : 1);
