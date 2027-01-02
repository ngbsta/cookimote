import os, subprocess, sys, time, urllib.request, winreg
exe = os.path.abspath(sys.argv[1])
def ps(c): return subprocess.run(['powershell', '-NoProfile', '-Command', c], capture_output=True, text=True).stdout
def look(what, port):
    p = subprocess.Popen([exe], env=os.environ.copy()); time.sleep(8)
    print('==', what); print(ps("Get-CimInstance Win32_Process -Filter \"Name='msedgewebview2.exe'\" | ForEach-Object { $_.CommandLine.Substring(0, [Math]::Min(900, $_.CommandLine.Length)) } | Select-Object -First 1")); print([l for l in subprocess.run(['netstat', '-ano', '-p', 'TCP'], capture_output=True, text=True).stdout.split('\n') if f':{port}' in l][:4])
    try: print(urllib.request.urlopen(f'http://127.0.0.1:{port}/json/version', timeout=3).read()[:300])
    except Exception as e: print(e)
    subprocess.run(['taskkill', '/f', '/t', '/pid', str(p.pid)], capture_output=True); time.sleep(3)
os.environ['WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS'] = '--remote-debugging-port=9223'; look('environment', 9223); del os.environ['WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS']
for root, n in ((winreg.HKEY_CURRENT_USER, 'HKCU'), (winreg.HKEY_LOCAL_MACHINE, 'HKLM')):
    for path in (r'Software\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments', r'Software\Microsoft\Edge\WebView2\AdditionalBrowserArguments'):
        for name in (os.path.basename(exe), '*'):
            k = winreg.CreateKey(root, path); winreg.SetValueEx(k, name, 0, winreg.REG_SZ, '--remote-debugging-port=9223'); look(f'{n} {path} {name}', 9223); winreg.DeleteValue(k, name)
