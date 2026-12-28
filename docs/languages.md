# Languages

Every language is one file in `web/lang`, `CODE.json`. To add one, copy `en.json`, translate what is on the right side and build. It then appears in the list on the phone and in the window, on the page at cookimote.github.io, in the tray and in the setup wizard. Nothing else has to be written down anywhere.

`CODE` is what a page says in `<html lang>`: `fr`, `pt-BR`, `zh-Hans`.

| | |
| --- | --- |
| `name` | the language in its own words |
| `sort` | where it stands in the list: plain small letters for Latin script, `~a`, `~b` … for what comes after them |
| `tags` | what a device may call it, if it is more than the code: `["nb", "nn", "no"]`. A tag also fits everything that goes on behind it with a hyphen |
| `not` | what begins like it but is another one: `["zh-tw", "zh-hant"]` |
| `units` | `B`, `KB`, `MB`, `GB`, if they are written in another way |
| `both`, `phone`, `boards`, `get`, `window`, `remote`, `tray` | the texts: everywhere, the phone, the remotes, the page for a file, the window on the PC, the window with another PC in it, the tray and the notifications |
| `setup` | the setup wizard: `inno` is the file with the texts of Inno Setup itself (its own ones are under `compiler:Languages`, others in `setup/inno`), `first` the question for the language, then our own texts |

- `%1`, `%2` are filled in: names, numbers, times. Names of devices come in as they are, so build the sentence in a way that needs no ending on them. With numbers write "Files: 5" if the word would have to change.
- A key with `_t` behind it is the same text on a tablet. Leave it out if it is not different.
- A soft hyphen (`\u00ad`) shows where a long word on a narrow button may break.
- The names of the themes and their few words are in `web/themes/*/theme.json`.
- `cargo test` says if a text is missing, empty or has lost its `%1`.

Arabic, Hebrew and Persian are not here yet: they run from right to left, and every screen would have to be mirrored.
