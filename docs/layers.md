# Layers

Which part knows what. The point of the borders: a new way to the PC, a phone app, a player or a theme is an addition, not a rewrite.

```
        whoever controls a PC                                the PC that is controlled
  themes      web/themes/*/                            themes      web/themes/*/  (src/themes.rs)
  screens     on a phone: pad, typing, player,         actions     media, stream, power, clip, files,
              screen, menu, boards, phone (.js)                    touch, keys, boards, devices, events, desk
              on a PC: web/remote/
  core        web/core/: link, mirror, sound, board,   conversation  session.rs, asks.rs
              far, call, code, seal, known, retry
  ─────────────────────────────── docs/protocol.md ───────────────────────────────
  way         way.js  (at home)                        way         local/   (at home)
              core/far.js  (from afar, and                         remote/  (from afar, and
              between two PCs)                                     between two PCs)
  platform    host, store, line, scan (.js)            Windows     win/  (mock/ in the tests)
```

A PC can be either of the two. It is the same program on both sides, but the two halves know nothing of each other: what controls another PC is a page in a window of ours, and to the other PC it is what a phone is.

## The core

`web/core/` is what everybody uses who controls a PC, whatever kind of device that is and whatever its screens look like: finding the PC, pairing, sealing, the conversation, unpacking and drawing the picture.
It does not know where it runs. Nothing in it asks which platform this is; what is different somewhere is brought in from outside, in four small parts:

| Part | What it does | In a page on a phone | In the little page | In our own windows on a PC |
| --- | --- | --- | --- | --- |
| `host` | what only this platform can do: the whole screen, the clipboard, a tick under the finger, being seen or not | `web/host.js` | `door/browser.js` | `web/own/program.js` |
| `store` | settings, the PCs that this device knows, their keys | `web/store.js` | `door/browser.js` | the program (`mates` in the same file) |
| `line` | carries the letters to the introduction service | not needed, the little page has connected already | `door/browser.js` | the program (`src/remote/line.rs`) |
| camera | reads the QR code of a PC | `web/scan.js` | the same | not needed |

What somebody sees of it is the business of the screens: they bring `view` ([link.js](../web/core/link.js) says what has to be in it).

- **`link.js`** knows whether there is a connection, tries again, and hands messages to whoever has asked for them (`on.name = …`).
- **`mirror.js`** takes in the live screen and draws it into canvases that somebody else has put somewhere.
- **`sound.js`** plays what the PC plays. So far only our own windows use it. **`clip.js`** knows what comes out of a clipboard.
- **`board.js`** keeps the remotes that the PC describes and turns a description into HTML, see [remotes.md](remotes.md). What a button does only the PC knows (`src/boards/`).
- **`far.js`** is a way to the PC (see `way.js` below) over the internet and in the same house, **`call.js`** one attempt at it: the letters, the connection, the requests in it. **`seal.js`** seals the letters.
- **`code.js`** gets an invitation out of the number and the password of a PC, or out of six digits. **`known.js`** is the list of PCs that this device knows, and reads invitations. **`retry.js`** says when the next attempt is due.

Whatever is different from one kind of device to another is said by the screens when they ask for something, never by the core. `view` for example can say that nobody pays for the pictures (`free`): the window on a PC does, a phone
does not.

## On the phone

- **`host.js`** and the few lines of **`store.js`** are the only files that ask the browser for anything special: where the page stands and what the link carried, keeping things, the tick under
  the finger, staying awake, the clipboard, choosing files, the home screen, the full screen, faults. An app that shows the same page brings its own version of these two. The camera is the one exception, see `scan.js`.
- **`way.js`** is the way to the PC: pairing, keys, the connection, requests. What a way has to offer stands at the top of that file, about a dozen functions. The page that is loaded from the internet
  brings another one along as `window.WAY` (`web/core/far.js`). No other file knows how a way works. One flag (`way.home`) says whether it only leads through the home network: the screens need it to say what
  can be done when the PC does not answer, and themes that are not worn are only fetched in advance where that costs nobody anything.
- **`state.js`** holds the settings of this phone and shows what the core says of the connection.
- **`off.js`**, with `off.html` and `off.css`, is the screen while there is no connection: what is the matter, what can be done, the PCs this phone knows, the number and the password. It stands twice, in the page from the PC and in the little page on the internet (`door/`), which is there
  before any PC has answered. Whoever uses it tells it in `off.at` what can be done from there. What a phone knows of its PCs is kept in `door/` alone.
- **`scan.js`** reads the QR code of a PC for that screen, with the camera or from a photo, and hands over the invitation in it. It stands in both pages as well. **`qr.js`** is the only part of the pages that others have written: it finds the
  code in a picture. How it was made stands at its top.
- **The screens** send messages and listen for them (`on`, `after`). They know neither addresses nor keys.
- **Themes** are folders: colours, letters, scenery, drawings, the look of the window on the PC and the name in every language. `src/themes.rs` finds them when it is built. What a theme leaves out is taken
  from Milk. A theme may restyle what is there, and it may bring a layout of its own, which puts the page's own elements somewhere else; what they do stays the business of the screens. Neither can add
  functions. See the head of `web/theme.js` and [web/themes/README.md](../web/themes/README.md).

The page is put together into one file by `src/pages.rs`. It needs nothing else, so it can just as well be shown from inside an app: `tests/test_protocol.py` opens it from a file, with either way.
`tests/test_code.py` watches over these borders.

## In a window on the PC

The program shows its windows as pages, too. They lie in three folders, and only this program can open them: the address is on this PC alone (127.0.0.1), and a word in it is new with every start.

- **`web/own/`** is what they have in common: `program.js` speaks to the program and brings `host`, `line` and the paired PCs (`mates`). `clip.js` is the clipboard of this PC, `carry.js` takes files to another PC and
  back, and `drop.js` hands on what is dropped on a window. `unseen.js` is a page for nothing but files, that nobody sees.
- **`web/window/`** is the main window: the devices (`devices.js`), adding one (`add.js`), files (`files.js`), settings (`settings.js`), and what is asked and answered at the top (`window.js`). It uses the core for the six digits and to see
  whether a PC is there.
- **`web/remote/`** is the window with the screen of another PC, one for each. Its screens are built on the core as those of a phone are:
  - `stage.js` puts the picture there: as large as the window allows, asked for with as many points as the window has, and which monitor.
  - `pointer.js` draws the pointer of the other PC, `mouse.js` says what the mouse does, `keys.js` what the keyboard does. They only ever send; what they did is seen in the picture. `order.js` sees to it that nothing gets
    ahead when something else has to be over there first, and `clips.js` is what has to: the clipboard.
  - `says.js` is the one word in the middle when there is no picture, and `bar.js` the bar at the top.
  - `remote.js` puts them together and speaks to the program: what is remembered, what is in the list, when the window appears and goes.

## On the PC

- **`link.rs`** says what a way to a phone is: something to speak into (`Out`), something to listen to (`In`), and which road it is.
- **`local/`** is the web server for the home network: WebSocket, HTTP, the greeting with keys (`greet.rs`), the name in the network (`mdns.rs`). It answers private addresses only. What only our own windows may ask for
  stands in `own.rs`.
- **`remote/`** is the way by the page on the internet, at home and away, see [remote.md](remote.md). Between two PCs it is the only one: `pairing.rs` is how they become each other's, and `line.rs` carries the letters of our own windows, at home
  straight to the other PC.
- **`session.rs`** is one connected phone. The same code turns its messages into actions, whichever way they came. **`asks.rs`** does the same for requests: files, clipboard, pictures.
- **`mates.rs`** is what is known of a paired PC besides: how this one gets there, and how its window was. It is kept in a file of its own (`pcs.json`). **`desk.rs`** decides which PC controls which: one at a time, and never in both directions.
- **`send.rs`** is what was chosen here for a device, **`files.rs`** what has come from one. **`carry.rs`** finds a way for files to another PC: a window that is open, or a page that nobody sees.
- **`devices.rs`** is the list of phones and PCs that may come here, and their keys, **`nets.rs`** the list of networks and whether they are trusted, **`config.rs`** the settings file.
- **`media.rs`** decides which player counts, **`stream.rs`** what of the screen goes to which phone (`tiles.rs` what has changed, `jpeg.rs` and `cpu.rs` how it is packed, `thrift.rs` how much of it
  a phone gets that is not at home), **`hear.rs`** what goes to the loudspeaker.
- **`win/`** is everything that speaks to Windows, **`win/players/`** one file for each player ([players.md](players.md)). `win/web.rs` opens a page in a window, `win/ui.rs` holds the main one, `win/far.rs` those with the screens of other PCs,
  `win/unseen.rs` the pages that nobody sees, `win/sign.rs` the small sign that says who controls this PC, `win/letters.rs` the letters of the theme for it. **`mock/`** offers the same functions to the tests on Linux: a pretend PC.
  Nothing outside these two folders calls Windows.
- **`log.rs`** writes down why something did not work, without anything that belongs to a person.

The cookie, the icons and the pictures of the setup are drawn by the scripts in `design/`; what they make lies in `assets/`, `setup/` and `web/icons.svg`.

## On the internet

- **`door/`** is the little page that phones open. It finds the way to the PC and then puts the page from the PC in its own place, so the two may be of different versions.
- **`signal/`** is the introduction service. It passes on sealed letters, gives every PC its number, and knows nothing else.

Both addresses stand in `remote.json` and nowhere else. If one of them is missing there, only the address in the home network is left, and nothing on any screen speaks of more.

## Moving the little page to another address

1. Put the page at the new address (`python3 door/build.py FOLDER`), with the new `door` in `remote.json`, and add its origin to `DOORS` in `signal/wrangler.toml`.
2. Build the page once more for the old address with `--moved https://new.address/`. Whoever opens it there, an old icon for example, is let through to the PC once, gets an invitation for the new address
   and is sent there. Nobody has to pair anew.
3. Keep the old address for as long as old icons may exist.
