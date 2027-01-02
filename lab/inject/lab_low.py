import os, subprocess, time, collections
exe = os.path.abspath('target/release/inject.exe')
for v in ('-', 's', 'p', 'sp', 't', 'tsp', 'k', 'spk', '-'):
    c = collections.Counter()
    for k in range(14):
        r = subprocess.run([exe, 'try', v], capture_output=True, text=True); c[r.stdout.strip() or hex(r.returncode & 0xffffffff)] += 1; time.sleep(.2)
    print('==', v, dict(c), flush=True)
