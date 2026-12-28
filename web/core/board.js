/* ---- remotes: buttons for one purpose, giving a talk for example ----
   In the code a remote is a board, because "remote" is already the way from afar.
   Which there are, what stands on each and where its buttons go, all of that says the PC, in the language of this device. Here it becomes HTML, out of a few kinds of rows,
   and the PC hears which button was pressed. What that does it knows alone: a new remote there needs nothing new here.
   A description is nothing but data. Every word in it is escaped, and whatever is not known here is left out.
   What somebody sees of it besides is the business of the screens. They bring
     view.boards()       the list has changed, or what fits the program that is in front on the PC
     view.items(l)       these have come to the end of its list
     view.board()        the open one has changed, or there is none any more
     view.part(name)     HTML for something that this device has itself: the box for text, the clipboards */
const boards = {
  list: [],         // { id, text, icon, group }, in the order of the menu
  fits: null,       // { id, name }: the remote for what is in front, and what that is
  id: '',           // the open one
  said: null,       // and its description, once the PC has given it
  chosen: '',       // the program that somebody wants for it, where several are open
  item: '',         // what of a list is open
  seen: false,      // somebody looks at it
  menu: false,      // somebody looks at the menu

  /* What the PC has to know. After every connection, because it forgets with the old one. */
  begin(lang) {
    ask({ t: 'boards', lang });
    boards.tell();
    if (boards.menu) ask({ t: 'menu', v: true });
  },
  tell() {
    ask({ t: 'board', id: boards.seen ? boards.id : '', to: boards.chosen });
  },
  open(id) {
    if (boards.id !== id) {
      boards.said = null;
      boards.chosen = boards.item = '';
    }
    boards.id = id;
    boards.tell();
    view.board();
  },
  /* Another of the programs that are open. */
  choose(name) {
    boards.chosen = name;
    boards.tell();
  },
  /* The PC only looks at its windows while somebody looks here. */
  see(is) {
    if (boards.seen === is) return;
    boards.seen = is;
    if (boards.id) boards.tell();
  },
  seeMenu(is) {
    if (boards.menu === is) return;
    boards.menu = is;
    boards.fits = null;
    ask({ t: 'menu', v: is });
  },
  find: id => boards.list.find(b => b.id === id),
  /* What the PC hears when a button is pressed, or when something has been typed into a field. */
  letter: (button, typed) => `B${boards.id},${button}` + (typed === undefined ? '' : ',' + typed),
};
on.boards = v => {
  boards.list = v.l;
  view.boards();
};
/* A long list comes in pieces, the next one when somebody is near the end of what is here. `all`: how many there are, `of`: which list. */
const longList = v => v && v.rows.find(r => r.row === 'list' && r.all);
boards.more = () => {
  const l = longList(boards.said);
  if (l && l.items.length < l.all) act(boards.letter('more', `${l.of}.${l.items.length}`));
};
on.items = v => {
  const l = v.id === boards.id && longList(boards.said);
  if (!l || l.of !== v.of || l.items.length !== v.from) return;
  l.items = l.items.concat(v.items);
  view.items(v.items);
};
on.fits = v => {
  boards.fits = v.id ? v : null;
  view.boards();
};
on.board = v => {
  if (v.id !== boards.id) return;
  // What has come of a long list already stays: it is the same one.
  const was = longList(boards.said), is = longList(v);
  if (was && is && was.of === is.of && was.items.length > is.items.length) is.items = was.items;
  boards.said = v;
  view.board();
};

/* ---- what a row looks like ----
   What changes all the time, as how busy the PC is, does not make the page anew: it stands in elements of its own (data-l), and only what is in them is written again. */
let lively = [];
const live_ = text => {
  lively.push(String(text));
  return `<span data-l="${lively.length - 1}"></span>`;
};
const LOOKS = ['strong', 'main', 'bad'];
const buttonHtml = b => {
  const kinds = ['b-key', b.on ? 'main' : LOOKS.includes(b.look) ? b.look : '', b.icon ? 'pic' : '', b.large ? 'large' : ''].filter(Boolean).join(' ');
  const more = [
    b.span ? ` style="--span:${+b.span}"` : '',
    b.on === undefined ? '' : ` aria-pressed="${!!b.on}"`,
    b.v === undefined ? '' : ` data-v="${esc(b.v)}"`,
    b.points ? ' data-points' : '',
  ].join('');
  return `<button class="${kinds}" data-b="${esc(b.id)}"${more}>${b.icon ? icon(esc(b.icon), 23) : ''}<span>${esc(b.text)}</span></button>`;
};
const ringHtml = b => {
  const kind = b.look === 'main' ? ' main' : '', face = b.icon ? icon(esc(b.icon), 34) : esc(b.text);
  return `<button class="b-key${kind}" data-b="${esc(b.id)}" aria-label="${esc(b.text)}">${face}</button>`;
};
const meterHtml = m => `<div class="b-meter" data-m="${lively.length}"><small>${esc(m.text)}</small><b>${live_(pct(m.v))}</b><i></i></div>`;
/* A field says itself what belongs into it. */
const named = s => `placeholder="${esc(s)}" aria-label="${esc(s)}"`;
const SEARCH = 'type="search" autocomplete="off" autocorrect="off" spellcheck="false"';
const ROWS = {
  keys: r => `<div class="b-keys${r.fill ? ' fill' : ''}" style="--n:${+r.wide || 3}" data-n="${+r.wide || 3}">${r.buttons.map(buttonHtml).join('')}</div>`,
  /* Four directions and what is in the middle, for a thumb that does not look. */
  ring: r => `<div class="b-ring${r.fill ? ' fill' : ''}"><div>${r.buttons.map(ringHtml).join('')}</div></div>`,
  /* Something with a name, and with what can be done with it once it is open. A picture comes when it can be seen (data-pic). */
  list: r => `<div class="b-list" data-none="${esc(r.none || '')}">${r.items.map(itemHtml).join('') || `<p class="b-text">${esc(r.none || '')}</p>`}</div>`,
  search: r => `<label class="b-field">${icon('find', 20)}<input data-find ${named(r.text)} ${SEARCH}></label>`,
  meters: r => `<div class="b-meters">${r.items.map(meterHtml).join('')}</div>`,
  slider: r => `<div class="b-slide">${icon(esc(r.icon), 24)}<div class="sl" data-s="${esc(r.id)}" data-v="${+r.v}" aria-label="${esc(r.text)}"></div><b>${pct(+r.v)}</b></div>`,
  /* What the slide is, and what to say about it. With nothing to say it only takes the room. While the laser is on a finger here moves the dot. */
  note: r => `<div class="b-note fill">${r.title ? `<b>${esc(r.title)}</b>` : ''}${r.text ? `<p>${esc(r.text)}</p>` : ''}</div>`,
  title: r => `<h3 class="b-title">${esc(r.text)}</h3>`,
  text: r => `<p class="b-text">${live_(r.text)}</p>`,
  gap: () => '<div class="fill"></div>',
  field: r => {
    const b = r.buttons[0];
    return `<label class="b-field">${icon(esc(b.icon), 20)}<input data-f="${esc(b.id)}" ${named(r.text)} ${FIELD}></label>`;
  },
  part: r => view.part(r.text),
};
/* The open one of a list shows its buttons below it. One with several windows shows them for each. */
const itemHtml = x => {
  const open = x.more && boards.item === x.v;
  const face = x.pic ? `<i class="th" data-pic="${esc(x.pic)}"></i>` : `<i class="th">${x.icon ? icon(esc(x.icon), 23) : esc(x.letter || '')}</i>`;
  const says = `<span><b>${esc(x.text)}</b>${x.small ? `<small>${live_(x.small)}</small>` : ''}</span>`;
  const kind = `class="b-item${x.bad ? ' bad' : ''}" data-b="${esc(x.id || '')}" data-v="${esc(x.v)}"${x.more ? ` aria-expanded="${open}"` : ''}`;
  const head = `<button ${kind}>${face}${says}${x.go ? icon('right', 18) : ''}</button>`;
  return head + (open ? `<div class="b-more">${x.more.map(moreHtml).join('')}</div>` : '');
};
/* One window of a program, and its buttons. */
const moreHtml = w => {
  const name = w.text ? `<p class="b-win">${esc(w.text)}</p>` : '';
  const small = w.small ? `<p class="b-text">${esc(w.small)}</p>` : '';
  return `${name}${small}<div class="b-keys" style="--n:3">${w.buttons.map(b => buttonHtml({ ...b, v: w.v })).join('')}</div>`;
};
/* What is typed here is an address or a search, never a sentence. */
const FIELD = 'type="text" inputmode="url" enterkeyhint="go" autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false"';
const boardHtml = said => {
  lively = [];
  return said.rows.map(r => ROWS[r.row] ? ROWS[r.row](r) : '').join('');
};
