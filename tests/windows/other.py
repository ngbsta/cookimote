"""Makes the source of a second PC for the tests on Windows: other.py <new folder>. It is the same program under another name, so that both can run at the same time on one machine. And as there is only one
screen, one mouse and one keyboard for both, it writes down what the mouse and the keyboard would do instead of doing it: %TEMP%\\two-input.txt. What layout its keyboard has stands in two-keyboard.txt."""
import os, re, shutil, sys
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__)))); to = os.path.abspath(sys.argv[1])
for d in ('src', 'web', 'assets', 'remotes'): shutil.copytree(os.path.join(ROOT, d), os.path.join(to, d))
for f in os.listdir(ROOT):
    if f.endswith(('.toml', '.lock', '.rs', '.json', '.txt')): shutil.copy(os.path.join(ROOT, f), to)
def change(path, *l):
    p = os.path.join(to, path); s = open(p, encoding='utf-8').read()
    for a, b in l: assert a in s, (path, a); s = s.replace(a, b)
    open(p, 'w', encoding='utf-8', newline='\n').write(s)
change('src/app.rs', ('NAME: &str = "Cookimote"', 'NAME: &str = "Cookimote Two"'))
change('src/before.rs', ('"Cookie Remote"', '"Cookie Remote Two"'), ('w!("CookieRemote', 'w!("TwoRemote'), ('w!("Local\\\\CookieRemote', 'w!("Local\\\\TwoRemote'))
change('src/win/ui.rs', ('w!("Local\\\\Cookimote', 'w!("Local\\\\Twomote'))
for f in sorted(os.listdir(os.path.join(to, 'src/win'))):
    if f == 'clip.rs': continue      # what one of them puts on the clipboard the other one knows as well, as on two PCs
    if f.endswith('.rs') and 'w!("Cookimote' in open(os.path.join(to, 'src/win', f), encoding='utf-8').read(): change('src/win/' + f, ('w!("Cookimote', 'w!("Twomote'))
p = os.path.join(to, 'src/win/input.rs'); s = open(p, encoding='utf-8').read()
def body(name, new):
    global s; i = s.index(name); i = s.index('{\n', i); j = s.index('\n}\n', i); s = s[:i] + '{\n' + new + s[j:]
body('fn send(v: &[INPUT])', '''    use std::io::Write;
    let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(std::env::temp_dir().join("two-input.txt")) else { return };
    for i in v {
        let _ = unsafe {
            match i.r#type {
                INPUT_KEYBOARD => writeln!(f, "k {} {} {}", i.Anonymous.ki.wVk.0, i.Anonymous.ki.wScan, i.Anonymous.ki.dwFlags.0),
                _ => writeln!(f, "m {} {} {} {}", i.Anonymous.mi.dx, i.Anonymous.mi.dy, i.Anonymous.mi.mouseData as i32, i.Anonymous.mi.dwFlags.0),
            }
        };
    }''')
body('pub fn keyboard() -> String', '    let _ = typed_into();\n    std::fs::read_to_string(std::env::temp_dir().join("two-keyboard.txt")).unwrap_or_default().trim().to_string()')
body('pub fn locks(caps: bool, num: bool)', '''    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(std::env::temp_dir().join("two-input.txt")) {
        let _ = writeln!(f, "l {} {}", caps as u8, num as u8);
    }''')
open(p, 'w', encoding='utf-8', newline='\n').write(s); print('made', to)
