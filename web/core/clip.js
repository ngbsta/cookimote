/* ---- what comes out of a clipboard, and goes into one ----
   In front stands a letter that says what it is, see "Requests" in docs/protocol.md. */
function clipping(bytes) {
  const all = new Uint8Array(bytes), k = String.fromCharCode(all[0]), rest = all.subarray(1), text = () => new TextDecoder().decode(rest);
  switch (k) {
    case 't': return { k, text: text() };
    case 'i': return { k, picture: new Blob([rest], { type: 'image/png' }) };
    case 'b': return { k, size: +text() };
    case 'f': return { k, id: text() };
    default: return { k };
  }
}
const clipped = v => v.picture || new Blob([v.text]);
