/* ---- the clipboard of this PC ----
   The program looks into it and fills it, so no browser has to ask anybody. It has a number that goes up with everything that is copied. */
const ownClip = {
  number: () => program.fetch('/own/clip', { look: 1 }).then(ownClip.numberIn),
  numberIn: r => +r.headers.get('number'),
  /* What is in it and which number that has. What is marked as a secret only comes out for somebody who is sure. */
  async read(sure) {
    const r = await program.fetch('/own/clip', sure ? { sure: 1 } : {});
    return { n: ownClip.numberIn(r), ...clipping(await r.arrayBuffer()) };
  },
  /* Promises the number that it has then. If it no longer has the one that it `was`, somebody has copied something else, and that stays. */
  async write(v, secret, was) {
    const more = { k: v.k, was, ...(secret && { secret: 1 }) };
    return (await (await program.fetch('/own/clip', more, { method: 'POST', body: clipped(v) })).json()).n;
  },
};
