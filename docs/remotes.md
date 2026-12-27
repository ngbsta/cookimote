# Remotes

A remote is a set of buttons for one purpose: giving a talk, a meeting, moving through a film library on the TV. This is how they work and how to add one.
(In the code a remote is called a board, because `remote` is already the way to a PC from afar.)

## How it works

- A remote is one file in `remotes/`. The build finds it by itself; no other file changes.
- The PC describes it to the phone, in the phone's language, and the phone draws it. The description is nothing but data: words, names of icons, numbers.
- The phone says which button was pressed, never which key. What the button does is only known on the PC. So a new remote needs no new page on the phone.
- The buttons go to one program. If that is behind another window it comes to the front first, and if it does not come, nothing is pressed.
- A button that a program cannot do is not shown for it. There is no button that does nothing.

The windows of the PC are only looked at while a phone shows a remote or the menu.

## A new remote

`remotes/reader.json`:

```json
{
  "name": "Reader",
  "icon": "lines",
  "group": "remotes",
  "place": 30,
  "programs": [
    {
      "name": "Some Reader",
      "exe": ["somereader"],
      "source": "https://example.com/help/shortcuts",
      "does": {
        "prev": ",pgup",
        "next": ",pgdn",
        "full": ",f11"
      }
    }
  ],
  "shows": [
    { "row": "keys", "wide": 2, "fill": true, "buttons": [
      { "id": "prev", "icon": "left", "look": "strong" },
      { "id": "next", "icon": "right", "look": "strong" }
    ] },
    { "row": "keys", "wide": 1, "buttons": [
      { "id": "full", "icon": "full" }
    ] }
  ]
}
```

| Field | Meaning |
| --- | --- |
| `name` | What it is called |
| `icon` | One of the icons in `web/icons.svg`, without the `i-` |
| `group`, `place` | The part of the menu: `remotes`, `pc` or `send`, and where in it: a number, the smallest first |
| `head` | What stands above the buttons if they go to no program in particular |
| `programs` | The programs it knows, see below |
| `does` | What the buttons do in whatever is in front. Without it the remote only works with its programs |
| `shows` | What stands on it, row by row |
| `clock` | How long the program has been at it is shown, and the phone's screen stays on |

Every text is a word of the language files (`web/lang`, the part `boards`). A text that is not there is shown as it is, so a remote can be tried before it is translated.

### Programs

| Field | Meaning |
| --- | --- |
| `name` | What people call it |
| `exe` | Its file, in small letters and without `.exe`. If none of the programs is open, the remote offers those that Windows can start by this name. For a program from the Store the beginning of its identity, as in `microsoft.windowscalculator` |
| `title` | For what runs in a browser: a part of the window's title, in small letters. With `exe` as well, both have to fit. `page` is the address that opens it |
| `at_it` | How one sees that it is at it, that the slides are being shown for example: the class of a window, or `full` for one that takes the whole screen |
| `source` | Where the people who make it have written down its keys. A key that is not written down anywhere does not belong here |
| `like` | Another program of this file that takes the same keys. What stands in `does` as well counts for more |
| `does` | What each button does there |

If several of them are open the buttons go to the one that was used last, and the phone can choose another.

### What a button does

A step, or a list of steps one after the other:

| Step | What happens |
| --- | --- |
| `"c,v"` | A key, with Ctrl (`c`), Alt (`a`), Shift (`s`) or the Windows key (`w`) held. The names stand in `src/keys.rs` |
| `"=Numpad7"` | The key in this place of a real keyboard, by the name that web standards have for it |
| `"'%"` | Writes what follows |
| `"{}"` | Writes what somebody has typed on the phone |
| `"@tasks"` | Opens another remote on the phone, or with `@outs` the list of sound outputs |

### Rows

| Row | What it is |
| --- | --- |
| `keys` | Buttons, `wide` of them side by side |
| `field` | Something to type in. Its one button is what Enter does |
| `title`, `text` | Words |
| `gap` | The room that is left |
| `part` | Something that the phone has itself |
| `note` | What the program says about itself: the slide, its title and the notes, see `src/win/slides.rs` |

Four remotes are put together by code, because only this PC can fill them: `programs`, `files`, `tasks` and `monitor` in `src/boards/made/`. They have rows of their own (`list`, `search`, `meters`, `slider`), and are only asked about
while somebody has them open.

`fill` lets a row take the room that is left. `when` shows a row only while the program is at it (`on`), or only while it is not (`off`).

A button can have an `icon`, a `look` (`strong`, `main` or `bad`), a `text` if its word is not called like the button, and a `span` if it is as wide as several. `large` makes it higher, and with `points` a finger on the note above moves the mouse while it is on, as for a laser. With `hold` it goes on while it is held, and with `sure` it
asks before it does something: the word for that stands there, and a second tap means yes.

## Trying it

`cargo test` says if a remote names an icon or a key that does not exist, or a word that one language lacks. `tests/test_menu.py` presses every button of every remote on a pretend PC and looks at what arrives.
On a real Windows `tests/windows/boards.py` does the same with a window that writes down its keys, and with the programs themselves where they can be installed.

## Remotes made on a phone

"Add" beside "Remotes" in the menu makes one there (`web/make.js`): a name, up to 24 buttons, and if wanted the program that it is offered for. The PC keeps them in `remotes.json` beside its settings and shows them on every paired phone (`src/boards/own.rs`). A button is a key combination, a text, a program from the list of the PC, a file or an address.

- Keys are chosen from a list, and a program is sent as its number in that list. The phone never names a path for a program.
- An entry of the file that makes no sense is passed over. The others stay.
- With a program the keys only go to that. If it is not open, the remote offers to open it.
