/* ---- files that are dropped on a window ----
   A page never learns where they are, so it hands them on unseen to the program around it. */
(() => {
  const out = window.chrome && chrome.webview;
  if (!out || !out.postMessageWithAdditionalObjects) return;
  let k = 0;
  const some = e => [...e.dataTransfer.types].includes('Files');
  function over(on) {
    $('dropz').hidden = !on;
    clearTimeout(k);
    if (on) k = setTimeout(over, 500, false);
  }
  addEventListener('dragover', e => { if (!some(e)) return; e.preventDefault(); e.dataTransfer.dropEffect = 'copy'; over(true); });
  addEventListener('drop', e => {
    if (!some(e)) return;
    e.preventDefault();
    over(false);
    if (e.dataTransfer.files.length) out.postMessageWithAdditionalObjects('files', e.dataTransfer.files);
  });
})();
