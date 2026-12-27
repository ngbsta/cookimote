/* ---- remotes: buttons for one purpose, giving a talk for example ----
   In the code a remote is a board, because "remote" is already the way from afar.
   Which there are, what stands on each and where its buttons go, all of that says the PC, in the language of this device. Here it becomes HTML, out of a few kinds of rows,
   and the PC hears which button was pressed. What that does it knows alone: a new remote there needs nothing new here.
   A description is nothing but data. Every word in it is escaped, and whatever is not known here is left out.
   What somebody sees of it besides is the business of the screens. They bring
     view.boards()       the list has changed, or what fits the program that is in front on the PC
     view.board()        the open one has changed, or there is none any more
     view.part(name)     HTML for something that this device has itself: the box for text, the clipboards */
const boards = {
  list: [],         // { id, text, icon, group }, in the order of the menu
  fits: null,       // { id, name }: the remote for what is in front, and what that is
  id: '',           // the open one
  said: null,       // and its description, once the PC has given it
  chosen: '',       // the program that somebody wants for it, where several are open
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
      boards.chosen = '';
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
on.fits = v => {
  boards.fits = v.id ? v : null;
  view.boards();
};
on.board = v => {
  if (v.id !== boards.id) return;
  boards.said = v;
  view.board();
};

/* ---- what a row looks like ---- */
const LOOKS = ['strong', 'main', 'bad'];
const buttonHtml = b => {
  const kinds = ['b-key', LOOKS.includes(b.look) ? b.look : '', b.icon ? 'pic' : ''].filter(Boolean).join(' ');
  return `<button class="${kinds}" data-b="${esc(b.id)}"${b.span ? ` style="--span:${+b.span}"` : ''}>${b.icon ? icon(esc(b.icon), 23) : ''}<span>${esc(b.text)}</span></button>`;
};
const ROWS = {
  keys: r => `<div class="b-keys${r.fill ? ' fill' : ''}" style="--n:${+r.wide || 3}" data-n="${+r.wide || 3}">${r.buttons.map(buttonHtml).join('')}</div>`,
  title: r => `<h3 class="b-title">${esc(r.text)}</h3>`,
  text: r => `<p class="b-text">${esc(r.text)}</p>`,
  gap: () => '<div class="fill"></div>',
  field: r => {
    const b = r.buttons[0];
    return `<label class="b-field">${icon(esc(b.icon), 20)}<input data-f="${esc(b.id)}" placeholder="${esc(r.text)}" aria-label="${esc(r.text)}" ${FIELD}></label>`;
  },
  part: r => view.part(r.text),
};
/* What is typed here is an address or a search, never a sentence. */
const FIELD = 'type="text" inputmode="url" enterkeyhint="go" autocomplete="off" autocorrect="off" autocapitalize="off" spellcheck="false"';
const boardHtml = said => said.rows.map(r => ROWS[r.row] ? ROWS[r.row](r) : '').join('');
