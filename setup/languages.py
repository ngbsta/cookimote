"""The languages of the setup wizard, out of the files in web/lang: python3 setup/languages.py. It writes languages.iss and languages.pas, which setup.iss takes in.
A new language is a file there and nothing else. "setup" in it has "inno" (the file with Inno Setup's own texts), "first" (title, sentence and the two buttons of the first window),
"messages" (texts of Inno Setup that say something else here) and "custom" (texts of our own). The name of a language has no "-" in Inno Setup, so "pt-BR" is "pt_BR" there."""
import json, os
HERE = os.path.dirname(os.path.abspath(__file__)); LANG = os.path.join(os.path.dirname(HERE), 'web', 'lang')
def main():
    all = []
    for n in os.listdir(LANG):
        with open(os.path.join(LANG, n), encoding='utf-8') as f: v = json.load(f)
        all.append((v.get('sort', n), n[:-5].replace('-', '_'), v['name'], v['setup']))
    all.sort(); first = sorted(all, key=lambda l: l[1] != 'en')      # Inno Setup takes the first one if it has none for the language of Windows
    o = ['[Languages]'] + [f'Name: {c}; MessagesFile: {s["inno"]}' for _, c, _, s in first]
    for part, k in (('Messages', 'messages'), ('CustomMessages', 'custom')): o += ['', f'[{part}]'] + [f'{c}.{m}={t}' for _, c, _, s in all for m, t in s[k].items()]
    q = lambda l: '[' + ', '.join("'" + x.replace("'", "''") + "'" for x in l) + ']'
    p = ['procedure Tongues(var Codes, Names, Titles, Says, OKs, Cancels: TArrayOfString);', 'begin'] + [f'  {n} := {q(l)};' for n, l in (('Codes', [c for _, c, _, _ in all]), ('Names', [n for _, _, n, _ in all]), *((n, [s['first'][i] for *_, s in all]) for i, n in enumerate(('Titles', 'Says', 'OKs', 'Cancels'))))] + ['end;']
    for n, l in (('languages.iss', o), ('languages.pas', p)):
        with open(os.path.join(HERE, n), 'w', encoding='utf-8-sig', newline='\r\n') as f: f.write('; Made by languages.py.\n' * (n[-1] == 's' and n[-3] == 'i') + '\n'.join(l) + '\n')
if __name__ == '__main__': main()
