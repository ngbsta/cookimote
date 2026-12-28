# From anywhere

How a phone reaches the PC, at home and from another network, how one PC reaches another, and what keeps everybody else out.

**A device that is paired can use the PC from anywhere, with everything it can do.** There is no switch for that and no permission of its own. Whoever should not have it any more is taken off the list
*Devices*, in the window on the PC or on any other paired phone. It is out at that moment, and gets in from nowhere. So: if a phone is lost, take it off the list. It can only ask to come back, and
then the window asks you. The access password is a key of its own: whoever knows it can add a device, also one that was taken off. If somebody knows it who should not, change it in the settings; the window reminds you of that. Removing all pairings makes a new one.

## The idea

There is no server in the middle. The phone and the PC talk directly to each other (WebRTC data channels), encrypted from end to end. Two small things on the internet help them to find each other,
and both can be had for nothing:

- **The little page** (`door/`, at [cookimote.github.io](https://github.com/cookimote/cookimote.github.io), on GitHub Pages) is what the phone opens. It knows how to reach the PC, and the real page then comes from the PC itself.
- **The introduction service** (`signal/`, on Cloudflare) passes a handful of sealed letters from one to the other. After that it is out of it. It also gives every PC its number, and keeps for good which
  hub a number belongs to. That is all it keeps: no names, no addresses, no passwords, and nothing about who has met whom.

Two public STUN servers tell the PC and the phone their own address as others see it. There is no relay (TURN): if two networks do not let a direct connection through, there is none, and the phone says
what can be done about it.

It is the same at home: the code in the window leads to the little page, and the introduction service brings the two together there as well. Then they talk directly within the house, and nothing of that
leaves it. That way there is one code, one page and one icon, and the phone does not have to notice where it is.

If the PC has no internet, or the introduction service does not answer, the address in the home network works as it always did: the window then shows a code for that, and the page on the phone leads there with one tap.
That works at home only.

The camera of a phone opens the QR code in its browser, and an icon on the home screen hears nothing of that. So *New connection* on the little page reads the code itself: with the camera, or from a photo if the page gets none. What is in the code is
treated like a link that somebody opens. The pictures stay on the phone, and the camera is only asked for when somebody presses *Scan the QR code*. The address in the home network has no https, and without that no browser gives a page the camera.

Beside the QR code the window shows the number of the PC, nine digits that never change, and its access password. They are for a phone that cannot come by its camera, and for another PC. Both are typed on the little page, or in the window of the
other PC, and let it in from anywhere without a question. The page at the address in the home network leads there, because a browser gives a page without https no help with keys.

As long as the introduction service gives out no numbers, or without the internet, the window shows six digits instead. They work as they did up to 3.2: in the house they are enough, from anywhere else the window asks.

## One PC and another

With another PC it is the same way, only that there is no little page: the window of Cookimote on the one PC does what the page does on a phone, with the same code ([layers.md](layers.md)). It speaks to its own program, and that carries the sealed letters. If the
two were in one house the last time, it brings them straight to the web server of the other PC, also when the router has given that another address meanwhile. So at home two paired PCs find each other without the internet and without the introduction service. Only the first pairing needs both.

- **One way.** Whoever types the number and the access password of a PC can control that one. It cannot control the PC where that was typed: for the other direction the same has to be done there. A PC that comes shows with its keys that it is the one it says it is,
  so nobody takes the place of another one on the list. Whoever takes the other PC off his list ends it on both sides, as soon as the other one hears of it.
- **One at a time.** A PC is controlled by one other PC, and it cannot be controlled while it controls one itself. Whoever finds the place taken sees who has it, and can take over: that has to be pressed twice. Phones are not concerned.
- **It shows.** As long as another PC is in control, a small sign stands on top of everything on the PC that is controlled. It says who that is and has a button that ends it, and it is in the picture that the other side sees, too. Then the other PC does
  not come back by itself.
- **It does not go to sleep meanwhile**, and neither does its screen. When the session is over, what is set in Windows counts again.

## What each part can see

| | sees | does not see |
| --- | --- | --- |
| Introduction service | the internet addresses of both, when they look for each other (at home as well), how long the letters are, a random name for the PC and for each phone | names, keys, addresses in the home network, what is typed, clicked, copied or shown |
| Little page (GitHub) | that somebody with this internet address loaded a page | which PC, and everything else |
| STUN servers | the internet addresses | everything else |
| Internet providers in between | that the two exchange encrypted data, and how much | what it is |

Nothing is counted, measured or kept.

## Whom it is meant to keep out

People who are not in the house. Phones that were let in are trusted, and so is whoever sits at the PC.

**No open door.** The PC opens no port and asks no router to do so. It holds one outgoing connection to the introduction service. Sockets for the direct connection
exist only while a phone that has proved itself is looking for the way or using it, and what does not come from there is dropped unread.

**No answer to strangers.** Everything begins with a letter that is sealed for this PC and shows which key wrote it (HPKE, RFC 9180, in its authenticated mode). A letter that does not open, comes from an unknown key
or was seen before gets no answer, nothing else happens, and no WebRTC code runs. The introduction service gives a stranger the same reply whether there is a PC or not.

**One question, and only when it is needed.** The QR code in the window works once and for five minutes. It stands in the room for all to see, and a copied link can get into other hands, so it is only enough by itself for a phone that is
in the house. Otherwise the window asks and shows four digits, the same as on the phone.

Whether it is in the house is not something the phone may say. The PC looks: at least one packet has to come from an address on the same cable or Wi-Fi, on a network that was said to be one's own, and not from the router (which speaks
for all the world outside). Then the PC asks at exactly that address, with the password from the sealed letter, and only an answer from there that is signed with it counts. A VPN, a common internet address or a common range of IPv6 addresses are not enough: then
it asks. Until that is decided, what the phone says is kept unread, not even the encryption begins.

A phone that is connected at home by its address there gets the invitation over that connection, covered with its own key.

**The number finds the PC, the password lets in.** Whoever has both is in, from anywhere, and nobody is asked. So everything depends on the password. The first one is made up by the program: twelve letters and digits, 69 bits. Whoever chooses one needs at
least ten characters, and what is easily guessed is refused. It is locked with Windows' own protection (DPAPI) and only shown in the window when somebody asks for it. This way can be switched off, and then only the QR code is left.

It is never sent, nor is anything on which a list of passwords could be tried, now or later: it is the secret of a key exchange made for that (CPace), in which each side has to show the other that it knows it. The number is a part of it, so the same password on two PCs
does not show. Whoever listens learns nothing, and neither does whoever runs the introduction service. Whoever talks to the PC, or takes its place, has one guess each time. After a wrong one nobody may try for 5 seconds, then 15, 30, a minute, and so on up to an hour, and that is only forgotten
after a day or with the right password. So it takes a year for some 9,000 guesses. The PC counts by itself; the service counts too, but the PC does not rely on it (`tests/test_number.py service`). Devices that are paired already come another way and never notice.

A wrong password, a number that nobody has, a PC that is off and one that has switched this way off are answered in the same way: the service plays a PC that is not there, with the same steps and after about the same time. So nobody finds out which numbers exist.

A device that came in like that has its name on the list, an entry in the events and a notice of Windows, and every paired phone says so, also those that only come later. A new password throws nobody out: what is on the list stays there until somebody takes it off.

**Six digits only find the PC.** They can be guessed, so by themselves they let nobody in. The right ones bring the phone the same kind of invitation that a QR code carries, and then everything is as above: in the house it is let in, from anywhere
else the window asks. The two look for each other in one of a hundred rooms at the introduction service. The first two digits say in which, and anybody may enter there. The other four are never sent, nor is anything on which a list of all
codes could be tried: they are the password of a key exchange made for such short ones (CPace), in which each side has to show the other that it knows them. Whoever listens learns nothing, the introduction service included. Whoever takes the
place of one of the two has one guess, and then the window shows another code. After three wrong ones within an hour nobody may try for half a minute, then for a minute, and so on up to an hour. After a single wrong one the next phone that comes with
the right digits is asked about, even in the house. A code works once, for three minutes, and only as long as it stands in the window.

**A phone that was taken off the list may ask.** Only it can do that, with the key it had, and only when somebody presses *Request access* on it. The window then shows its old name and four digits, the same as on the phone. With a yes
it is back under that name. With a no it can never ask again, from whichever place on it, and needs a new pairing. If nobody answers, the question goes away after two and a half minutes, and the phone has to wait before the next one: half a minute,
then two, ten, an hour, six hours, a day. The PC forgets such phones after 90 days.

**The one in the middle.** The keys for the direct connection (the fingerprints of DTLS) travel in the sealed letters. Whoever runs or takes over the introduction service can keep the two apart, but cannot get between them,
read along or change anything.

**Keys that cannot be carried away.** On the phone the private key is made by the browser and never leaves it: no script can read it. On the PC it is locked with Windows' own protection for the user's account (DPAPI), and so are the keys with which it
comes to other PCs (`pcs.json`). They leave the program only for a window of its own that is just open, over an address that exists on this PC alone and with a word that is new with every start.

**The other PC is a guest here, not a master.** Whoever controls another PC opens a window onto it and nothing more: what comes back is a picture, a pointer and words. It cannot start a program here, open a file or reach another page, and its name is
shown as text, whatever is in it. A PC that comes in is held to everything that counts for a phone: an invitation that works once, waiting after wrong attempts, a question when it is not in the house, no open port.

**Letters at home.** The web server at home takes sealed letters of other PCs, on the port that it has anyway. It takes no more of them than the introduction service would, answers nobody whose letter does not open, and is shut on a network that was not said to be one's own.
It has nothing to do with web pages: no browser can knock there.

**The little page is the weak spot.** Whoever can change it can use the PCs of those who open it. So it is small, loads nothing from anywhere else (its content security policy forbids it), and is built from this repository. So it is
as safe as the account that can write to this repository. It has an address of its own, because other pages under the same one could not read the keys, but they could use them. Until 3.0 it was at
`ngbsta.github.io/cookimote`. The page there takes its phones along to the new address, so nobody has to give permission again.

**Shared folders.** The remote "Files" only sees folders that were switched on in the window of the PC (`src/shares.rs`). At first none is. A phone cannot switch them, and another PC does not see them at all.
- A phone says the number of a list that it was given and the number of a thing in it, never a name or a path. The PC then follows every link on the way and only goes on if the real place is inside the shared folder.
- Links and junctions, hidden files and those of the system are not listed. Of files only films, music, pictures and documents are, by a list of what is allowed. Playlists are not, because they can lead anywhere.
- All that can be done is to open a file on the PC, with its own program. Nothing is sent to the phone, deleted or moved.
- A folder that is switched off is gone from every phone at the same moment.

**Files from the PC.** A file goes only to the device it was chosen for on the PC. A phone hears its name, its size and a small picture, never its folder, and it cannot ask for anything else: no request takes a path. From
outside, and at home by the little page, a file travels inside the encrypted connection. What a page cannot hold in its hands goes another way, at home only, see below. The names are neither in the log nor written down anywhere.

**A lost phone.** Taken off the list it is out at once, everywhere, and so is what it had for an icon. If it asks to come back, say no: that is for good. Every other paired phone can do that too, from anywhere.

**A hole in Cookimote.** The introduction service can say that a version is no longer safe (`OLDEST_SAFE` in `signal/wrangler.toml`). Such a PC gives up its line to the internet, lets nobody in from there any more, and says where the new version is. That is all it can do:
it cannot send commands, and nothing is downloaded. At home everything goes on.

**Abuse.** One home may make 40 calls a minute, a call may carry 12 letters of at most 16,000 characters, and only the little page's own address may use the service from a browser.

### What remains

- Whoever unlocks a phone that has the permission can use the PC. That is true at home as well.
- **The link in Safari's address.** On an iPhone the address of the page always carries an invitation for an icon, see below. It works once, for one day, from anywhere, and nobody is asked. Who gets that link and opens it in a browser is not
  let in: the page says that it has expired, and the icon can still use it. But whether a page was opened from an icon only the phone itself can say. Somebody who knows how, and gets the link within that day, can
  pretend it, and is in as this phone. It would show: the window notes every use, and the real icon then says that its invitation has expired. Taking the phone off the list puts both out. So do not pass on the address while it carries
  something behind `#`. This is the price for an icon that never asks.
- A phone that comes by the plain address at home is handed the way to the encrypted page over that same connection. Somebody on the Wi-Fi at home who does not only listen but changes what passes by could take that way himself at that moment,
  and would then get in from anywhere as this phone. The window notes when a phone has gone over ("can now connect from anywhere"). It happens once for each browser, and never with a phone that was paired by the code in the window.
- Whoever is on the Wi-Fi at home, sees the code in the window and scans or types it, is paired. That was so before, too. The window lists every device.
- Whoever knows a number can keep typing wrong passwords. Then nobody gets in with the right one either until he stops, for up to an hour. The QR code goes on working, and so does everything that is paired.
- Whoever talks somebody into telling him number and password is in. No program can prevent that; the PC and the phones say who came.
- Anybody can sit in the hundred rooms where the six digits meet and be in the way there: the window then shows one code after the other, and the phone says that it cannot find the PC. The QR code and the address at home do not need them.
- The introduction service can be swamped from many addresses at once. Then nobody finds his PC until that is over, or until the next day if the free daily limit is used up. Everything at home goes on.
- Two networks that both give every partner another address do not let each other through. Many mobile networks do that, but few routers at home.
- By its address in the home network the PC speaks plain HTTP. Anybody in the same Wi-Fi who records everything can see what is typed there. That is why the PC asks once in a new network whether it can be trusted.
  By the little page everything is encrypted at home as well, with one exception: a file of more than 200 MB on an iPhone or iPad (500 MB elsewhere) is fetched by the browser itself, over plain HTTP. Its address cannot be guessed, comes over the encrypted connection,
  works for this device alone and ends when the file has arrived, is called off, or after a day. But who records the Wi-Fi while it goes by can read it.

## How a connection comes about

1. The PC says to the introduction service which slots it listens for: one for each place on a phone (its browser, its icon), one for each open invitation.
2. The little page opens a line to its slot and sends an *offer*, sealed for the PC, with its possible addresses.
3. The PC opens it, checks the key and that it is newer than the last one, opens its sockets and answers at once with its addresses in the house. What it looks like from outside it asks the STUN servers meanwhile, and says it a moment later.
4. Both knock at each other's addresses until one pair works. In the same house that is a local one, and then nothing leaves the house.
5. Three channels open: talk, pictures, requests. From here on it is the same conversation as at home ([protocol.md](protocol.md)).

The page keeps the last version of the screens that came from the PC, so it opens at once and also without the internet: then it leads to the address at home.

If the network changes or the phone wakes up, a new connection is made in the same way. It takes about a second.

### The icon on an iPhone

An iPhone keeps what a page knows apart for Safari and for the icon on the home screen, and all that an icon takes along is the address it was made from. So in Safari the address always carries an invitation for this same phone, good for
one time and for one day. The icon starts with it, gets a key of its own under the same entry on the PC's list, and never needs it again. The key that lasts never stands in the address.

It is there whether the instructions are open or not. The PC hands out the same one for half a day and then a new one, so there are never more than a few for one phone, and an icon that was made with an older one still opens until that is a
day old. As soon as an icon has used one, the page gets another. All that a phone has given out is worth nothing at the moment it is taken off the list.

What came with such an invitation has to say first that it was opened from the home screen. Until then the PC listens to nothing else it says; if it was not, the entry is taken back and the invitation waits on for its icon.

An icon that has no way to a PC, because its invitation is too old or the phone has cleared its memory, reads the QR code or takes the number and the password, and is paired where it stands. Nobody has to take it off the home screen. The instructions can be opened again in the settings of the page.

An icon that was made from the address at home before 3.2 keeps working there, and only there: an iPhone lets nobody change where an icon leads. In its settings *Add to Home Screen* opens the page from which a new one can be made. A page in a
browser goes there by itself.

## How far the free plans reach

GitHub Pages: 100 GB a month. The page and its icons weigh about 260 KB once, and after that nothing unless it changes.

Cloudflare Workers, free: 100,000 requests a day. A PC makes one whenever its line begins, and one for each code of six digits. A phone makes one for each connection, at home as well, one (and two for the number itself) for a number that is typed, and one for each other PC it knows whenever it
has to show the list of them: it asks once who is there, not again and again. A message on a line counts a twentieth, and as long as the window of the PC is
open it sends one every three minutes, because its code is a new one then. A line on which nobody says anything costs nothing. Two PCs in one house need none for a connection. In two houses it is one, and one more each time a window with a paired PC in its list looks whether that is
there: when it is opened, and then once a minute at most for as long as somebody can see it. The code in the window goes away when nobody has touched it for a quarter of an hour, and at once when it cannot be seen. Counted (`tests/measure_service.py`): a connection takes one request and two messages, a few
more if addresses are found late. A PC that is on all day, whose phone is opened 50 times and whose window is open for an hour, needs about 60 requests, so one day is enough for roughly 1,600 such PCs. With 150 times it
is enough for about 600. If it is used up, new connections by the little page wait until midnight UTC, and the address at home goes on working. Nobody pays anything: there is no card on file.

## Setting it up

1. **The page.** Settings → Pages → Deploy from a branch → `pages`, folder `/ (root)`.
2. **The service.** Cloudflare → My Profile → API Tokens → Create Token → *Edit Cloudflare Workers*. In this repository: Settings → Secrets and variables → Actions → New repository secret: `CLOUDFLARE_API_TOKEN` with the token,
   `CLOUDFLARE_ACCOUNT_ID` with the account's number. Then Actions → *Introduction service* → Run workflow.
3. **The addresses** go into `remote.json`.

`tests/real_signal.mjs` says whether the service does its work.
