// The program did not load, or stopped: shows the block the server sent (app_fault.rs). Before
// everything else and in ES5, since a line below may throw on an old browser.
(function () {
  if (document.documentElement.getAttribute('data-plat') !== 'web') return;
  var started = false, shown = false, accepted = false;
  function show(old) {
    var block = document.getElementById('boot-fault');
    if (!block || accepted) return;
    shown = !old;
    block.hidden = false;
    document.getElementById('boot-fault-stopped').hidden = old;
    document.getElementById('boot-fault-old').hidden = !old;
    document.getElementById('boot-fault-reload').hidden = old;
    document.getElementById('boot-fault-continue').hidden = !old;
    document.getElementById('boot-fault-reload').onclick = function () { location.reload(); };
    document.getElementById('boot-fault-continue').onclick = function () { accepted = true; block.hidden = true; };
  }
  function parsed(then) {
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', then);
    else then();
  }
  function failed() { parsed(function () { if (!started) show(false); }); }
  function stopped(reason) {
    if (started && window.WebAssembly && WebAssembly.RuntimeError && reason instanceof WebAssembly.RuntimeError) show(false);
    return started;
  }
  window._countedStarted = function () {
    if (shown) document.getElementById('boot-fault').hidden = true;
    started = true;
    shown = false;
  };
  window.addEventListener('error', function (e) {
    if (e.target && e.target.tagName === 'SCRIPT') { if (!started) failed(); return; }
    stopped(e.error);
  }, true);
  window.addEventListener('unhandledrejection', function (e) { if (!stopped(e.reason)) failed(); });
  if (!window.CSSLayerBlockRule) parsed(function () { show(true); });
  else setTimeout(failed, 45000);
})();
(function () {
  var dark = matchMedia('(prefers-color-scheme: dark)');
  var chosen;
  function stored() {
    try {
      return JSON.parse(localStorage.getItem('counted_theme'));
    } catch (e) {
      return null;
    }
  }
  function paint() {
    var t = chosen || stored();
    var isDark = t === 'dark' || (t === 'system' && dark.matches);
    document.documentElement.dataset.theme = isDark ? 'counted-dark' : 'counted';
    var meta = document.querySelector('meta[name="theme-color"]');
    if (meta) meta.content = isDark ? '#1B221F' : '#F4F8F6';
  }
  window.countedTheme = function (t) {
    chosen = t;
    paint();
  };
  dark.addEventListener('change', paint);
  paint();
  // A Secret Santa link carries its result in the fragment, which the server never sees: the
  // server-rendered organiser stays hidden until the app shows the result, or the page blinks.
  if (location.hash.slice(0, 4) === '#s2.') document.documentElement.dataset.santaLink = '';
  document.addEventListener('touchstart', function () {}, { passive: true });
  // Capture, because `scroll` does not bubble. Scoped to the element that scrolled: mid-transition
  // the exiting page overlay holds a header too, and only the live one may change.
  document.addEventListener('scroll', function (e) {
    var t = e.target;
    if (!t || t.nodeType !== 1) return;
    var bar = t.querySelector('.nav-material');
    if (bar) bar.classList.toggle('is-scrolled', t.scrollTop > 2);
  }, { capture: true, passive: true });
  // The iOS toast is a banner: it follows a drag (down only grudgingly) and a release 24px up
  // dismisses it through its own click, the one event Rust sees. Its exit starts here, before the
  // click reaches Rust, so the flick carries straight on. `transform`, because the CSS
  // entrance and exit own `translate`.
  var banner = null;
  document.addEventListener('pointerdown', function (e) {
    if (document.documentElement.dataset.plat !== 'ios' || !(e.target instanceof Element)) return;
    var el = e.target.closest('.app-toast:not([data-leaving])');
    if (!el) return;
    banner = { el: el, id: e.pointerId, y: e.clientY };
    el.style.transition = 'none';
  }, { passive: true });
  document.addEventListener('pointermove', function (e) {
    if (!banner || e.pointerId !== banner.id) return;
    var dy = e.clientY - banner.y;
    banner.el.style.transform = 'translateY(' + (dy < 0 ? dy : dy / 4) + 'px)';
  }, { passive: true });
  function dropBanner(e) {
    if (!banner || e.pointerId !== banner.id) return;
    var b = banner;
    banner = null;
    b.el.style.transition = '';
    if (e.type === 'pointerup' && e.clientY - b.y < -24) {
      b.el.setAttribute('data-leaving', 'true');
      b.el.click();
    } else {
      b.el.style.transition = 'transform var(--motion-fade) ease-out, translate var(--motion-fade) ease-in, opacity var(--motion-fade) ease-in';
      b.el.style.transform = '';
    }
  }
  document.addEventListener('pointerup', dropBanner, { passive: true });
  document.addEventListener('pointercancel', dropBanner, { passive: true });
  // Long press on a row: `data-long-press` names a hidden button. A finger held 500ms within 10px
  // clicks it, the one event Rust sees (a Medium haptic and the row's actions sheet). The click the
  // release may then synthesise is eaten, and `_countedLongPressed` tells the row swipe to let go.
  // A control inside the row keeps its own press. From 150ms the row sinks (`data-pressing`), so
  // the hold shows before it opens.
  var press = null;
  window._countedLongPressed = false;
  function dropPress() {
    if (press) {
      clearTimeout(press.timer);
      clearTimeout(press.sink);
      press.row.removeAttribute('data-pressing');
    }
    press = null;
  }
  document.addEventListener('pointerdown', function (e) {
    dropPress();
    window._countedLongPressed = false;
    if (e.pointerType !== 'touch' || !e.isPrimary || !(e.target instanceof Element)) return;
    var row = e.target.closest('[data-long-press]');
    if (!row) return;
    var control = e.target.closest('button, a, input, select, textarea, label');
    if (control && control !== row && row.contains(control)) return;
    var target = document.getElementById(row.getAttribute('data-long-press'));
    if (!target) return;
    press = { row: row, id: e.pointerId, x: e.clientX, y: e.clientY, sink: setTimeout(function () {
      row.setAttribute('data-pressing', '');
    }, 150), timer: setTimeout(function () {
      dropPress();
      target.click();
      window._countedLongPressed = true;
    }, 500) };
  }, { capture: true, passive: true });
  document.addEventListener('pointermove', function (e) {
    if (press && e.pointerId === press.id && Math.max(Math.abs(e.clientX - press.x), Math.abs(e.clientY - press.y)) > 10) dropPress();
  }, { capture: true, passive: true });
  document.addEventListener('pointerup', dropPress, { capture: true, passive: true });
  document.addEventListener('pointercancel', dropPress, { capture: true, passive: true });
  document.addEventListener('click', function (e) {
    if (!window._countedLongPressed || !e.isTrusted) return;
    window._countedLongPressed = false;
    e.preventDefault();
    e.stopPropagation();
  }, true);
  document.addEventListener('contextmenu', function (e) {
    if (press || window._countedLongPressed) e.preventDefault();
  }, true);
  // The web keeps each page's scroll for a back or forward: the scroller is the page's
  // `.app-container`, not the window, so the browser's own restoration finds nothing. It is put
  // back once the page has grown tall enough, or after a second at the most.
  var scrolls = {};
  function here() { return location.pathname + location.search; }
  document.addEventListener('scroll', function (e) {
    if (document.documentElement.dataset.plat !== 'web' || !(e.target instanceof Element)) return;
    if (e.target.classList.contains('app-container')) scrolls[here()] = e.target.scrollTop;
  }, { capture: true, passive: true });
  window.addEventListener('popstate', function () {
    var want = scrolls[here()];
    if (document.documentElement.dataset.plat !== 'web' || !want) return;
    var left = document.querySelector('.app-container');
    var frames = 0;
    (function put() {
      frames++;
      var el = document.querySelector('.app-container');
      var fresh = el && el !== left;
      var room = fresh ? el.scrollHeight - el.clientHeight : 0;
      if (fresh && (room >= want || frames >= 60)) { el.scrollTop = Math.min(want, room); return; }
      if (frames < 60) requestAnimationFrame(put);
    })();
  });
  // A combobox's list drops up, above a field the keyboard leaves at the bottom of what is visible.
  // When it does not fit above and there is more room below, it drops down instead.
  function placeList(list, wrap) {
    list.removeAttribute('data-drop');
    var vv = window.visualViewport;
    var top = 0, bottom = vv ? vv.offsetTop + vv.height : innerHeight;
    for (var el = wrap.parentElement; el; el = el.parentElement) {
      var o = getComputedStyle(el).overflowY;
      if (o === 'auto' || o === 'scroll') {
        var s = el.getBoundingClientRect();
        top = s.top;
        bottom = Math.min(bottom, s.bottom);
        break;
      }
    }
    var w = wrap.getBoundingClientRect();
    if (list.getBoundingClientRect().top < top && bottom - w.bottom > w.top - top) list.setAttribute('data-drop', 'down');
  }
  document.addEventListener('focusin', function (e) {
    var field = e.target;
    if (!(field instanceof HTMLInputElement) || field.getAttribute('role') !== 'combobox' || field._countedList) return;
    var wrap = field.closest('.relative');
    if (!wrap) return;
    field._countedList = true;
    var sized = new ResizeObserver(function (entries) {
      entries.forEach(function (en) { if (en.target.isConnected) placeList(en.target, wrap); });
    });
    function found() {
      var list = wrap.querySelector(':scope > [role="listbox"]');
      if (list && !list._countedList) { list._countedList = true; sized.observe(list); }
    }
    var added = new MutationObserver(found);
    added.observe(wrap, { childList: true });
    found();
    field.addEventListener('focusout', function () {
      added.disconnect();
      sized.disconnect();
      field._countedList = false;
    }, { once: true });
  });
  // A row deleted from its list fades where it stood, then what was below it closes the gap. The
  // delete runs at once and Dioxus drops the row: the rows are measured at the confirm, and the
  // row's leaving plays on a copy that nothing reads.
  function token(name) {
    return parseFloat(getComputedStyle(document.documentElement).getPropertyValue(name)) || 0;
  }
  document.addEventListener('click', function (e) {
    if (!(e.target instanceof Element) || !e.target.closest('#confirm-modal-confirm, #occurrence-delete-one, #occurrence-delete-stop')) return;
    var row = document.querySelector('[data-delete-pending]');
    if (!row || !row.parentElement || matchMedia('(prefers-reduced-motion: reduce)').matches) return;
    var list = row.parentElement;
    var day = row.closest('.ledger-day');
    var movers = [];
    for (var n = row.nextElementSibling; n; n = n.nextElementSibling) movers.push(n);
    for (var d = day && day.nextElementSibling; d; d = d.nextElementSibling) movers.push(d);
    movers = movers.filter(function (m) { return m.getBoundingClientRect().top < innerHeight; });
    var tops = movers.map(function (m) { return m.getBoundingClientRect().top; });
    var rect = row.getBoundingClientRect();
    var ghost = row.cloneNode(true);
    ghost.removeAttribute('id');
    ghost.removeAttribute('data-delete-pending');
    ghost.querySelectorAll('[id]').forEach(function (el) { el.removeAttribute('id'); });
    ghost.setAttribute('aria-hidden', 'true');
    ghost.inert = true;
    var frames = 0;
    (function gone() {
      if (row.isConnected) {
        if (++frames < 60) requestAnimationFrame(gone);
        return;
      }
      var fade = token('--motion-fade');
      var easing = getComputedStyle(document.documentElement).getPropertyValue('--ease-standard').trim() || 'ease';
      if (list.isConnected) {
        ghost.style.cssText = 'position:fixed;margin:0;pointer-events:none;left:' + rect.left + 'px;top:' + rect.top + 'px;width:' + rect.width + 'px;height:' + rect.height + 'px';
        list.appendChild(ghost);
        ghost.animate([{ opacity: 1, translate: '0 0' }, { opacity: 0, translate: '-24px 0' }], { duration: fade, easing: easing, fill: 'forwards' })
          .finished.then(function () { ghost.remove(); }, function () { ghost.remove(); });
      }
      movers.forEach(function (m, i) {
        var dy = tops[i] - m.getBoundingClientRect().top;
        if (m.isConnected && dy) m.animate([{ translate: '0 ' + dy + 'px' }, { translate: '0 0' }], { duration: token('--motion-move'), delay: fade, easing: easing, fill: 'backwards' });
      });
    })();
  }, true);
})();
