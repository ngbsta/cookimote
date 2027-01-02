# The protocol

What a phone and the PC say to each other, and one PC to another. `tests/test_protocol.py` is a client without a browser that was written from this page alone; if it stops
working, this page is wrong.

Everything here is version **3**. Both ends say which version they speak (`v`) and the oldest one they still understand (`min`). If that does not fit,
the PC answers `{"t":"no","why":"old","who":"phone"}` or `"pc"`: that one has to be updated. (The sealed letters that begin a connection [from afar](#letters) have a version
of their own, which is 1.)

- [Ways to the PC](#ways-to-the-pc)
- [At home: pairing and greeting](#at-home-pairing-and-greeting)
- [From afar](#from-afar)
- [From one PC to another](#from-one-pc-to-another)
- [The conversation](#the-conversation)
- [The live screen](#the-live-screen)
- [Sound](#sound)
- [Requests](#requests)

Words used below: `hmac(k, m)` is HMAC-SHA256 with the text `k` as key, written as 64 small hex digits. *hex* means small letters, *base64url* means without `=`.
JSON messages are objects whose `t` says what they are. Unknown messages and unknown fields are ignored on both sides.

## Ways to the PC

| | At home | From afar |
| --- | --- | --- |
| Conversation | WebSocket `/ws`, text frames | data channel `talk` |
| Pictures of the live screen | the same WebSocket, binary frames | data channel `screen` |
| Requests | HTTP | data channel `asks` |
| Encryption | none (plain HTTP on a trusted network) | from end to end (DTLS), with keys exchanged in sealed letters |

Once a phone is in, both ways carry the same messages, and the PC treats them in the same code.

Who may knock: a web page says where it comes from (`Origin`), and at home only pages that a PC on this network has sent are heard, in the conversation as well as in requests. The
introduction service asks the same of the little page. A client that is no web page sends no `Origin` and is let in. An app whose screens run in a web view gets an origin of its own that has
to be added in both places (`origin_ok` in `src/local/mod.rs`, `DOORS` in `signal/wrangler.toml`); `null` is never one, because any page can call itself that.

## At home: pairing and greeting

The PC listens on port 80 and on the first free one from 2665 on. It answers private addresses only. Three kinds of links lead to it:

- `http://ADDRESS/#t=ID.SECRET`: the QR code and the copied link, with a **ticket** that is good for a few minutes.
- `http://ADDRESS/#k=DEVICE.SECRET`: what a page keeps for itself, with the phone's own **key**.
- `http://ADDRESS/`: no key. The six digits from the window let it in. (They work from elsewhere too, in [another way](#the-six-digits).)

`GET /id` gives `{"app":"Cookimote","id":RUN,"names":["http://cookimote.local", …]}`. A phone that came to a plain IP address looks there for a lasting name
and checks that `id` is the same under it. A page that stays open while its address stops working goes on under another one of `addr`; the answers to its requests allow that.

### Greeting

1. PC: `{"t":"hi","n":NONCE,"v":3,"min":2}`, or a refusal (below).
2. The phone answers with one of three messages. All carry `v`, `min` and `c`, a random text of its own.
   - It has a key: `{"t":"auth","d":DEVICE,"h":hmac(SECRET, "phone:"+NONCE+":"+c), …}`. If it holds a second key from an earlier pairing it adds
     `"was":{"d":…,"h":…}`, and the PC makes one entry out of the two.
   - It has a ticket: `{"t":"ticket","d":ID,"h":hmac(SECRET, "phone:"+NONCE+":"+c),"p":HALF,"name":…,"kind":"phone"|"tablet", …}`
   - It has the digits: `{"t":"code","d":"123456","p":HALF,"name":…,"kind":…, …}`
3. A new phone gets its key: `{"t":"yours","d":DEVICE,"p":HALF2,"k":COVERED}`. `HALF` and `HALF2` are X25519 public keys (hex). With `x` = the shared secret (hex),
   the key is `COVERED` xor `hmac(m, HALF+":"+HALF2)`, both as 32 bytes, where `m` is `hmac(SECRET, x)` for a ticket and `x` for the digits. The result is the
   secret as ASCII text.
4. PC: `{"t":"ok","h":hmac(SECRET, "pc:"+c+":"+NONCE), …}` with the [state of things](#the-first-message). The phone checks `h`: nobody else on the network can pass for the PC.
   From here on `SECRET` is the phone's own key.

Two more secrets follow from it and are never sent: `hmac(SECRET, "http:"+NONCE)[:32]` is the token for [requests](#requests), and `hmac(SECRET, "cover:"+NONCE)` covers
what others on the network must not read (`invite` below).

Refusals: `{"t":"no","why":W}`. `ask`: nobody at the PC has said yet whether this network can be trusted. `wait`: too many wrong attempts, `s` seconds. `gone`: the key was taken off
the list. `auth`, `ticket`, `code`: wrong or too old; the phone may try another way on the same connection. `old`: see above.

Phones from before version 3 shared one key among them. They still get in with it (`auth` without `d`), once, and get a key of their own in return.

## From afar

[remote.md](remote.md) explains why it is built like this. Here is what goes over the wire.

### Names

The PC has a P-256 key pair and a random *hub key*. **Hub** = base64url of the first 16 bytes of SHA-256(hub key). Each place on a phone (a browser, an icon on the home
screen) has a P-256 pair of its own and a **slot**: 16 random bytes, base64url.

### Invitation

What stands after `#i=` in the QR code: base64url of `1 | hub (16 bytes) | secret (32) | public key of the PC (33, compressed)`. It works once and for five minutes.
From the secret follow the slot, HMAC-SHA256(secret, "slot")[:16], and the key that proves the invitation, `psk` = HMAC-SHA256(secret, "psk").

After `#m=` stands the same for another place on the same phone (its home screen, or a new address of the page). It works once and for a day. Nobody is asked again, but the window on the PC tells that it was used.

### The number and the password

They bring the device an invitation that needs no question, good for two minutes.

A PC asks for its number in its `hello` to the introduction service: `{"t":"hello","ver":…,"slots":[…],"number":true,"open":BOOL}`. The answer has it: `{"t":"hello","number":"482913605"}`, always the same one for the same hub. `open:false`: it has one, but takes nobody this way.
A service that gives out no numbers leaves it out.

Whoever has typed a number opens a line to `/2/NUMBER` at the service. The PC hears him on its own line, as `{"t":"letter","from":"#…","slot":"number","m":…}`. What they say goes as with the [six digits](#the-six-digits), with these differences:

- The starting point comes from SHA-256(`cookimote password 1\nNUMBER\nPASSWORD\nI`), the password without spaces and dashes, in Unicode's form NFC. `K` = HMAC-SHA256(`x`, `cookimote password 1\n\n` | A | B).
- The service only passes on `a` and `p`, one each, and closes the line after the answer to `p`.
- `{"no":"code","s":SECONDS}`: number or password is wrong, and for so long nobody may try. `{"no":"wait","s":SECONDS}`: nobody has looked at it yet, because somebody was wrong before.
- If nobody is there the service answers itself, with a random `b` and then `no`. So `away` never comes here.

While somebody at the PC is asked about a QR code from outside, `{"wait":true,"number":NUMBER}` says that the password will do as well.

At the address at home `GET /id` has the address of the little page as `door` if the PC can be reached by its number.

### The six digits

A PC without a number shows them, and every PC before 3.3. They bring the phone an invitation, good for two minutes. For that the PC holds a second line to the introduction service for as long as its window shows a code, in a **room** that follows from the first two digits: its hub key is the text
`cookimote-code-NN`, the slot base64url of the first 16 bytes of SHA-256(`cookimote-code-NN-slot`). What they say to each other there is the JSON below, not sealed, as the content `m` of a `letter`. (Binary values as base64url.)

1. Both make the same starting point of P-256 out of the digits: the one whose first coordinate is SHA-256(`cookimote code 1\nDIGITS\nI`), with the smallest I = 0, 1, 2 … for which there is one; of the two the one whose second coordinate is even.
2. Phone: `{"v":1,"a":A}`. `A` is the first coordinate (32 bytes) of the starting point times a random number of its own.
3. PC: `{"b":B}`, made in the same way.
4. Both lift the other's half to a point and multiply it with their own number. With `x` = the first coordinate of the result, `K` = HMAC-SHA256(`x`, `cookimote code 1\nNN\n` | A | B).
5. Phone: `{"p":P}` with `P` = HMAC-SHA256(K, "phone"): it knows the digits.
6. PC: `{"i":I}`, which nobody else can open: AES-128-GCM with the first 16 bytes of HMAC-SHA256(K, "key") as key and the first 12 of HMAC-SHA256(K, "iv") as nonce. In it stands `{"i":TEXT,"pc":NAME,"mate":N}`; `TEXT` is what would stand after `#i=`, and `mate` is for [another PC](#from-one-pc-to-another).

Instead of 3 or 6 the PC may answer `{"no":"code"}` (wrong or too old) or `{"no":"wait","s":SECONDS}`. `away` from the introduction service means that no window shows a code with these two digits. Several may be about it at the same
time, each with numbers of its own, and who does not go on within twelve seconds is forgotten. The first right `P` uses the code up, and after the first wrong one the window shows another code, so that nobody has more than one guess at any of them.

### Letters

Letters go through the introduction service, a WebSocket at `wss://SERVICE/1/HUB` for the PC (with the header `X-Cookimote-Key: HUB KEY`) and `wss://SERVICE/1/HUB/SLOT` for a phone.

| | |
| --- | --- |
| PC says | `{"t":"hello","ver":VERSION,"slots":[…]}`, `{"t":"letter","to":N,"m":LETTER}`, `ping` |
| PC hears | `{"t":"hello"}`, `{"t":"unsafe"}`, `{"t":"letter","from":N,"slot":SLOT,"m":LETTER}`, `pong` |
| Phone says | `{"t":"letter","m":LETTER}` |
| Phone hears | `{"t":"letter","m":LETTER}`, `{"t":"away"}`, `{"t":"busy"}` |

`away` means: the PC is not there, or there is none, or it does not know this slot. Nobody learns which.

A letter is sealed with HPKE (RFC 9180: DHKEM(P-256, HKDF-SHA256), HKDF-SHA256, AES-128-GCM) in mode *Auth*, base64url of `enc (65) | ciphertext`.
`info` is `cookimote remote 1`, `aad` is `KIND\nHUB\nSLOT`, the text is JSON.

| Kind | From | Text |
| --- | --- | --- |
| `offer` | phone | `{"v":1,"min":1,"n":N,"sdp":…}`. Who has screens of his own, and not the page from the PC, adds `"talk":{"v":3,"min":3}`: the versions of the conversation. |
| `join` | phone with an invitation | the same and `"name":…,"tablet":…`. Mode *AuthPSK* with `psk` and `psk_id` = `invitation`; the phone's public key (65 bytes) stands in front of the letter. |
| `more` | phone | `{"n":N,"also":["candidate:…"]}`: addresses that were found later. For a `join`, the public key stands in front here too. `{"n":N,"stop":true}`: a request is taken back. |
| `offer` | phone that was taken off the list | `{"v":1,"min":1,"n":N,"beg":true}`: it asks to be let in again. |
| `answer N` | PC | one of the answers below; `N` is the number of the letter it answers |

`n` has to be larger than in any letter before (milliseconds since 1970 do). A letter with an old number, or one that does not open, is not answered at all.

Answers, each with `v`: `{"sdp":…}`, with `"slot":…,"new":BOOL` if the phone has just been let in; `{"also":[…]}` after it; `{"wait":true}` after that, while somebody at the PC is asked, who has to see the same
four digits (the first four bytes of SHA-256(letter) as a number, big end first, modulo 10000); `{"no":"used"|"refused"|"gone"}`; `{"no":"old","who":"phone"|"pc"}`.

A phone that was taken off the list hears `gone` whenever it comes, for 90 days. To a request it hears `{"wait":true}` at once, while the window asks with the same four digits, and then `{"yes":true}`: from now on its old slot and key are good again, and it comes
with an ordinary `offer`. Or `{"no":"refused"}`, which stays like that, or `{"no":"late","ms":N}`: nobody answered, or it is too soon to ask again. A PC of version 3.0 or 3.1 knows nothing of requests and answers `gone`.

### Connection

An ordinary WebRTC connection without sound or picture. The phone offers it with three data channels, in order and complete: `talk`, `screen`, `asks`. Nothing is sent before all
three are open. Then the PC sends the first message (below, without `h`, with `"road":"near"|"far"`, and with `v` and `min` as in the greeting at home).

- `talk`: a message longer than 16000 bytes comes in parts. Every part but the last begins with U+0001, the last one with U+0002.
- `screen`: a picture comes in pieces of up to 16000 bytes. The first byte is 1 in the last piece and 0 before.
- `asks`: see [requests](#requests).

## From one PC to another

A PC that controls another one is to it what a phone from afar is, at home as well: it sends the same letters, has the same three channels and says the same things. It has screens of its own, so `talk` stands in its letters, and besides
**`"mate":3`**: the number of what only PCs say to each other. Whoever leaves that out is older than 3.3. If the numbers are not the same, the answer is `{"no":"old","who":"phone"|"pc"}` (`phone` is the side that came).

### Pairing

Only what somebody has typed brings a PC to another one: number and password, or the six digits. It goes one way: the PC on which they were typed can come to the other one afterwards, and that one not to this. It comes with the invitation as a phone does, with `mate` in its `join`. Once the PC
has let it in, they talk in messages with `"t":"mate"`, on `talk`:

1. The one that typed: `{"name","pc","hub"}`: its public key and its hub, by which it is known again if the other PC types its number one day.
2. The other one: `{"name","at":[…]}`: its addresses at home (`192.168.1.5:80`). Its hub and its key are those of the invitation, the slot stood in its answer to the `join`.
3. The other one: `{"keep":true}`. The one that typed writes everything down and says `{"kept":true}`; only then the other one does so too, and ends with `{"done":true}`.

Before `"mate":3` one such conversation made both ways at once. PCs that were paired like that keep both.

If it breaks before `kept` has arrived, the first one does not know whether the other has written it down. It buries that slot, as if it had been on the list, and the other PC hears `gone` when it comes the first time.

### Letters

| Kind | Text |
| --- | --- |
| `offer` | as from a phone, and `"mate":3`. `"take":true`: whoever controls that PC now has to go, because somebody wants that |
| `offer` | `{…,"carry":true}`: only for files, see [below](#files-between-two-pcs). None of the three answers below comes to this |
| `offer` | `{…,"look":true}`: only the question whether it is there. Answer: `{"here":true,"mate":3}`, or `{"no":"gone"}` |
| `offer` | `{…,"gone":true}`: we have taken you off our list. No answer; it is off there as well then |

A PC is controlled by one other PC at a time, and not at all while it controls one itself. So there are three more answers: `{"no":"busy","who":NAME}` (another PC has the place), `{"no":"managing"}`, and `{"no":"same"}`: both have called each
other at the same moment, and the call of the one with the smaller hub goes on.

### Letters at home

If the other PC was in the same house the last time, the letters go there straight away, and only if nobody answers within a second to the introduction service as well. The door is a part of the web server at home:

    GET /letters/HUB/SLOT HTTP/1.1
    Upgrade: cookimote
    Connection: Upgrade

If nobody is at the last address any more, the PC asks the network for `cookimote-ID.local` (multicast DNS), with ID = the first six bytes of SHA-256(hub) in hex: every PC also goes by this name. Whether it is the right one its answer shows, not the
name.

After `101` each line is one letter, in both directions, without anything around it. It takes no more than the service: twelve letters on a line, 16,000 characters each, and eight lines at once, four from one address. On a network that is not
trusted, or with another hub, the answer is 404. A letter that does not open gets none. No web page can knock there: a browser does not ask for this kind of connection.

## The conversation

The phone speaks at least once a second (`p`). After three seconds of silence the PC lets go of every key and button, after 24 the connection ends.

### Short messages from the phone

The first letter says what it is; numbers are written as decimals.

| Message | Meaning |
| --- | --- |
| `mDX,DY` | move the pointer by so many points |
| `aX,Y` | put it at this place of the monitor (0…1) |
| `wDY,DX` | turn the wheel; 120 is one notch |
| `cB` | click; B is `l`, `r`, `m`, or `x` and `y` for the buttons that go back and forward |
| `bB1`, `bB0` | press and let go of a button |
| `TKs,x,y;…` | touch: K is `d` (down), `m` (moves), `u` (up), `c` (does not count); s counts the fingers, x and y are 0…1 |
| `kMODS,KEY` | a key, with any of `c` `a` `s` `w` held (Ctrl, Alt, Shift, Win): `kcs,esc`, `k,enter`. Keys: `a`…`z`, `0`…`9`, `f1`…`f12`, `esc` `tab` `enter` `back` `del` `space` `ins` `left` `up` `right` `down` `home` `end` `pgup` `pgdn` `prtsc` `menu` `win` `ctrl` `alt` `shift` `plus` `minus` `mute` `voldn` `volup`; `play`, `next` and `prev` go to the player on the phone's screen. |
| `KCODE,1` `KCODE,0` | a key of a real keyboard goes down, comes up. CODE is where it is, as `event.code` has it: `KeyA`, `Digit1`, `ArrowLeft`, `AltRight`. If it is held it comes again and again, and the PC does nothing by itself |
| `KCODE,1,VK` | the same, but what counts is what it means on the keyboard at this end: `KeyQ,1,65` is the A of a French one. VK is Windows' number for that |
| `K` | let go of all of them |
| `LCN` | Caps Lock and Num Lock as they are at this end, 1 or 0 each: `L01`. The PC brings its own into the same state, now and before every key |
| `tTEXT` | type this |
| `rN,TEXT` | take back N letters, then type this |
| `pN,MS` | is anybody there? The PC sends the same back at once. MS is how long that took last. |
| `fID` | this picture is on the phone's screen now |
| `VN`, `Vm` | volume of the PC 0…100, sound off or on |
| `Pplay` `Pnext` `Pprev` `Pfull` `Pintro` `Ppage,X` | the player. `Pintro` skips the intro of an episode, on the pages that can do that. X: one of those that `now` names in `page` |
| `Pseek,MS` `Pskip,MS` `Prate,X` | go to a place, on or back, speed 0.25…4 |
| `Pmix,0\|1` `Ploop,0\|1\|2` | in any order; again: not, one, all |
| `Psub,X` `Plang,X` | subtitles and language: a number from the list, `n` for the next, `-1` for none, `t` for on and off |
| `Psrc,ID` | the player that counts from now on |
| `Pouts` | which outputs and programs there are; answered by `outs` |
| `Pout,ID` `Papp,N,ID` `Papp,m,ID` | another output, the volume of one program, its sound off or on |
| `BREMOTE,BUTTON` `BREMOTE,BUTTON,TEXT` | a button of a [remote](remotes.md) was pressed, or something was typed into its field. What that does only the PC knows For `files` it is `open,LIST.N`, `up`, `top` or `more,LIST.FROM`, with numbers that the PC has given out: a path is never taken, and only [shared folders](remote.md) can be seen |
| `Gk,BUTTONS,LX,LY,RX,RY` `Gx,…` `G` | the phone as a [gamepad](#the-gamepad): all of it as it is now; put away |

### JSON messages from the phone

| Message | Meaning |
| --- | --- |
| `{"t":"view","on":true,"v":N,"r":[x0,y0,x1,y1],"w":W,"h":H,"q":0\|1\|2,"free":BOOL}` | [the live screen](#the-live-screen); `"on":false` ends it |
| `{"t":"keyboard"}` | which layout does your keyboard have? Answered by `keyboard`, now and whenever it changes |
| `{"t":"mark","n":N}` | remember this moment as `N`, a number that only goes up: later on somebody asks whether anything has been copied since (`GET /clip?since=N`). The last eight are kept |
| `{"t":"leave"}` | goodbye. Without it the PC only notices after a while that nobody is there any more |
| `{"t":"mon","i":N}` | the monitor that touches, pictures and `a` belong to |
| `{"t":"open","i":N}`, `{"t":"link","u":URL}` | open a favourite, open an address (http and https only) |
| `{"t":"favs","l":[{"name","url","icon"}…]}` | the favourites, all of them |
| `{"t":"lang","v":…}`, `{"t":"skin","v":…}`, `{"t":"name","v":…}` | language and theme of everything, the name of this phone |
| `{"t":"power","do":D,"min":N}` | `sleep`, `hibernate`, `lock`, `signout`, `off`, `restart`; `timer` shuts down after N minutes; `cancel` takes it back |
| `{"t":"boards","lang":L}` | which remotes are there, in this language |
| `{"t":"board","id":ID,"to":NAME}` | this remote can be seen now, or none (`""`). `to`: the program that somebody has chosen, where several are open |
| `{"t":"menu","v":BOOL}` | the menu can be seen, so tell what fits the program in front |
| `{"t":"own","do":D}` | the remotes that somebody makes on a phone. `read` with `id`, `open`: programs that are open, `programs`: all of them, `save` with `b`: `{id,name,exe,app,buttons:[{name,kind,what}]}`, `remove` with `id` |
| `{"t":"pad","do":D}` | `open`: what its buttons press; `keys` with `keys` `{BUTTON:KEY…}`, `reset`, `speed` with `v` 0…100: to have it otherwise |
| `{"t":"devs"}`, `{"t":"remove","id":…}` | the paired devices, take one off the list |
| `{"t":"file","id":ID,"do":"got"\|"back"\|"no"}` | what has become of [files from the PC](#files-from-the-pc): this phone has all of them, not now after all, it does not want them |
| `{"t":"wider"}` | only by the address at home: an invitation to the page that works everywhere, see `invite` |
| `{"t":"move"}`, `{"t":"icon"}`, `{"t":"home"}` | only by the page on the internet: an invitation for the same page at another address, one for an icon on this phone, a key for the address at home |
| `{"t":"agent","v":USER AGENT,"home":BOOL}`, `{"t":"oops","l":[[SECONDS AGO,TEXT]…]}` | for the log on the PC: what the phone is, what went wrong on it |

### The first message

`{"t":"ok", …}`: `pc` its name, `ver` and `build`, `id` of this run, `addr` its addresses, best first, `ports` where its web server listens (`addr` has the first of them), `mons` its monitors `[{w,h,name,main}]`, `favs`, `lang`, `skin`, `power`, `boot` (after a restart Cookimote
comes back by itself, `""`, once somebody has signed in, `ask`, or not at all, `hand`), `touch` (whether touches work), `me` `{id,name}`, `files` (what the PC has for this phone, see [below](#files-from-the-pc)), `new` (it is on the list since just now), `wide` (whether the PC can be reached over the internet right now), `road` and `icon` (by the page on the internet only; `icon`: it came with the invitation for an icon, and nothing but `agent` with `home` true counts until that is there).

### Messages from the PC

| Message | Meaning |
| --- | --- |
| `cX,Y,SHAPE`, `c`, `ch` | where the pointer is (0…10000) and which shape it has; not on this monitor; hidden on purpose, as in a film |
| `{"t":"shape","id","w","h","x","y","d"}` | a new shape: size, the point that counts, base64 of RGBA |
| `{"t":"now","on":true, …}` | what is playing: `src`, `app`, `title`, `by`, `album`, `play`, `pos` and `dur` in ms, `rate`; what it can do: `seek`, `skip`, `next`, `prev`, `rates`, `full`, `intro`; `page`, what only the page in the browser has (`slower`, `faster`, `wide`, `mini`); `mix`, `loop` (null if not); `subs` and `langs` (null, `{"off"}`, `{"step","off"}` or `{"l":[names],"i":N,"off"}`); `art` the path of a picture or `""`; `hint`; `list` of all players `[[id,app,title]…]` |
| `{"t":"now","on":false,"web":BOOL}` | nothing; `web`: a browser is in front, and the keys of video sites go there |
| `{"t":"vol","v":N,"m":BOOL,"d":DEVICE}` | volume; `v` null if there is no output |
| `{"t":"outs","l":[[id,name]…],"cur":ID,"apps":[[id,name,volume 0…100,sound off]…]}`, `{"t":"outbad"}` | outputs and programs with sound; a change did not work |
| `{"t":"power","p":{"do","timer","left"}\|null}` | what is about to happen, in how many ms |
| `{"t":"opened","ok","name"}` | whether a favourite or an address was opened |
| `{"t":"barred"}` | a window of an administrator is in front, and Windows drops what the phone sends there |
| `{"t":"shut","v":"lock"\|"ask"\|""}` | the lock screen or the question for an administrator's permission is there: nothing gets past it from a phone |
| `{"t":"noscreen","why":W}` | the screen cannot be captured right now: `lock` and `ask` as in `shut`, `none`: there is no monitor at all, as with the lid closed. Empty: nobody knows |
| `{"t":"keyboard","v":LAYOUT}` | the layout of the keyboard in the window that is in front: four hex digits as Windows counts them, `041f` is a Turkish Q. Empty if nobody knows. If it is the same at both ends, a key can go as it is; otherwise letters go as text |
| `{"t":"came","l":[{"name","at"}…]}` | these devices got in with the number and the password. Whoever was away has them in `ok`, as `came` |
| `{"t":"boards","l":[{"id","text","icon","group"}…]}` | the remotes, in the order of the menu |
| `{"t":"own", …}` | the answers to that: `b` one of them, `open` `[[exe,name]…]`, `programs` `[[number,name]…]` or null while the PC still looks, `saved` true or false |
| `{"t":"pad","keys","speed","xbox"}` | what the buttons press, for all phones; whether this PC can show games a pad, null while it is being tried |
| `{"t":"pad","on":"k"\|"x","n"}`, `{"t":"pad","no":W}` | it plays, `n`: as which player; it does not: `taken` another device has the keyboard, `full` four players are there, `none` this PC cannot do it |
| `{"t":"started","ok","name"}`, `{"t":"win","ok":false,"do"}` | whether a program was started; a window that did not do what it was told |
| `{"t":"items","id","of","from","items":[…]}` | more of a long list on a remote, after `B…,more,LIST.FROM`. A row `list` with `all` has more than it brings; `of` is its number |
| `{"t":"board","id","to","head","all","on","rows"}` | what stands on the open one right now: the program its buttons go to, or `head` if there is none; `all` of its programs that are open; whether that one is at it; the rows as in [remotes.md](remotes.md#rows). It comes again whenever something about it changes |
| `{"t":"fits","id","name"}` | this remote fits the program in front. Without `id` none does |
| `{"t":"missed","name"}` | the program did not come to the front, so nothing was pressed |
| `{"t":"mons","l":…}`, `{"t":"favs","l":…}`, `{"t":"lang","v":…}`, `{"t":"skin","v":…}`, `{"t":"boot","v":…}`, `{"t":"me","name":…}` | one part of the first message has changed |
| `{"t":"road","v":"near"\|"far"}` | the phone came home, or left |
| `{"t":"wide","v":BOOL}` | the way over the internet has come or gone |
| `{"t":"invite","u":PAGE,"n":N,"i":COVERED}` | the answer to `wider`. The address is `PAGE + "#i=" + text`, with `text` = `i` xor `hmac(cover, "invite:"+n)` in blocks of 32 bytes; from the second block on the text is `"invite:"+n+":"+block`. |
| `{"t":"files","l":[…]}`, `{"t":"sent","id":ID,"p":0…1}` | [files from the PC](#files-from-the-pc): all there are for this phone, and how much of some has arrived |
| `{"t":"devs","l":[{"id","name","tablet","on","seen"}…],"me":ID}`, `{"t":"home","k":KEY}`, `{"t":"move","i":TEXT}`, `{"t":"icon","i":TEXT}` | the answers to the messages of the same name |
| `{"t":"iconed"}` | such an invitation was used just now |
| `{"t":"bye","why":"sleep"\|"off"\|"restart"\|"failed"}` | the PC is about to go away; `failed`: it stays after all |
| `{"t":"no","why":W}` | then the connection ends, and nobody should come back by himself. `gone`: taken off the list. `faroff`: this version is no longer safe from outside. `cut`: somebody at the PC has ended it. `taken`: another PC controls it now, `who` says which |

### The gamepad

The phone sends the whole state every time, at most once for each picture of its screen, and about seven times a second while nothing changes. After half a second without a word the PC lets go of everything.

`BUTTONS` is a number with a bit for each: A, B, X, Y, LB, RB, LT, RT, L3, R3, View, Menu, up, right, down, left, the first one is 1. The sticks go from -1000 to 1000, to the right and down.

- `k`: keys and mouse. The buttons press what `gamepad.json` says, by the place of a key on the keyboard (scan codes), because that is what games go by. The left stick is W, A, S and D. The right one moves the mouse, and the PC goes on moving it as long as
  the stick is held. One device at a time.
- `x`: a pad that games take for a real one, by the InputInjector of Windows. No driver is installed. Up to four devices, each its own player. It lives in a small process of its own (`src/win/pad.rs`).

A key is called as web standards call its place (`KeyW`, `Space`, `ArrowUp`), a button of the mouse `@left`, `@right`, `@middle`, the wheel `@up` and `@down`, and nothing at all is `""`.

## Files from the PC

Somebody chooses files on the PC, for one device. `{"t":"files","l":[…]}` is everything there is for this phone, the newest first. It comes whenever something has changed. A phone cannot ask what else there is on the PC.

| In each | |
| --- | --- |
| `id` | its number |
| `f` | the files, `[[name, bytes, type]…]`. Without the folders they are in. |
| `size` | all of them together |
| `s` | `wait`; `go`: some of it has been fetched; `there`: all of it has arrived (if a browser fetched it by itself, it can do so again for five minutes: some ask twice); or why it cannot be had any more: `gone`, `changed`, `cloud` |
| `asked` | it was on the clipboard, and this phone has asked for that (`GET /clip`) |
| `k`, `n` | the key in the address below: `k` xor `hmac(cover, "files:"+n)`, in blocks like `invite`. By the page on the internet it is not covered, and `n` is empty |
| `at` | by the page on the internet: where the PC is at home, `http://…`. Otherwise null |

There are two ways to fetch them.

- **In pieces**, whichever way the phone came: `GET /get?id=ID&i=N&from=BYTE&n=BYTES`, for file number N, counted from 0, and at most 1 MB at a time. With `&look=1` it is fetched in advance and does not count as taken. `GET /thumb?id=ID&i=N`
  is a small picture of a photo or a film. The phone says `got` once it has everything.
- **By the browser itself**, at home only: `at + "/get/" + key + "/" + N + "/" + any name`, as large as it may be, and in parts (`Range`) if it goes on after a break. `all` instead of N: all of them in one zip file. `?see=1` shows a photo,
  `?keep=1` is for Safari, which shows a PDF in the place of the page unless its kind is unknown, `?page=1` is a small page that leads to the file. The address opens nothing else, works for this phone alone and for a day at most.

409: the PC is still getting it from the cloud, or another connection carries it already (`goes`, only between two PCs). 423: another program holds it, so try again. 404 and 410: it is over.

## Files between two PCs

Either of them can have something for the other, whichever of the two has called. What the one that was called has comes as above: `files` says what there is, and the caller fetches it in pieces and says `got`. What the
caller has goes the other way with `POST /up`, which between two PCs has some more to say, so that a large file can go on where it was when the connection broke:

| | |
| --- | --- |
| `GET /up?k=KEY&all=BYTES` | how much of it is there already: `{"at":BYTES}`. Or `{"name":NAME}`: all of it, and this is what it is called there. `KEY` is new with everything that is sent |
| `POST /up?n=NAME&k=KEY&all=BYTES&from=BYTE` | the rest of it. Answered by `{"name":NAME}` once it is complete. 409: it belongs elsewhere, `at` says where. 507: the disk is full |
| `POST /up?k=KEY&drop=1` | nobody wants it any more. What is there of it is thrown away |

Half a file waits for a quarter of an hour, under a name that nobody takes for a file. It gets its own once it is complete.

If neither of the two has a window with the screen of the other, whoever has something calls all the same, with `"carry":true` in the letter. Such a connection is there for files and for nothing else: the first message only says what the PC is
called and what files it has, everything else that is said there does not count, nobody's place is taken by it, and no sign appears. A connection for a window puts an end to it, and takes over what it carried.

## The live screen

`view` asks for a part of the monitor (`r`, 0…1), in a size (`w`, `h`) and quality (`q`). The PC then sends whatever has changed, as JPEG pieces. One binary message, numbers with
the big end first:

| Bytes | |
| --- | --- |
| 4 | `v` of the `view` it belongs to |
| 4 | number of the picture, counting up |
| 2 × 8 | width and height of the whole picture; x, y, width, height of the part of the monitor it shows, in pixels; number of pieces; JPEG quality |
| per piece: 2 × 4, 4, … | x, y, width, height in the picture; length; the JPEG file |

The pieces are drawn over the picture before. The size may change at any time: then everything comes anew. As soon as a picture is on the screen the phone says `fID`: that is how the PC
knows how much the way can carry. What stands still is sent once more in fine quality.

From afar the PC is careful, because somebody may pay for every megabyte: it sends no more than the quality allows (250 or 600 KB a second), leaves 30 ms between two pictures and makes them smaller. `"free":true` in `view` says
that nobody pays. Then the only limit is what the way carries, and the quality goes down when that is not enough and up again when it is.

## Sound

What goes to the loudspeaker of the PC, for whoever asks for it. No microphone is ever part of it, and neither the loudspeaker nor its volume changes. At the PC's own address at home there is no such way.

Whoever wants to hear it opens one more data channel, `sound`, with `ordered: false` and `maxRetransmits: 0`, once the other three are open; closing it ends it. Nothing depends on this channel, and as long as the
PC is silent nothing comes. The PC says on `talk` how it is packed, first and whenever that changes: `{"t":"sound","n":N,"codec":CODEC,"rate":48000,"ch":2}`. In the same house `CODEC` is `pcm-s16` (as it is, 16 bits, small end
first, both channels in turns), from afar `mp4a.40.2` (AAC), with `d`, what the head of a file would say about it (base64url). A PC that has nothing to pack it with says `{"t":"sound","no":"pack"}`
instead and sends nothing until both are in one house.

A packet is `N (1 byte) | place (4 bytes, big end first) | data`. `N` is the number from the message above; packets with another one do not count. The place counts the values of one channel since the beginning, silence included: 240 are in a
packet as it is, 1024 in one of AAC. One that gets lost is not sent again.

## Requests

| | |
| --- | --- |
| `POST /up?n=NAME` | a file; answered by `{"name":NAME IT GOT}`. 507: the disk is full. 411: it did not say how large it is. |
| `GET /clip` | the clipboard of the PC. The first byte says what follows: `t` text (UTF-8), `i` a PNG picture, `n` nothing, `f` files, and the `id` under which they come as [files from the PC](#files-from-the-pc), `b` it is too large (more than 1 MB of text or 20 MB of picture; its size follows as text), `s` it is marked as a secret: `GET /clip?sure=1` gives it all the same |
| `GET /clip?since=N` | whether anything has been copied on the PC since the moment `N`, see `mark`: `y` or `n`. With `&wait=1` it waits for that, up to three seconds: a program that has just been told to copy something needs a moment |
| `POST /clip?k=t` or `k=i` | puts text or a PNG picture there. With `&secret=1` it is marked as a secret there as well |
| `GET /art?v=PATH` | the picture that `now.art` names |
| `GET /get?…`, `GET /thumb?…` | [files from the PC](#files-from-the-pc) |
| `GET /theme/…` | files of the themes |
| `GET /` | the page itself. From afar it is packed with gzip, or with `?plain=1` as it is. |

At home these are HTTP requests to the same address, with the token of the connection as `s=TOKEN` in the query. Without it there are only the page and the files of the themes; the
clipboard and files answer 403, and there is no picture (404).

From afar they go through the channel `asks`. Each message is `number (4 bytes) | kind (1 byte) | data`; the phone counts the number up.

| Kind | From the phone | From the PC |
| --- | --- | --- |
| 0 | JSON `{"p":PATH AND QUERY}`, and `"size":N` if something is handed in | JSON `{"code":200,"kind":TYPE,"size":N}` |
| 1 | the next piece, up to 16000 bytes | the next piece |
| 2 | it is not wanted any more | |
| 3 | | how many bytes have been written down, as text. The phone never sends more than 1 MB beyond that. |
