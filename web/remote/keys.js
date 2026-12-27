/* ---- the keyboard ----
   A key that goes down here goes down there, and comes up there when it comes up here. That gives the same letters as long as both keyboards have the same layout. If they do not, what a
   key writes goes as text, and only what is no letter still goes as a key.
   Both PCs say which layout counts in the window that is in front right now, see "keyboard" in docs/protocol.md. */
const keys = (() => {
  const field = $('field');
  /* These always stay here: what one hears is heard here. */
  const OWN = /^(Audio|Media|Launch|Browser|Volume|MicrophoneMute|Bass|Treble)/;
  const LOCKS = ['CapsLock', 'NumLock'], HOLD = 600;
  const down = new Set();
  let mine = '', theirs = '';                 // the layouts
  let ctrl = 0, esc = 0, locks = '';          // a Ctrl that may not be one, an Esc that is held, and what was said last about the two locks
  let dead = false, whole = false;            // an accent waits for its letter; every key comes here, also those that Windows would take
  let done = false;                           // the last key has gone over as a key: whatever else it writes here is nothing new
  const same = () => !!mine && mine === theirs;

  /* ---- what goes over ---- */
  function key(code, on, meaning) {
    if (on) down.add(code); else if (!down.delete(code)) return;
    order.put(`K${code},${on ? 1 : 0}${on && meaning ? ',' + meaning : ''}`);
  }
  const tap = (code, meaning) => { key(code, true, meaning); key(code, false); };
  function text(s) {
    before();
    if (s) order.put('t' + s);
  }
  /* With the locks as they are here a key writes the same there, whatever was the case over there before. */
  function lock(e) {
    const is = LOCKS.map(k => e.getModifierState(k) ? 1 : 0).join('');
    if (is !== locks) { locks = is; order.put('L' + is); }
  }
  /* Windows makes AltGr out of two keys: a Ctrl that nobody has pressed, and right behind it the right Alt. So a Ctrl waits until it is clear what it is, but nothing overtakes it. */
  function before() {
    if (!ctrl) return;
    clearTimeout(ctrl);
    ctrl = 0;
    key('ControlLeft', true);
  }

  /* ---- what comes ---- */
  const altGr = e => e.getModifierState('AltGraph');
  const writes = e => [...e.key].length === 1 || e.key === 'Dead';
  /* Whether it is a letter, and not part of a shortcut. */
  const letter = e => writes(e) && (altGr(e) || !e.ctrlKey && !e.altKey && !e.metaKey);
  function pressed(e) {
    lock(e);
    if (e.code === 'ControlLeft' && !down.has(e.code)) {
      if (!e.repeat) ctrl = setTimeout(before, 12);
      return;
    }
    if (e.code === 'AltRight' && ctrl) { clearTimeout(ctrl); ctrl = 0; }
    before();
    if (same()) return key(e.code, true);
    // It is only needed for the letters, and those have come through as they are.
    if (e.code === 'AltRight' && e.key === 'AltGraph') return;
    key(e.code, true, e.keyCode);
  }
  /* Ctrl with V, C or X is about the clipboards as well. What it means over there is decided by the letter, not by the place of the key. */
  const CLIPS = { 86: 'paste', 67: 'copy', 88: 'copy' };
  function shortcut(e) {
    const what = e.ctrlKey && !e.altKey && !e.metaKey && CLIPS[e.keyCode];
    if (!what || e.repeat) return;
    before();
    clips[what]();
  }
  /* What the browser has to put together itself: it ends up in the field. */
  function forField(e) {
    if (e.isComposing || e.keyCode === 229 || !e.code) return true;      // an input method, or somebody who types without a keyboard, such as a phone that controls this PC
    if (same() || !letter(e)) return false;
    if (e.code === 'Space') return dead;
    return !/^Numpad/.test(e.code) || e.code === 'NumpadDecimal';
  }
  addEventListener('keydown', e => {
    if (!says.open() || OWN.test(e.key) || OWN.test(e.code)) return;
    if (!at()) return bar.key(e);
    done = !forField(e);
    if (!done) { before(); dead = e.key === 'Dead'; return; }
    e.preventDefault();
    dead = false;
    if (LOCKS.includes(e.code)) return lock(e);
    if (order.waits && e.code === 'Escape') return clips.stop();
    if (order.waits && e.repeat) return;
    if (e.code === 'Escape' && !e.ctrlKey && !e.altKey && !e.shiftKey && !e.metaKey) return hold(e);
    if (!whole && (/^Meta/.test(e.code) || e.metaKey)) return;           // Windows itself has already taken it
    shortcut(e);
    pressed(e);
  }, true);
  addEventListener('keyup', e => {
    if (OWN.test(e.key) || OWN.test(e.code)) return;
    if (LOCKS.includes(e.code) && says.open()) lock(e);
    if (e.code === 'Escape' && esc) { clearTimeout(esc); esc = 0; before(); tap('Escape'); }
    if (e.code === 'ControlLeft') before();
    // Of Alt and the space bar only the end gets here.
    if (e.code === 'Space' && e.altKey && down.has('AltLeft') && !down.has(e.code)) tap(e.code);
    if (at()) e.preventDefault();
    done = false;
    key(e.code, false);
  }, true);
  /* Esc goes over when it comes up again. Held for a moment it leads away from the other PC: out of the whole screen, or up to the bar. */
  function hold(e) {
    if (e.repeat || esc) return;
    esc = setTimeout(() => { esc = 0; bar.out(); }, HOLD);
  }

  /* ---- the field ----
     An accent and a letter that do not go together are two letters, and only the first can be kept from the field. */
  function take() {
    const s = field.value;
    field.value = '';
    dead = false;
    if (says.open() && !done) text(s);
  }
  field.addEventListener('input', e => { if (!e.isComposing) take(); });
  field.addEventListener('compositionend', take);
  for (const k of ['paste', 'copy', 'cut', 'drop']) field.addEventListener(k, e => e.preventDefault());

  /* ---- letting go ---- */
  function free() {
    clearTimeout(esc);
    clearTimeout(ctrl);
    esc = ctrl = 0;
    dead = false;
    field.value = '';
    if (down.size) { down.clear(); order.put('K'); }
    mouse.free();
  }
  const at = () => document.activeElement === field;
  addEventListener('blur', free);
  on.keyboard = v => { theirs = v.v; };
  return {
    free, before, tap,
    focus() { field.focus({ preventScroll: true }); },
    get here() { return at() && document.hasFocus(); },
    mine(v) { mine = v; },
    /* There is a new connection: nothing is held over there, and nothing is known of its keyboard. */
    begin() { down.clear(); locks = theirs = ''; order.begin(); clips.begin(); ask({ t: 'keyboard' }); },
    whole(v) { whole = v; },
    /* A few keys at once, for those that never come here. */
    chord(...codes) {
      codes.forEach(c => key(c, true));
      codes.reverse().forEach(c => key(c, false));
    },
  };
})();
