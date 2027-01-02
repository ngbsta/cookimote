# Notes on 3.3 (this file never goes into a release)

The order of work and every rule stand in the instructions of 26 December 2026 (a file that is not in the repository). The design is a page that is not in the repository either.
How the tests are run, and what GitHub's machines are like: `git show origin/work-3.2:NOTES-3.2.md`.

**Hand-over, 2 January 2027.** The work moves from the chat in which 3.3 was written to a new session of Claude Code. Whatever this file calls "the prompt", "the chat", "his instructions" or "design v1 / v2" is in a package that the owner gives to the new session, never in the repository: `talimatlar/1` the prompt of 26 December (18 parts), `2` design v1,
`3` design v2, `4` everything he wrote later, `5` the rules that never change. The tools named here (`fast.sh`, `many.sh`, `words.py` ...) are in its folder `araclar`, set up by `kur.sh`. "Devam" now means his second prompt to that session. The old chat does not write to this branch any more.
State: `v3.3` holds build 38, whose program is the same as here; since then only this file has changed. Builds 30 to 38 were made with [quick], without tests. The introduction service is online in its new form.

## The owner's first prompt to the new session (2 January 2027): faults and wishes

Order: 1 faults (medium), 2 gamepad (high), 3 small things (medium), 4 picture from PC to PC (high), 5 main window (high, three drafts and then stop). After that a pre-release, a short report, and wait for the second prompt. Not in 3.3: the Mac, the tutorial.

**This machine.** `kur.sh` could not get its browser (cdn.playwright.dev is closed here). With the owner's yes Playwright is 1.63.0, which knows the Chromium that is there. `ip` needs `apt-get update` first. The Windows check needs `rustup component add rust-src`.

### 1. Faults
- **Do devices get lost when it is installed over itself? Not in any trial.** Real Windows, real setup (`updating.py`, run 53358651121): 3.1.0 to this, this over itself, and back: both phones stayed and nobody was asked. So the cause of his two `0 devices` is **not proven**. Reading found three ways in which it could happen, all closed now: the setup wrote
  a new settings file with nothing but the language if it could not read the old one at that moment; a key that Windows did not open at that moment was thrown away for good; one that Windows did not cover was written down empty. Now it is tried again for 2 s, then a copy stays beside it (`settings.kept.json`) and the log has a line `settings`. If it ever happens again, that line says why.
- **Player: the page by its name.** `src/sites.rs`: YouTube, Netflix, Prime Video, Hulu, HBO Max, Disney+, Twitch, Crunchyroll. The page stays known while another tab lies over it, but then none of its keys is offered. YouTube has speed, theater mode and miniplayer as buttons. HBO Max says in its help that it has no keys, so none are offered. Of Disney+, Twitch and
  Crunchyroll no list of keys by their makers was found: C and F as before. Speed is the sign `<` or `>` by the key that writes it in the layout of that window (`input::sign`). **Not tried with a real page.** Pages cannot be opened from here; what the help pages say was read in search results.
- **Slides: back and on before the show as well** (PowerPoint, LibreOffice; not Google Slides, where the arrows would move what is selected). PowerPoint itself is asked whether a show runs, so the view for the speaker and a show in a window count too. **Not tried with a real PowerPoint.**
- **Browsers and the Xbox pad: nothing is wrong with the pad.** Windows 11 (ARM runner), ViGEmBus 1.22.0, `lab/browserpad.py`: with the browser really in front Chrome and Edge saw it 6 times out of 6, opened before or after the pad. With anything else in front (Windows' search, the question for a Microsoft account) they never saw it, while XInput did. They also wait for the first
  button. To do in 2: say that in the settings of the pad.
- ViGEmBus_1.22.0_x64_x86_arm64.exe: 6,278,576 bytes, SHA-256 89220A7865076B342892F98865F3499FB7C4CFD673159E89D352C360FD014C6A, signed by Nefarius Software Solutions e.U. (valid, with a time stamp), `/quiet /norestart` gives 0. On Windows Server it installs but no pad starts (800701e3), on Server 2022 it gives 1603: to be tried on windows-11-arm only.
- **ResizeObserver** in the log of iPhones: two observers in `web/menu.js` changed sizes at once; they wait for the next picture now. Not seen on a real iPhone yet.
- Tests run: cargo 93, computer (slides, sites), code, language 263, player 93, menu 120.

## Where it stands

| Step | |
| --- | --- |
| Before | done: branch, the two commits of work-3.2, access to the repository. 3.2.1 is the latest release, main is at 57a3f4d |
| 1 Core, proof for iOS and Android, notifications, three trials, plan | done. Both empty apps work |
| 2 Main window, pairing, list | done and tried (`test_pairing.py`, `test_window.py` in all languages, themes and sizes, `test_settings.py`) |
| 3 Window with the remote screen | done and tried (`test_session.py`, `test_far.py`, `tests/windows/far.py`) |
| 4 Mouse and keyboard | done and tried (the same, and `tests/windows/there.py`) |
| 5 First pre-release | out as 3.3.0 (builds 27 and 28) from the branch `v3.3`: the tree of this branch without this file, one commit on top of main, and one more for every renewal. The owner tries it; he said on 27 December to go on to the end without waiting at the stops. main still needs his word |
| 6 Sound, clipboard, files | written and tried with two pretend PCs (`test_sound.py`, `test_share.py`), and on windows-latest without a loudspeaker (`tests/windows/far.py carry`). See "Sound, clipboard, files" |
| 7 Menu, remotes, gamepad, second pre-release | done and tried, but for the second pre-release (build 29), which comes with step 9 |
| 8 Texts of the phone, 16 languages | done and tried here; three runs on GitHub to look at, see the end of this file |
| 9 Security look, all tests, report | **half done, stopped on 28 December because of the quota.** Read "What is left" at the end of this file first |

## 3.2.1, measured once, to compare with at the end

| | |
| --- | --- |
| Setup, silent, on windows-latest | 242 s (most of it is not ours: it gets and installs WebView2 first) |
| In the tray: processor, memory | 0.03 % of one core, 3.8 MB of its own, 18.9 MB in use |
| With its window: processor, memory, web view | 0.08 %, 8.2 MB of its own, 35.9 MB in use; web view 0.26 %, 97 MB in 6 processes |
| Page of the phone, packed | 264 KB |
| Little page: door.js / packed page | 152,691 bytes / about 79 KB |
| Downloads | Setup 4.8 MB, Portable 3.8 MB |
| Live screen of a phone, scrolling text (`measure.py`, here) | 46.5 pictures a second, 48.5 ms. 3.3 on 27 December: 46.0 and 49.5 ms. A small movement: 56 and 27 to 40 ms; 3.3: 58 and 30 to 37 ms |

## The core

- 98f3f8d moves `door/seal.js`, `code.js` and `way.js` and nothing else: the page that `door/build.py` makes was the same, byte for byte.
- 1a13809 and 258c351 split: the state of the connection (`web/core/link.js`) from what the phone writes about it (`web/state.js`), the live picture (`mirror.js`) from fingers and zoom
  (`web/screen.js`), the known PCs (`known.js`) and the way (`far.js`) from `door/door.js`. A platform brings `host`, `store`, `line` and the camera (`web/scan.js`).
- `tests/test_code.py` watches the borders. Each was broken on purpose once, and the test failed each time: the page, a kind of device, a socket, words of the screens. It also finds every name
  that a page or a theme uses and nobody brings (`tests/names.js`): two such faults had slipped through the split.
- Pictures of 440 phone screens before and after: 74 differ, and 117 differ between two runs of 3.2.1 itself (clock, flames, pictures a second). Nothing that is not such a thing.

## Trials

### 1. Keyboard: works
WebView2 158 on windows-latest, keys pressed with SendInput. A page that has gone to the whole screen itself (`requestFullscreen`, the program makes its window borderless on
`ContainsFullScreenElementChanged`) and called `navigator.keyboard.lock()` gets every key, and the window in front stays:

| Key | In a window | On the whole screen, locked |
| --- | --- | --- |
| Alt+Tab, Win, Win+D, Alt+Esc, Ctrl+Esc, Win+R | this PC does it, the page sees only the first key | the page gets all of it, this PC does nothing |
| Esc, Ctrl+W, F5, F11, Ctrl+P, F10, Alt+F4, Alt alone | the page | the page |
| Alt+Space | the page gets Alt only | the page gets Alt, and of Space only that it was let go |
| Volume | the page (and Windows, unless it is stopped) | the same |
| Print Screen | this PC takes it | this PC takes it |

There is no question and no bubble that says how to leave. Holding Esc does not leave either, so that is ours to do. `lock()` in a window is accepted and changes nothing.

### 2. Connection from inside WebView2: works
`tests/windows/far.py` on windows-latest, through the real introduction service: two programs on one machine pair in 2.2 to 2.6 s (the letters go to Cloudflare and back; 1.6 s of it is finding each other), and from "Connect" to the
picture it takes 0.6 to 1.3 s, with a new window and a new web view in it. The page asks nobody for access to the network at home. WebRTC runs in the page, the program only carries the letters.

### 3. Speed of the picture
Every device that has looked for ten seconds or more leaves one line in the log once it stops (`src/tally.rs`): pictures a second while something moved and in the worst second, how long until a
picture was seen and how much of that went into making it, KB a second, the quality that was chosen and the one it really was, at home or from afar.

`tests/windows/speed.py` on windows-latest, both PCs on one machine with four processors and no graphics card, so everything is done twice there and by the processor:

| | Pictures a second (the page itself made) | KB a second | Processor of the PC that is watched, of the one that watches |
| --- | --- | --- | --- |
| Text that scrolls, 1080p | 5 (139) | 1834 | 110 %, 29 % of one core |
| Text that scrolls, 1440p | 4 (54) | 1424 | 153 %, 19 % |
| Film, 1080p | 9 (66) | 839 | 188 %, 30 % |
| Film, 1440p | 6 (44) | 401 | 198 %, 14 % |
| From a key to its letter in the picture | 40 ms, 95 of 100 within 44 ms | | |

A picture costs the processor about 0.2 s there, whatever is on it: what a graphics card does elsewhere (taking the screen off, making it smaller, turning it into the three planes of a JPEG) is done by
the processor. So this says little about a real PC. With the pretend PC on Linux the same way gives 46 pictures a second. The goal (30 a second, less than 80 ms, 1080p, at home) is to be judged by the
line in the log of a real one.

## Keys

`tests/windows/far.py typing` on windows-latest, real key presses. "There" is the other PC. Whatever stays here has let go over there of what had gone over before.

| Key | In a window | On the whole screen |
| --- | --- | --- |
| Alt+Tab, Alt+Esc | here (Alt goes over and is let go) | there |
| Win, Win+D, Ctrl+Esc, Ctrl+Shift+Esc | here | there |
| Esc, short | there | there |
| Esc, held for 0.6 s | to the bar | back to the window |
| Ctrl+W, Ctrl+P, Ctrl+R, F5, F10, F11, Alt, Alt+F4, Alt+Space, AltGr | there | there |
| Volume, players | here | here |
| Print Screen | here (Windows takes it) | here |

- The five layouts (Turkish Q and F, Czech, German, English), each with each: every key that writes something, with nothing, with Shift and with AltGr, and accents before a letter and before a space.
  Letter for letter the same. The same layout: the keys themselves go over; another one: text.
- Letters that a phone types into the controlling PC come without a key and go over as text, once.
- Something in between while keys and buttons are held (another window in front, the connection broken, the window closed): some hundred times in `test_session.py held`, nothing stayed pressed.
- Two monitors at 100, 150, 175 and 200 %, the window on either: a click lands on the point it was meant for (`tests/windows/far.py mons`).

## Two PCs, measured

- "Connect" to the first picture: 0.6 to 1.3 s on windows-latest, with a new window and a new web view in it. Pairing: 2.2 to 2.9 s, through the real service.
- The window closed: out of sight at once, its browser process gone; with the main window closed for a minute as well there is no browser process left.
- Calls to the introduction service: in one house 5 for a pairing and none for a connection, in two houses 7 and 1, and one for each new code. With the window open at most one a minute for each PC.

## An app of our own

`tests/phones/shells`: an empty Android app (Kotlin, WebViewAssetLoader) and an empty iPhone app (Swift, `ios/Shell.swift`, WKURLSchemeHandler). Both show the screens that the program gives to phones, unchanged, and bring
the four parts of a platform themselves (`app.js`). The app carries the letters to the introduction service and says of none where it comes from, so the service lets it in without being changed.

- Android: pairs, connects, touchpad, live screen, and knows the PC when it is opened again. `crypto.subtle`, WebRTC and the store work at `https://appassets.androidplatform.net`.
- iPhone (simulator, iOS 26): the same, at `cookimote://app`. WebKit locks the keys of a page with one of its own that it keeps in the keychain, so an app that is not signed for anybody cannot
  keep them: the page then says "no direct connection". With `keychain-access-groups` and "Sign to Run Locally" it works. Nobody was asked about the local network there; a real iPhone will ask once
  (`NSLocalNetworkUsageDescription`).

## Notifications
- The old kind (a balloon out of the icon beside the clock), tried with the code of 3.2.1 on windows-latest: a click on the one for a single file came and opened the folder, with nothing selected. For
  several files only one was ever seen, and a click on it led nowhere. The one about the shutdown did not stop it. After it had gone there was nothing left to click: this kind never gets into the
  notification centre.
- Now they are those of Windows itself (`src/win/toast.rs`): the name stands under `HKCU\Software\Classes\AppUserModelId\ngbsta.Cookimote`, the click comes to a COM class of our own. If the
  program does not run any more, Windows starts a short copy for it. If it runs with other rights than the desktop, the short copy passes the click on.
- Files that a device sends one after the other are one notification (`src/files.rs`, 1.2 s without a new one ends it). A click opens the folder with them selected and never the files.
- GitHub's machines are in their first hour after signing in, in which Windows shows no old notifications and "Do not disturb" is on: the test (`tests/windows/note.py`) presses the bell first.
  windows-latest: everything, on the screen and in the notification centre. Windows 11 for ARM: that machine shows nothing on its screen, so only the notification centre could be tried, and that works.

## Sound, clipboard, files

**Sound**, with two pretend PCs on one machine:

| | |
| --- | --- |
| From the loudspeaker of one PC to that of the other, at home | 73 to 87 ms (the goal was 150) |
| From afar, packed (AAC, Windows' own) | 16 KB a second; at home, as it is, 192 |
| There and back for a key, without and with sound | 4.1 ms both; 60 pictures a second both |
| Nothing plays, or nobody wants to hear it | not a byte |

A Windows without its packer (the N editions) sends none from afar and the options of the window say why; in one house it needs none. The sound never waits: what cannot go at once is thrown away, and the
loudspeaker here starts later if there were gaps.

**Clipboard.** Ctrl+V, Ctrl+C and Ctrl+X only, and the clipboard is looked at then and at no other time; when the window comes to the front only its number is, to know which of the two is newer. Whoever has copied
something over there with the mouse gets that with Ctrl+V, not what lay here before. While something large goes over, keys and clicks wait in their order; Esc gives up. From afar with 12 Mbit/s a picture of 5 MB takes 4 s.
Files on the clipboard over there stay there (they are mostly meant for another folder there).

**Files.** With the window that is open in either direction, or without any: then a page that nobody sees makes the connection, and the other PC counts as nothing but a place for files (no sign, nobody's place is taken).
If that PC is off, it is tried again after 1, 2, 5, 10 and then every 15 minutes, and in the same house within 20 seconds after it is back. A file goes on where it was when the connection breaks or changes.

| | |
| --- | --- |
| Keys there and back while a large file goes, at home | 4.1 ms without, 5.8 with one going there, 4.1 with one coming; the file 35 MB a second, pictures 60 a second |
| From afar, 40 Mbit/s, 20 ms | 25 ms without, 33 with one in either direction; the file 4.3 and 4.1 MB a second, pictures 60 a second |
| 5 GB there (`test_share.py huge`) | 171 s, byte for byte; memory of the two programs 41 and 22 MB before and after, of the browser 1225 and 1254 |

Two faults only showed with 5 GB: a browser keeps every Blob a page makes until it tidies up, and stops at 2 GB; and it keeps everything that went out with a request until the answer has been read to its end.

## Plan

**The way.** A PC that controls another one is to it what a phone is: it calls with `web/core/`, brings screens of its own and says so in its letters (`talk`), and besides `mate: 1`, the number of
the conversation between PCs. Whoever does not say that is older than 3.3. Nothing of the protocol is written a second time in Rust.

**Files**
- `web/window/`: the main window (three tabs, adding a device). `web/remote/`: the remote screen (bar, mouse, keyboard). `web/own/`: what both have in common with their program: the line and
  the store of known PCs.
- `src/mates.rs`: the paired PCs, both directions in one record, in `pcs.json` beside the settings: our pair of keys (locked by Windows), its public key, hub and slot, its addresses at home,
  how it comes to us, how its window was last. In memory a PC stands in the same list as the phones, so names, letters and taking it off are one piece of code.
- `src/remote/line.rs`: the line. The page speaks to its own program (127.0.0.1 with the token, like `/pcws`), and that to the PC's web server at home, or to the introduction service. The same file
  takes letters in from the home network, inside today's web server: at most 12 on a line, 16,000 characters each, few lines at once, no answer to what does not open, shut on a strange network.
- `src/remote/pairing.rs`: the conversation in which two PCs become each other's. `src/desk.rs`: who controls whom, decided in one place by the PC that is to be controlled.
- `src/win/far.rs`: the windows with a remote screen. `src/win/badge.rs`: the small sign on the PC that is controlled.

**New messages**
- In the sealed answer to the six digits, in `join`, `offer` and `ok`: `mate: 1`.
- In the first conversation of two PCs: `mate` with name, public key, hub, slot, addresses; whether this side is sure that both are in one house; `yes`; `keep`; `kept`. The one whose code was typed
  writes last. What is left over when it breaks in between answers "gone" for 90 days, and the other side then takes it off.
- Letters: `gone` (taken off the list, right now) and `look` (a question that is answered with `here` or `gone`).
- Answers to an offer: `no: busy` with who controls it, `no: managing`, `no: same` (both at the same moment: the smaller hub wins). An offer with `take: true` takes over.
- `view` with `rate: 0`: no limit but the network. New ones for keys that are held (`K`), for back and forward, for the keyboard layout.

**Risks**
- WebView2 may slow the timers of a page that nobody sees while it connects. To be measured.
- The free service: a code that is always there costs calls. Only while it can be seen, and not for longer than 15 minutes without a touch.
- Two PCs of one release may be of two builds: `mate` counts up whenever the conversation changes.

## Decided on the way, for the report

- The first pairing needs the internet and says so: the six digits are exchanged in rooms of the introduction service. If the codes of both PCs begin with the same two digits (1 in 100), the first one moves on to another.
- Only clicks and keys count for the 15 minutes after which the code is no longer renewed. A window that is completely covered counts as not seen and shows no code.
- The quality is "Sharp" at first and remembered for each PC. The pointer is never smaller than usual; one larger than 32 pixels is drawn in the page. It is there without a mouse as well.
- Up to twelve PCs in one house have a numbered name, then each gets one of its own.
- Volume, players and Print Screen stay on the PC one sits at. Esc goes over when it is let go, because holding it leads to the bar.
- What the page of the program asks the web view for is answered by the program: what it needs yes, everything else no. No question ever comes up.
- The sign writes in the letters of its theme (`fonts/sign.ttf`, made by `design/make_letters.py`), like the pages: Windows cannot read those of the pages. A name in other letters than Latin ones is written in those of the PC.
- The phone's list of devices shows what each of them is in every theme. In 3.2 the pictures were there and could only be seen in Plain.
- "Copy link" is only in the menu of the icon beside the clock.

## Tried with the first pre-release

- `test_remote.py` with the little page as it is online today (`COOKIMOTE_DOOR` = the folder `door` of main): 438 good, 0 bad.
- check-window at 373b6d0: everything, with two PCs in two web views (`far.py`, `there.py`, two monitors) for the first time from beginning to end in one go.
- check-pages and check-phones at ed3c532: everything but what stands below. Both files and touchpad are good on iOS 26 (iPhone and iPad), on the simulator of iOS 27 two jobs are not: one needed more than 12 s
  for its first page (it gets 40 now), and in the other the page had no words when the test looked at it, for files of 190 and 210 MB. It looks like that machine, as with 3.2; to be looked at in step 9.
- The setup with all its pages in Turkish: 6:18 minutes; 3.2 took 4:44, 5:09 and 6:16 on such machines.

## Left out because it was not allowed

- A job on GitHub that installs a pretend sound card (LABSN/sound-ci-helpers) and a test that listens to it: the tool that watches over this work said no. So taking the sound off the loudspeaker
  (`src/win/hear.rs`) is compiled and read, but was never heard on a real Windows. The owner has to say yes to that job, or to listen himself.

## Known, for later

- Brave on Android 15 and 16: the bar for typing stands 32 pixels too high. The code is that of 3.2.1 (`host.free`), so 3.2.1 will have it too. For step 9.
- `layout-oven` for an iPhone SE of the first kind: "Connected" and the time beside it do not fit their button, by a few pixels, as in 3.2. For step 9.
- No monitor because the lid of a laptop is closed: tried with the pretend PC only.
- Windows Defender with the signatures of 27 December finds nothing in the Setup and the program, nor in those of 3.2.1.

## Where this stands (27 December, 14:10)

**Step 6** is done but for one thing: `exe far(opens carry ends)` has to run once more in the lab. The clipboard and files between two PCs were never tried on a real Windows. Tried with two pretend PCs:
5 GB both ways, byte for byte, 41 and 40 MB/s, the programs stay at 45 and 25 MB; ten minutes of sound without a gap (after the reserve was raised to 60 ms).

**Step 7, part 1** is done: the menu and the remotes with the 51 old buttons, in all four themes. The tab with the shortcuts is gone.
Good: `cargo test` 81, `test_menu` 123, `test_clip` 56, `test_player` 93, `test_language` 175, `test_devices` 110, `test_plain` (all three parts), `test_files` (but `page`, whose test was repaired after that).
Still to be run after the change: `test_trouble`, `test_remote`, `test_skins`, `test_layout` in all themes, `test_webkit`, `test_fuzz`, `test_files page`, the Swift and Android tests on GitHub.
Still to be cleared away: words of the phone that nobody uses any more.

**Next**, because the owner has asked for it before the rest of step 7: the window of the PC in its new design, a fixed number and a password for adding devices, the notice for a file, the icon on the
home screen. The service and the little page may change for that, but nothing of it goes online before his yes, and until the service gives numbers the program goes on with the six digits.

**Two designs.** The second one counts only for the window of the PC and for adding a device. For the menu on the phone and for the gamepad the first one counts: keyboard and mouse as well as an Xbox pad, changing keys on
the pad itself, its settings, and leaving it by holding the cross. (The first design is there.)

## The number and the password: how it is to work

**The service** (`signal/`)
- A PC that has shown the key of its hub says `number: true` in its `hello`. The answer carries `number`, nine digits, always the same ones. The hub keeps it. A new class `Number`, one object for each
  number, keeps whose it is: drawn at random, taken only if nobody ever had it, never given back. So nothing is kept but which hub a number belongs to. No name, no password.
- `open: false` in `hello`: this PC takes nobody by its number.
- `/2/NUMBER` is where somebody calls who has a number. If a PC is there and open, its letters go to the hub with the slot `number`. If there is none, the object of the number answers like a PC to which
  a wrong password was given: a random half of a point, after a time that is drawn once per number, then `no`. So nobody learns which numbers exist, nor whether that PC is on.
- It counts the tries for each number, whether it exists or not, and lets nobody try for a while: 5, 15, 30, 60 seconds and so on up to an hour. A right one sets it back. It is forgotten after a day.
- Old programs never say `number`, old pages never call `/2/`: nothing changes for them.

**The PC** (`src/remote/code.rs`, a file of its own beside the settings, the password sealed by Windows)
- CPace as with the six digits, but with the number and the password for the starting point, so a password that is used twice gives nothing away. The answer to the right proof is an invitation of a new
  kind that needs no question, from wherever. Nothing that is sent can be used to try out passwords later.
- It counts wrong tries itself, by the same table, as it must not have to trust the service. One wrong proof ends all talks that are open at that moment. Paired devices come by their own slots and never notice.
- The password at first: twelve random letters and digits. Later: at least ten, and nothing that is easily guessed. Dashes and spaces do not count when it is typed.
- A device that came in this way is told to the PC and to all paired phones, also to those that come later.
- Another PC: nobody is asked there, but the one who types is asked, as today, if the other PC may come here as well.
- The QR code from outside: the PC asks as today. The answer to the phone carries the number, so somebody can type the password there instead of waiting.
- A page at the address at home cannot do it without help from the browser, so it leads to the page that works everywhere. Without the internet the window shows the six digits, as today.
- No number from the service: the window shows the six digits, and everything is as in the first pre-release.

## The number and the password: done (27 December, 15:10)

As written above, with these decisions on the way:
- Pairing of two PCs goes **one way** now, as the owner wanted: whoever types number and password can come to that PC, and it cannot come back. `mate` is 3. PCs paired before keep both ways. Nobody is asked at either PC with the
  password; with six digits from another house the PC that shows them asks.
- A file for a PC that this one cannot come to waits until that one comes, and the program says so.
- The service answers for a PC that does not say anything after 7 seconds.
- The first wrong password already makes one wait for 5 seconds (6 at the service, so that both agree).
- One text for wrong number, wrong password and a PC that is off: the service must not tell them apart, so the page cannot either.
- On the page at the address at home there is a button that leads to the little page. It cannot do the exchange itself without https.
- A session that somebody ends on purpose leaves no picture: the canvas is thrown away. A line that breaks still keeps the last one, paler.

Tried on this machine: `test_signal.mjs` (32), `test_number.py` (service that lies, wrong passwords, from another house, QR code and password, two PCs, no number from the service as it is online today), `test_pairing`, `test_session` 162,
`test_share` 132, `test_remote` 440, `cargo test` 85. `wrangler deploy --dry-run` takes the configuration. **Nothing of it is online.** What can only be tried after the owner's yes: numbers from the real service, and the new little page
at cookimote.github.io. `tests/real_signal.mjs` looks at the first by itself after the release.


## Step 7, the middle part: done (27 December, 19:00)

- **The window of the PC** in the second design, four themes, eight languages. "Shared folders" is still missing there, it comes with the remote for files.
- **The notice for a file** on the phone, **the icon on the home screen** (Android's own question, three short steps with an arrow on an iPhone).
- **Remotes**: Programs, Tasks, Monitor, Presentation (PowerPoint by COM, Google Slides, LibreOffice by their keys), and **remotes of one's own** (`src/boards/own.rs`, `web/make.js`, `remotes.json`). None of its programs is
  open: a remote says so and offers to open one.
- **Power**: hibernate, sign out, lock. **Player**: keys of film pages from their own help pages (`src/sites.rs`), "Skip intro", JRiver.
- **Left over from 3.2**: a saved computer can be taken off the phone's list (the little page online does not have that yet, so there it is only after the owner's yes); in Oven the delay no longer runs into the power button.

**Tried on a real Windows** (lab, 27 December): the clipboard and files between two PCs, both ways, byte for byte, also without a window. The failures before that were the test's own: both PCs share one clipboard there, and
what arrives is in the folder of the second one.
**Not tried on a real Windows yet**: see the last run of `check-window` (`players.py`, part `desk`: programs, tasks, monitor, own remotes, a script by its path as a favourite). PowerPoint, JRiver, brightness and a second monitor cannot be tried on GitHub.
No speed for YouTube: its keys only go in steps, and nobody could say which speed is on.

**Pairing**: `mate` is 3, the pre-release online has 1. Two PCs need the same new build to control each other.

**Next** (effort: high): the remote for files with "Shared folders" in the window, then the gamepad after the FIRST design. Then (low) the other buttons of the ready remotes, the texts of the phone, 16 languages.
**For step 9**: `tests/phones/old.py` and `android.py` were changed for the menu and have to run (`check-phones`); Brave's typing bar; the Swift tests `testNew` ("the keyboard comes up") and the clipboard of `testRemote` on iOS 27.

**Tests after this part** (27 December, 20:15): `test_skins`, `test_files` 179, `test_devices` 110, `test_remote` (all parts), `test_offline` 124, `test_nets`, `test_fuzz`, `test_sound`, `test_player`, `test_security`, `test_settings`, `test_language` 174, `test_menu` 118, `test_computer` 78
are good. `test_layout` only for the iPhone SE and 13 mini in four themes; the other sizes in step 9. WebKit cannot be installed here, `check-pages` has it.
**To look at first**: `check-window` 52155389673, `check-pages` 52155395398, `check-phones` 52155397554. They were still running or waiting.
On a real Windows programs, tasks, own remotes and a script as a favourite worked (`check-window` 52145512199).


## Step 7, files and gamepad: done (27 December, 23:30)

- **Remote for files, shared folders**: `src/shares.rs`, `src/boards/made/files.rs`. The phone sends the number of a folder and of an item, never a path. Links, junctions, hidden and system files are not listed; only kinds of files that cannot
  run anything are opened. Playlists are not among them: a playlist can name an address or another file. Folders are only changed in the window of the PC. Tried on both Windows machines of GitHub (`tests/windows/play.py folders`).
- **Gamepad** after the first design: `src/gamepad.rs`, `src/win/pad.rs`, `web/core/gamepad.js`, `web/gamepad.js`, `web/gamepad.css`. Keys and mouse tried on both Windows machines: 0.3 to 0.5 ms from the letter to the key.
- **Xbox pad**: Windows' own `InputInjector`, no driver, nothing in Setup. What was found out with a small program on windows-11-arm:
  - It works from an ordinary program without administrator rights, and XInput (what games ask) sees it. Four pads at once, every button, 0.5 ms.
  - The class falls over now and then while a pad is made (about one time in six right after another one). So each pad is a process of its own, `Cookimote.exe --pad`, and is tried again.
  - Its process needs 5 s to end, and nothing is killed before that.
  - While something of Windows itself is in front (its search, the Game Bar), a pad moves that, and games see it with nothing pressed. On an empty desktop A opens the search. In the trials that looked like a pad that had gone
    mute; it is how Windows treats every pad.
  - Windows Server 2025 (windows-latest) does not have the class (80040154), and an x64 program on Windows for ARM cannot use it (800700c1). There the choice is grey. **There is no x64 Windows 11 on GitHub, so the finished program
    has not been seen with it**: `src/win/pad.rs` itself was tried, built for ARM.
- ViGEmBus was not tried: it would have to be installed on the machine first, and Windows' own way works.
- **Words that are too long for their button** get smaller letters by themselves now (`web/snug.js`, phone and both windows). Made for the sixteen languages to come.
- The findings of `check-pages` 52181169397 were gone through: bar of tablets and small phones in Pixel and Oven, countdown in Plain, and faults of the tests themselves (menu left open, place for the picture in `test_fuzz`, icons behind the menu).

**Where it stands (28 December, 03:30)**: groups 1 to 3 are done. `check-pages` 52197239921 is good but for what was mended afterwards (window in Plain at 660 and 720 wide, narrow phones in Plain, a title in Oven on the iPad);
`check-window` 52206132263 only failed in the test's own folder, mended; the check of the themes there failed once and passed once with the same program. `check-phones` 52206132339 was still running: its faults on Android and with old browsers
were in the tests and are mended, not run again. A pad does nothing in games while Windows' own search or Game Bar is in front.

**Next (effort: low)**: the rest of the ready remotes (Meeting, Photos, Direction, Number keys, additions to Browser, Windows, Editing), the texts of the phone, README and pictures, 16 languages. **Then (high)**: security look, all tests, build 29.


## Remotes, texts and languages: done (28 December)

- **Ready remotes**: Meeting, Photos, Direction keys, Number keys are new; Browser, Editing and Windows have more buttons. Where each key was found stands in the files (`source`). Left out because the keys could not be confirmed: the old
  Windows Photo Viewer, sharing in Zoom, chat in Teams, camera, sharing and leaving in Discord, home and menu in Plex HTPC. `tests/test_menu.py every` presses every button of every remote.
- **Texts of the phone** are as formal as those of the window, in all languages.
- **A language is one file** (`docs/languages.md`). Tried with a made-up one: phone, window, little page and the wizard's list had it from that file alone. Pages come with English and the language that is spoken; the phone's page is 263 KB
  packed with 24 languages (264 KB in 3.2.1 with 8).
- **Which language**: the full tag counts (`src/lang.rs`, `web/words.js`). nb, nn and no: Norwegian; every pt: Brazilian; zh-TW, zh-HK, zh-Hant: not the simplified Chinese but the next language of the device, or English; fil: not Finnish.
- **Setup**: Greek, Romanian, Indonesian and Chinese texts of Inno Setup are in `setup/inno`, taken from its tag is-6_7_4 (Files/Languages/Unofficial). 23 messages of the Romanian and 20 of the Indonesian file were missing and are added; the Romanian one
  addressed people informally and in an older spelling, that is changed.
- **Letters**: Caveat has those of the new Latin and Cyrillic languages for its two words. In Greek, Cyrillic, Japanese, Korean and Chinese the letters are those of the device; in Pixel they are a little smaller, so that they go with Jersey.
- **Words on buttons** get smaller before they are cut (`web/snug.js`); Korean breaks between words, Japanese between phrases.
- **Tests**: `test_layout`, `test_window`, `test_far`, `test_gamepad` take the longest translation of every text ("long") and one language of every script. The window passes in all four themes (2812 each), `test_layout` on the iPhone SE in Milk and Pixel.
- Texts that somebody who grew up with the language should look at first: Finnish and Hungarian (sentences around names), Greek and Ukrainian (short words on the phone's tabs), Romanian (setup), Korean ("넘겨받기" for taking a session over).

**On GitHub**: `check-setup` 52252755485 and the run after it: the wizard opens in all 24 languages, and a second one says so in each; only "chosen in the window, told to both phones" failed again (once so, once so, with the same program).
Every button of every ready remote sends the right key to the right program on windows-latest (lab 52244903165); on the ARM machine the stand-in window does not come to the front. `check-pages` was red with texts that the tests did not know yet and
with long words; all of it is mended and tried here one by one, the last run was sent after that and has to be read.
**Found on the way**: with Reduce Motion a word was measured while its size was still changing (`web/snug.js`). In Plain the settings had slipped into a second line of the menu.
**To look at in step 9**: `test_gamepad` "all of them up: nothing" (once on GitHub, never here), `test_skins` "looks as if it had been opened in it".
**Next (effort: high)**: security look by a separate agent, all tests once, measurements, build 29, report. For the report: the new languages were written and checked by script (missing, empty, English, placeholders, buttons), and read while writing;
nobody who speaks them has read them.

## What is left (28 December, 12:40). START HERE after "Devam"

The owner's order for then: read this file and ALL his instructions for 3.3 again from the beginning (the prompt of 26 December with its 18 parts, design v1 and v2, his later messages in the chat; none of it is in the repository), compare
them one by one, complete whatever is missing, mend the faults, finish the security look and all the tests, send the last Setup and the report. Skip nothing; what cannot be done goes into the report. main stays untouched until he writes "Onaylıyorum".

### Security look: done and what remains
A separate agent looked through the eyes of six people. Nothing serious. Mended on 28 December, tried only with the pretend PC:
- M1 a hostile PC could send requests of this PC to any private address: its slot is checked, only addresses of the same house count (`remote/pairing.rs`, `remote/line.rs`).
- M2 whoever knows the access password can add a removed device again: "Remove all" makes a new password; removing one shows a hint (`knows` in `window` of every language).
- M3 files from another PC get Windows' mark "from the internet" (`from_afar` in `src/win/sys.rs`). **Never run on a real Windows**; the check is in `tests/windows/far.py carry`.
- m1 a PC proves that it has the private half of its key (`PROOF` in `remote/pairing.rs`, `test_pairing.py liar`). This changed what two PCs say while pairing: **both need build 29 or newer to pair** (TALK is 3; build 28 has 1).
- m2 a PC that lost its line takes 7 s to answer only once, then as fast as a number that nobody has (`signal/worker.js`, not online before approval).
- m3 a line of the door at home ends after 20 s without a first letter that could be opened (`Until` in `remote/line.rs`). **No test of its own yet**: slow bytes, and that an honest line lives longer than 20 s.
- m5 `docs/remote.md` says one way now.
Open:
- M3, second half: old Office types with macros (`doc, xls, ppt, pps`) are still in `PAPERS` of `src/shares.rs`. Take them out, or say why not.
- m4 the count of wrong passwords is lost when the program restarts. Harmless; for the report, or mend it.
- Parts the agent did not review: a real Windows, every `innerHTML`, `src/send.rs`, `src/hear.rs`, `src/gamepad.rs`, `src/win/sign.rs`, `door/`, `setup/`. And the mends above, by somebody who did not write them.
- For the report: how M2 behaves.

### Faults that are known
- `test_skins code`, "pixel, 460 high at 2x: the code is read, also by a camera": one of six pictures not read on GitHub (52259263879); passes here with today's code. Look whether the QR code in Pixel is too small in a low window.
- `test_devices` "... and in the events" (order), `test_gamepad` "... and right is right" (twice on GitHub, never here) and "all of them up: nothing" (once): find out whether the test or the program is at fault.
- `test_pairing`/`sound` on GitHub: "The code is incorrect or has expired" (52259263879), passes here.
- `check-setup` "chosen in the window, told to both phones ready / plain": now and then red with the same program.
- iPhone and iPad: the clipboard part of `testPhone` looked for old words. The test is changed (`tap(begins:)`), **not run since**. On the iPad also "is asked for a name", "connects" and "a correction arrives" were red in 52266555313 (slow machine?). xcode-27 `testNew` had 10 failures in 52206132339 and has had no result since.
- Android 34, Chrome: "pasted there it is on the PC, as it was" red once. Android 36, Brave: everything passed up to the larger letters, then the browser did not answer for 40 s, twice (`tests/phones/android.py`, line 246).
- The stand-in window on windows-11-arm does not come to the front (remotes there not checked; they are on windows-latest).
- `test_far` plain with only DejaVu installed (no Chinese letters): "no room for its name" in zh-Hans. Comes from that font set, GitHub passes.

### Tests that have not been run with the code of build 29
Run on 28 December with the security mends, before the last changes of style: number, pairing 98/0, session 164/0, share 132/0, security 44/0, window in milk, oven and plain 2812/0 each, devices 110/0, nets 22/0, `test_signal.mjs`.
After the last changes: only code 36/0, language 263/0, skins code 16/0, and those sizes of `test_layout` that had been red on GitHub (with a wide font; all fine in the end).
Not run at all with this code:
- `check-all` once: all pages (all layouts in four themes, webkit, window-pixel and -plain, far in four themes, skins, player, typing, files, computer, clip, fuzz, trouble, offline, remote, sound, icon ...). 52261241637 and 52266555313 (code before this) were cancelled for the quota.
  The last edits of `web/phone.css`, `web/menu.css`, `web/snug.js`, themes oven and plain need layout, window, far, menu and gamepad again. `test_window` has the new line `knows` now ("remove it?" with a number) and has not been run with it.
- Real Windows: `far.py`, `there.py`, `pc.py`, `players.py`, moving, updating, menu, two.
- Update from the released 3.2.1 and back, exe and setup: `updating` in check.yml takes 3.1.0 and 3.2.1 now; never run with 3.2.1.
- iOS and Android proof apps (`app` was green in 52266555313, code before this), five iPhone jobs, Brave on Android 16. Macs were short on GitHub on 28 December ("not acquired by Runner"): those jobs are cancelled by GitHub, not by us.
- Measurements against 3.2.1 (table at the top): setup time, processor and memory at rest, size of the phone's page, size of the downloads, pictures per second, delay at home and outside, sound, gamepad.
- Two real Windows connected with each other: no way found yet; say so if none is found.

### Not done yet
1. The rest of step 9: the order of the code once more (looked over by script on 28 December: no unused words, functions, ids or classes; core has no page access), then the whole prompt with every "Bitti sayılması için" list, ticked one by one. **This comparison has not been done**, only read.
2. `docs/layers.md`: check that it says what an iOS or Android app changes and what it uses as it is. All docs against the code after the security mends (`docs/protocol.md`: `proof` in the card; `docs/remote.md`).
3. Mends, then `v3.3` again (next build) without this file, main and the latest release untouched.
4. Final report in Turkish with Setup and Portable: every step done or why not; at most 10 things to try; picture rate, sound and delay at home and outside; Alt+Tab and the Windows key; remotes not tried with the real program and buttons left out; gamepad; uncertain
   translations by language with one picture of the window and one of the phone in Greek, Russian, Japanese, Korean, Chinese; iOS/Android proof; what differs from his text and the design; what could not be tried; known faults; the way back to 3.2.1; part 17 in short.
5. Say in the report what works only after approval: nine-digit numbers of the real service, the new cookimote.github.io page and its languages.
6. After "Onaylıyorum": part 15 of the prompt.

### Needs a decision of the owner (ask at the end of the final report)
A test job was blocked by the session's own rules: it fetches `LABSN/sound-ci-helpers` (a pretend sound card) on GitHub's Windows, turns on `Server-Media-Foundation` there and runs `tests/windows/sound.py`. Not done in another way. So **sound was never tried on a Windows with a loudspeaker**.

### Never tried on a real Windows
PowerPoint, JRiver, brightness, a second monitor, keys of the film sites; the Xbox pad only with an ARM build on windows-11-arm, not on an x64 Windows 11. ViGEmBus not tried. YouTube has no speed button.

### Build 29 (28 December, 13:35)
Out as the pre-release 3.3.0 from `v3.3` (5f6249e), run 52286658531. Its setup was tried by the five jobs of the release on windows-latest: installs, the app starts, updates, is cancelled, is removed. In the first attempt `full-tr` was red with
"it answers": the wizard stood still for 4.7 s on a slow machine that took 7.5 minutes; the second attempt, started from the owner's account, was green with the same program. Look at that time again when measuring the setup.
Session tokens may not rerun jobs (403): push again instead. `tests/windows/wizard.ps1` line 51 used `$n`, which counts the pictures, so none were kept; mended in work-3.3, not run since.
Downloads have grown: Setup 5.5 MB (3.2.1: 4.8), Portable 4.8 MB (3.8). His rule: not clearly more than 3.2. Look at what it is (`look.webp`, `preview.webp`, languages, remotes) and make it smaller, or say why not.

### From the owner's PC, build 29 (28 December)
- **Xbox pad greyed out.** Windows 11 Pro 26H2, build 26300 (x64). The log says `Windows cannot show games a pad: unseen`: `InputInjector` is there and takes the pad without an error, but XInput never counts one more within `COMES` (`src/win/pad.rs`). No driver is reported missing.
  To find out: whether it only takes longer the first time (try again, wait longer), whether four pads were taken already, whether it needs something in front. Say all of that in the log. If it cannot be done there: ViGEmBus only if he installs it himself.
- In the log also: `ResizeObserver loop completed with undelivered notifications` on the iPhone (`web/snug.js` or `web/menu.js`); harmless as it seems, but it is written down as an error. Mend it.
- **Build 30 for that** (asked for by the owner the same day): Windows' way gets 20 s (4 s if there is another one to try), the settings try again whenever they are opened, the log says why in full (pads before, pads that `Windows.Gaming.Input` sees, error codes), and
  `src/win/vigem.rs` speaks to ViGEmBus if the PC has it. Type-checked only: **neither the new waiting nor ViGEmBus has run on any Windows**. Cookimote never installs or fetches that driver. The next thing to know is the line `gamepad` of his log.
- Build 30 was never published: its build stopped at "chosen in the window, told to both phones" (`tests/windows/themes.ps1`), a click in a place that was still moving. The test waits and clicks again now. Build 31 has the same program.
- **Build 31 on the owner's PC (14:37)**: `games saw 0 before, Windows' own pad was taken and not seen for 20 s, by other programs: 0, ViGEmBus is not installed`. So waiting longer does not help: on 26H2 (26300, x64) Windows takes the pad and shows it to nobody. Next: he installs ViGEmBus himself, then the `gamepad` line again.
  If that works, tell the user in the settings of the gamepad what is missing, and do not wait 20 s where it is known to fail.
- Both of his logs say `0 devices` at the start, though a phone had been paired in between (13:45, then 14:37). Ask whether he removed Cookimote with its settings. If not, an installation over the old one loses devices: serious.
- He finds five setup jobs per pre-release too many. Offered: only `full-tr` for a pre-release, all five for the normal one. Not answered yet.
- **With ViGEmBus on the owner's PC (14:45) the Xbox pad can be chosen, but in GTA 5 the character does not move.** Probable reason, found by reading, not proven: when the program has just started and the phone goes straight into the Xbox pad, the pad of the
  trial and the one to play with are plugged at the same time, the latter becomes the second one, and GTA listens to the first. Mended in work-3.3 after build 31 (`TRIAL` in `src/win/pad.rs`), type-checked only, in no build yet. He was asked to leave the gamepad, wait 15 s and come back, which avoids it in build 31.
- **Build 32 was made without any test, by the owner's word** ("[quick]" in the commit message on `v3.3`: no cargo test, no themes, no setup jobs). In GTA 5 no button at all worked with build 31. **The last pre-release before "Onaylıyorum" must be pushed without [quick]**, because main turns exactly those files into the release.
  The log has a line `a pad to play with: ..., places taken: ...` now.
- **The real fault of builds 31 and 32** (log of 15:00): the pad to play with was started as `--pad bus`, and `shell::helper` took `bus` for a file to be sent: a notification twelve times, no pad. It is `--bus` in build 33 ([quick] as well). The trial pad was seen by games in place 1 on his PC, so ViGEmBus itself works there.
  A test for it is missing: start `Cookimote.exe --pad --bus` on GitHub's Windows and see that it answers with a reason and sends nothing.
- `0 devices` once more after installing build 32, and his phone "was not let in: its key is not on the list any more"; a restart of the same build keeps it (`1 devices`). Ask how he installs, and look at it first after "Devam".
- **Build 33 on the owner's PC (15:30): the Xbox pad works in GTA 5, by ViGEmBus.** He does not like it much: **LB, RB, LT and RT are very hard to press** (iPhone, held sideways). To do after "Devam": make them larger and easier to reach with a thumb that is on a stick or on A B X Y (`gpO`, the one place where sizes are counted; it comes from
  design v1, his word now goes before it), let more room around them count as a hit, look at LT/LB and RT/RB pressed together with a stick, in all four themes and on the smallest phone. Show him a picture.

### The owner's wishes of 28 December, 15:41 (only written down, nothing begun)
In his words: nothing else is to be added; the rest of the work is to be done ("What is left" above); and
1. **Whoever wants the Xbox pad and does not have the driver should get ViGEmBus by itself in some way.** This goes before his earlier rule (never bring, fetch or install it). To settle first: only after a click by the user and with Windows' own question for administrator rights, never silently; from the official release only, one
   fixed version, its checksum and signature looked at; licence (BSD-3-Clause, to be confirmed); what happens on removal; not in Setup's download size; what Defender says. The driver has not been developed since 2023: tell him once.
2. **Perhaps make the design of the gamepad a little better** (with LB, RB, LT, RT, see above).
3. **Compile it for the Mac.** A big job of its own: everything in `src/win` (screen, mouse and keys, sound, clipboard, window, tray, notifications, setup) needs a second half, and permissions of macOS. Not said whether in 3.3 or later: ask, and propose a version of its own.
4. **A tutorial for people who use it for the first time.** Not said whether on the phone, on the PC or both, nor for which version: ask, with a proposal.
5. **Gamepad by tilting the phone (gyro)**, 15:48: he saw an app that takes left and right from it, "we can try that too, add it to the list". A trial, off at first, chosen in the gamepad's settings: tilt gives left and right of the left stick (steering), perhaps later aiming with the right one. To find out first: the browser gives the
   sensors only to a page with https, and on iPhone only after a tap and Apple's question (`DeviceMotionEvent.requestPermission`); whether that also holds for the icon on the home screen, and what is left where the page comes from the address at home without https. A middle position to be set, a dead zone, how strong, the page being drawn
   turned by 90 degrees, and nothing held when the line breaks.

### What the owner tried with build 33 (28 December, 15:55)
Works on his PC: daily use, files both ways, monitor, power menu, PowerPoint in general. He says to try these again where needed. He does not want to try installing over the old one: **that is for us to find out** (`0 devices` after an installation).
Faults:
- **YouTube open in Chrome: the player says "Chrome" and has no buttons of YouTube.** Look at how the site is told from the title of the window (another tab in front, a title in another language, the media session of Windows naming only Chrome), with the real title he has.
- **PowerPoint: no buttons for the previous and the next slide.** Before a show begins the two places are meant to have "from the beginning" and "from this slide"; if he was in a show, the program did not notice it (COM, presenter view, another version). Ask nothing: make it right in both cases, and let previous and next be there before the show as well.
- YouTube, more (15:57): it was the tab in front, even full screen, and it still says Chrome. Read in the code: that is how it is written. `src/sites.rs` only changes which keys two existing buttons press; the name stays that of the browser, and YouTube gets subtitles and "next", which a browser has anyway. So nothing of a site can be seen. To do: the player names
  the site (YouTube, Netflix, ...) with its own picture if there is one, and its buttons are really there: for YouTube speed as well (its help has < and >, which need the layout of the keyboard to be heeded; left out for that reason so far), theatre, 10 s back and on, whatever its help page names. The same look at the other seven sites.
- PowerPoint: not said yet whether a show was running.
6. **Remove the old releases and begin the counter anew** (16:05). Only written down. Not said which counter: downloads, build number or version. Cannot be undone, so: ask which one, show the list of what would go (releases, their tags), and wait for his yes to exactly that. Only after 3.3.0 is out as the latest release and he is content with it:
   the way back to 3.2.1 and `updating.py` need the files of 3.2.1 (keep a copy of its Setup and Portable for him first). His earlier rule "do not touch the files of old versions" holds until then. The build number is GitHub's run number of `release.yml`; it only begins at 1 again with a workflow file of another name.
   He means the **version number** (16:05): begin again, for instance at 1.0.0. Not said yet: whether what is 3.3.0 now is to come out as that, or the one after it. To look at first: `signal/` turns away versions below a certain one as "unsafe" (`minimum`, 3.0.x), so a 1.0.0 would find no service until that is changed; phones and PCs compare
   versions; the setup sees a smaller number than what is installed; tags v1.x and v2.x were used before and have to go first; `release.yml`, notes and README. Try an update from 3.2.1 and 3.3.0 to it on a real Windows.

### The introduction service is online in its new form (28 December, 16:18)
By the owner's word he ran `signal.yml` himself on `work-3.3` (run 52324336698, d6a82a3); main was not touched. The checks against the real service passed: a PC gets its number of nine digits and keeps it. So numbers and passwords work between PCs from build 29 on. The phone's page for number and password (`door/`) still waits for main.
**main has the old `signal/`: whoever runs that workflow on main puts the old one back.** To be tried after "Devam": two PCs with number and password over the real service, 3.2.1 with it, wrong passwords. Also to be corrected everywhere it says that this waits for approval.
7. **A button to copy beside the number of this computer and beside its access password** (18:22, only written down). In the PC's window, all four themes, 24 languages for its name and for "copied". The password goes to the clipboard marked as secret, so that Windows keeps it out of the clipboard history and the cloud (as `LEAVE_ALONE` in
   `src/win/clip.rs` heeds it from others), and it can be copied while it is hidden. The number is copied so that it can be pasted into the field of the other PC, with or without spaces.
8. **The menu on the phone can be pulled down from everywhere, not only by its bar** (18:28, only written down). Where its content scrolls: a pull downwards moves the sheet only when the content is at its top, otherwise it scrolls; decided once per touch. Not while cards are being moved in edit mode, not from a slider; a tap stays a tap. Reduce Motion,
   four themes, iPhone (Safari's own pull to refresh and rubber band) and Android. Look whether the other sheets should do the same, so that all of them feel alike.
- **Build 34 has a first trial of tilting** (18:30, "[quick]", no tests on GitHub): `tilt` in `web/core/gamepad.js`, `tiltOn` in `web/gamepad.js`, "Steer by tilting" in the pad's settings, off at first. Dead zone 3 degrees, all the way at 30, middle fixed at level. Tried only with invented sensor events here; test_gamepad 63/0, test_language 263/0.
  Unknown: a real iPhone (its question, the icon on the home screen, which side is right). No test of its own yet; the settings scroll a little more now on phones: look at them in all sizes and themes.
- **Tilting works on his iPhone** (build 34, 19:00). Fault: with the pad open, the phone turns the page between upright and sideways and back while he tilts. It must stay sideways all the time. The pad draws itself turned in an upright page (`turned` in `web/gamepad.js`), and iOS turns the page itself as well. To do: keep the pad in the same place of the glass
  whatever iOS does (follow `orientationchange` at once, turned by -90, 90 or 180, no fingers let go in between: `sized_` clears them), see whether the icon on the home screen can be held in one direction (`orientation` in the manifest, `screen.orientation.lock` on Android), and if iOS cannot be kept from it, say so in the pad: the phone's own rotation lock helps.
- **The screen connection works very well for him** (build 34, 19:12; not said whether from PC to PC or on the phone, most likely PC to PC over number and password; ask). To be made better if possible: the picture rate is a little low, and when much of the screen changes it turns slightly into blocks for a moment. To look at: pictures per second and rate of
  data on a real line, what the encoder does at a change of scene (`quality` Auto, limits of the rate, how soon it gets sharp again), capture at more than 60 Hz or 4K, how much the processor has left. Measure before and after; the delay must not get longer.
- He means **from PC to PC** (19:13), and **the sound of the other PC arrives**: the first time on real Windows with a loudspeaker. So two real PCs have been connected, by him. Not said: at home or from outside, how late the sound is, whether by number and password. The blocked job with the pretend sound card matters less now; ask whether it is still wanted.
- **Tilting was too strong for him** (19:54). Build 35 ([quick]): all the way at 45 degrees instead of 30, and gentle near the middle (power 1.4). If that is not it either: a slider for it, like the one for the speed of the mouse.
- **Build 36 ([quick]) has a slider "Tilt sensitivity"** (asked for at 20:13): in the pad's settings while tilting is on, kept on the phone (`tiltfeel`, 50). All the way at 75 degrees with 0, 45 with 50, 15 with 100. Its layout has not been looked at in all themes, sizes and languages; a test of its own is missing.
  Once in two runs `test_language` "switching on menu: nothing stays in the old language" (el to ru, names of remotes) was red: find out whether the menu is sometimes drawn late.
- He installed over the old one again and the icon went on working (20:11); not said whether the phone had to be paired anew.
- `test_gamepad` with the code of build 36: of six runs three were red, each time in one check that reads right after a finger has moved ("and one of them" twice, "the stick goes by degrees" once), the others green. It looks like a test that reads too soon; **not proven**. Make it wait for the state it expects, and see that nothing of it is the program's fault.
- **Tilting, third try** (20:54, his words: a small tilt is not noticed, then it comes all at once). Reason as I see it: games leave out about the first 24 % of a stick (XInput's own advice is 7849 of 32767), and the gentle curve of build 35 put small angles right there. Build 37 ([quick]): 2 degrees dead, then it begins at 20 % for the Xbox pad (0 for keys)
  and goes almost evenly (power 1.15). Not known how much GTA 5 really leaves out. If it is still not right: a second setting for the start.
- He asked whether tilting can get still better (21:21). Proposed, nothing begun: "this is the middle" (the way he holds the phone now), a setting for the start (what the game leaves out), a view of the angle in the settings, taking the tremble out without delay, and turning towards aim with the right stick by the rate of the gyroscope (`devicemotion`), only while LT is held.
- **Cyberpunk 2077 with build 37** (21:33): a little tilt does little, then it turns all at once: it leaves out more than GTA 5. Build 38 ([quick]) has a second slider, "Smallest turn" (`tiltmin`, only for the Xbox pad, 0 to 50 %, begins at 25), and the way from there to the end is a straight line. Later perhaps: kept for each game; a button on the pad to switch
  tilting on and off, since it also moves a person who walks. Layout in all themes, sizes and languages and a test: still missing.
- `test_gamepad` "and one of them": with a wait for the state it was green in three of three runs, so the test read too soon. "the stick goes by degrees" still needs the same.
- GTA 5 with build 38 (22:09): "Smallest turn" feels best at **0** ("gibi", not sure, he was tired). Cyberpunk needs more. So the two games differ: keep the setting for each game, and think about 0 as the first value. His sensitivity is not known.
- Cyberpunk 2077 (22:19): with the game's own inner dead zone at 0 **and** "Smallest turn" at 0 it feels better ("rahatladı gibi"). So 0 suits him in both games: take **0 as the first value** (it begins at 25 now), and say in a few words beside the slider that a game's own dead zone is the better place to change it. Keeping it for each game is less urgent.
- **Browsers do not see the Xbox pad** on his PC (22:25; build 38, ViGEmBus; GTA 5 and Cyberpunk do). Not known: which browser, whether a page of a gamepad tester was tried with a click into the page and A pressed, and whether the browser was opened before the pad. Look at how Chrome and Edge find pads (XInput, Windows.Gaming.Input, GameInput, raw input) and what a pad of ours lacks there.
- **Not wanted** (22:26): "Smallest turn" beginning at 0, "this is the middle", and taking the tremble out of tilting. Leave tilting as it is in build 38, apart from the page that must not turn and the missing tests and layout checks.
9. **The sticks of the gamepad come to the thumb** (29 December, 14:49, only written down). Where the thumb first touches is the middle of the stick; the cookie moves there and goes back when it is let go. Reason in his words: while playing it is not easy to keep hold of a stick that cannot be felt. To settle: a zone on each side that no button is in (not over
   the D-pad, A B X Y, the shoulders), what happens near the edge of the glass, whether the middle follows when the thumb goes further than the rim, a short tap is still L3/R3 and tap-then-drag still holds it, tilting goes on until a thumb is there. For both kinds (keys and Xbox), four themes, the smallest phone, with the larger LB, RB, LT and RT at once.
   Stays a note: he asked for it at once, then wrote "stop, only add to the notes" (2 January). Read meanwhile: the place of the first touch already counts as the middle (`down` in `web/core/gamepad.js`). What is missing is the area: a stick is only taken within its circle and 18 points, and the cookie moves by 26 at most. A free zone must not turn
   a near miss of LB, RB, LT, RT into a tap on a stick (L3/R3), so those get their wider edge in the same piece of work.
10. **Sending a file: ask whom it is for** (2 January 2027, only written down). In his words: with more than two connections from the PC it has to ask which one. Read in the code, not tried: `candidates()` in `src/send.rs` does ask as soon as more than one device comes into question, but phones that are not connected are left out while another one is,
   and then the file goes to the only candidate without a word. To do: first find the case in which he was not asked (two phones; phone and PC; two PCs; dropped on the window, "Send with Cookimote", the button; a question left open; a file dropped on the window with another PC's screen, which goes to that PC on purpose). Then: two or more
   possible receivers always means a question, with name, icon and "connected" or "offline" for each, the last one used first, several files one question, Esc sends nothing. Exactly one: no question, but it says to whom it went. A test for each case.

### Prompt: the main window, designed again (2 January 2027, asked for by the owner; nothing begun)

**Before anything else.** List the steps below with the effort each needs, and stop for a change of effort when it differs (he sets it himself, to save quota). Load the skill `anthropic-skills:frontend-design` and follow its two passes: a plan, held against this brief, and only then code. Use any other skill for design that the session has and that fits.
Read this part, his design v2 (in the chat) and the code as it is then; do not work from memory.

**What he said.** The main screen looks cramped. Make it wider, for instance, or look for a better version of the design.

**What it is for.** The one window of Cookimote on Windows 11. Somebody opens it for a few seconds to do one of four things: let a phone or PC in, get onto another PC, send a file, or see who is connected. Each of these must be found at a glance, by people who know nothing about computers, in 24 languages.

**What is wrong today** (his picture of 2 January, 900 x 700, Milk, in English, nobody connected):
- The heading nearly touches the two cards, and the cards nearly touch each other. The upper half is full to the edge.
- The lower half is nearly empty, above all under Files. Space is there, but in the wrong place.
- "No device connected" is the largest thing in the window and the least useful. Code, number, password, two fields and a button compete under it.
- The left card holds four things of equal weight. In the right one there is a hole between the button and its sentence.
- Once devices are paired, the cards for adding one still take the best place, although they are rarely needed then, and the list of devices lies at the bottom.

**What has to come of it**
1. Room: one scale of distances, used everywhere (for instance 8, 16, 24, 40), at least 24 inside a card and 32 between groups. Try a wider window (about 1040 to 1120 x 720), but it has to fit on 1366 x 768 and on 1920 x 1080 at 150 %, where about 1280 x 680 is left. If it can be resized, its smallest size still works.
2. Order by what is needed: with nobody paired, adding a device is the main thing. With devices, they are the main thing, each with its state and its one action (Connect, Send file), and adding one becomes a smaller place or a button.
3. One thing to remember it by: the cookie, the hill and the night sky belong to Cookimote. Keep what gives it its face, and keep the rest quiet. No row of equal cards, no decoration without a purpose, no small capitals above headings.
4. All of today's functions stay, in every state: number and password (show, change, **copy for both, see 7**), QR code, six digits while there is no number, password off, adding a PC, devices and their menu, removing with its confirmation, files and progress, **the question whom a file is for, see 10**, shared folders, settings, no internet, messages.
5. Texts stay as they are unless the new order makes one wrong or needless. A new one goes into all 24 languages.
6. Milk, Oven and Pixel in their own materials with the same arrangement; Plain may have its own. The same quality in all four.

**How to go about it**
1. Pictures of the window as it is: every state, four themes, 100, 150 and 200 %. Measure the distances. That is the "before".
2. A short look at how others solve the same: AnyDesk, RustDesk, TeamViewer, Parsec, Windows' own Phone Link, and Microsoft's advice on spacing for Windows 11. Write down what is worth taking and why. Copy no look, no icon and no text.
3. **Three drafts that differ in arrangement, not only in distances**, each as a picture in Milk, in Turkish, in three states: nobody paired, three devices with one connected, a file waiting for the answer whom it is for. One of them is today's arrangement with enough room. Two sentences for each: what gets better, what it costs. Say which one you would take.
4. **Stop and let him choose.** No code for the window before that. Nothing of this needs GitHub's machines.
5. Build the chosen one in Milk, look at it, take one thing away, then the other themes.

**Limits.** HTML and CSS in `web/window`, no new library, nothing from the net. The phone stays as it is. Opening the window must not get slower, memory not larger. Moving code and changing the design are separate commits. English in the repository; no number, password or name of his in any picture. Where design v2 and this part disagree, this part is newer; what this part
does not mention stays as in v2.

**It is done when**
- nothing touches, is cut off or overlaps in any state, in four themes, 24 languages and the longest text, at 100, 150 and 200 %, at the smallest and the usual size (`test_window`, `test_far`, `test_skins`, `test_language`);
- contrast is at least 4.5, everything can be reached by keyboard with a visible focus, Reduce Motion is heeded;
- a phone reads the QR code from the window at every size and in every theme;
- each of the four purposes above is reached with one click or none from an open window;
- he has seen before and after side by side and says it is good; then README and docs get new pictures.
