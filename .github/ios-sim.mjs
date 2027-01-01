// Drives the create-project sheet on a booted iPhone simulator through Appium's XCUITest driver
// (real touches through WebDriverAgent) and reads visualViewport.offsetTop from the page after
// each tap. WebKit's focus reveal pans the visual viewport; the owned tap in
// packages/ui/src/common/keyboard.rs must keep it at 0. docs/e2e.md "iOS" in the private repo.
// Usage: node ios-sim.mjs <udid> [out dir]; an Appium server must listen on 127.0.0.1:4723.
import { mkdirSync, writeFileSync } from 'node:fs';

const [udid, out = 'sim-out'] = process.argv.slice(2);
if (!udid) {
  console.error('usage: node ios-sim.mjs <udid> [out dir]');
  process.exit(2);
}
mkdirSync(out, { recursive: true });

const base = 'http://127.0.0.1:4723';
const ELEMENT = 'element-6066-11e4-a52e-4f735466cecf';
const FIELDS = [
  ['Project name', 'add-project-name'],
  ['You', 'add-project-me'],
  ['First name', 'add-project-user'],
];
let session;
let step = 'session';
const lane = process.env.LANE || udid;
const notes = [];
const annotate = (title, message) => notes.push(`${title}: ${message}`);
const level = (failed) => (!failed ? 'notice' : step === 'session' && !process.env.LAST_TRY ? 'warning' : 'error');
const flush = (failed) =>
  console.log(
    `::${level(failed)} title=${`${lane} keyboard`.replace(/[%\r\n:,]/g, encodeURIComponent)}::${(notes.join('\n').slice(0, 8000) || 'no output').replace(/[%\r\n]/g, encodeURIComponent)}`,
  );
setTimeout(() => {
  annotate('deadline', `no result after 8 min, stuck at ${step}`);
  flush(true);
  writeFileSync(`${out}/report.json`, JSON.stringify(report, null, 2));
  process.exit(1);
}, 8 * 60000).unref();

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

async function element(label, type, timeout = 30000) {
  const named = `(label == "${label}" OR name == "${label}" OR label CONTAINS "${label}")`;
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
const tap = async (label, type) => s('POST', `/element/${await element(label, type)}/click`);
const where = async () =>
  `active app ${await s('POST', '/execute/sync', { script: 'mobile: activeAppInfo', args: [{}] }).then((a) => a.bundleId, (e) => `unknown (${e})`)}, alert ${JSON.stringify(await s('GET', '/alert/text').catch(() => null))}`;

const TOUCH_SPY =
  "const d = document.documentElement; if (d.dataset.touches === undefined) for (const t of ['touchstart', 'pointerdown', 'click']) document.addEventListener(t, (e) => { const p = e.touches ? e.touches[0] : e; d.dataset.touches += `${t} ${e.target.id || e.target.tagName} @${Math.round(p.clientX)},${Math.round(p.clientY)}; `; }, true); d.dataset.touches = ''; return 'on';";
const TOUCH_SEEN =
  "const d = document.documentElement; const v = d.dataset.touches; if (v === undefined) return 'no spy'; d.dataset.touches = ''; return v || 'nothing';";
const JS_CLICK = (id) => `const b = document.getElementById('${id}'); if (b) b.click(); return !!b;`;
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
    if (Date.now() > end) throw new Error('neither Skip nor Share with friends after 60 s');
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
          : s('POST', '/execute/sync', { script: 'mobile: tap', args: [{ x: rect.x + rect.width / 2, y: rect.y + rect.height / 2 }] }),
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

// A user scrolls the sheet to a field the keyboard or the footer covers before tapping it: the sheet's own scroller,
// never the viewport, and only the scroller's visible part counts.
const REVEAL = (id) => `const f = document.getElementById('${id}');
if (!f) return 'no #${id}';
let p = f.parentElement;
while (p && !(p.scrollHeight > p.clientHeight && /auto|scroll/.test(getComputedStyle(p).overflowY))) p = p.parentElement;
const r = f.getBoundingClientRect();
const box = p ? p.getBoundingClientRect() : { top: 0, bottom: Infinity };
const room = Math.round(Math.min(visualViewport.height, box.bottom));
const out = { top: Math.round(r.top), bottom: Math.round(r.bottom), room };
if (r.bottom > room - 8 || r.top < box.top) {
  out.scroller = p ? p.id || p.className.slice(0, 40) : null;
  if (p) p.scrollTop += (r.top + r.bottom) / 2 - (Math.max(box.top, 0) + room) / 2;
  out.after = Math.round(f.getBoundingClientRect().bottom);
}
const a = f.getBoundingClientRect();
const under = document.elementFromPoint(a.left + 10, (a.top + a.bottom) / 2);
out.under = under ? under.id || under.tagName : 'nothing';
return out;`;

const report = [];
let failed = false;
let dumped = false;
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
          'appium:bundleId': 'fr.counted.app',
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

  step = 'open the sheet';
  await tap('Share with friends', 'Button');
  await element('New project');
  await sleep(1000);
  await shot('sheet');
  const spy = await inPage(TOUCH_SPY).catch((e) => `failed: ${e}`);

  for (const [label, id] of FIELDS) {
    step = label;
    const reveal = await inPage(REVEAL(id)).catch((e) => `${e}`);
    await tap(label, 'TextField');
    await sleep(1500);
    const touches = spy === 'on' ? await inPage(TOUCH_SEEN).catch((e) => `unreadable (${e})`) : `spy ${spy}`;
    await shot(id);
    const page = await inPage(
      'return { offsetTop: visualViewport.offsetTop, height: visualViewport.height, inner: innerHeight, focused: document.activeElement && document.activeElement.id }',
    );
    const keyboard = await s('GET', '/appium/device/is_keyboard_shown');
    const ok = page.offsetTop === 0 && keyboard === true && page.focused === id;
    failed ||= !ok;
    report.push({ label, id, keyboard, ...page, ok });
    const line = `${label}: focused=${page.focused} keyboard=${keyboard} offsetTop=${page.offsetTop} vv.height=${page.height} innerHeight=${page.inner}; before the tap ${JSON.stringify(reveal)}; page saw ${JSON.stringify(touches)}`;
    console.log(`${ok ? 'ok  ' : 'FAIL'} ${line}`);
    annotate(ok ? 'ok' : 'FAIL', line);
    if (!ok && !dumped) {
      dumped = true;
      await dump(label);
    }
    if (id === 'add-project-name') {
      step = 'Next to the people step';
      await s('POST', `/element/${await element(label, 'TextField')}/value`, { text: 'Trip' });
      if ((await inPage(JS_CLICK('add-project-next'))) !== true) throw new Error('no Next button');
      await sleep(1000);
    }
  }
} catch (e) {
  failed = true;
  annotate('FAIL', `${step}: ${e}${e?.cause ? ` (cause: ${e.cause.code || e.cause})` : ''}`);
  if (session) {
    annotate('at failure', await where());
    if (!dumped) await dump('keyboard');
  }
} finally {
  writeFileSync(`${out}/report.json`, JSON.stringify(report, null, 2));
  if (session) await s('DELETE', '').catch(() => {});
}
flush(failed);
// 3: no session, which the workflow retries once.
process.exit(!failed ? 0 : step === 'session' ? 3 : 1);
