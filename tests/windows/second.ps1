# A second monitor for a machine that has only one: Microsoft's own example of a display driver, built from its source and signed with a certificate made on the spot.
# For the machines on which the tests run, and nowhere else: a certificate that anything can be signed with does not belong on anybody's PC. Says where the program is that plugs it in.
$ErrorActionPreference = 'Continue'
git clone -q --depth 1 --filter=blob:none --sparse https://github.com/microsoft/Windows-driver-samples C:\second 2>&1 | Out-Null
Push-Location C:\second
git sparse-checkout set video/IndirectDisplay 2>&1 | Out-Null
$cpp = 'video\IndirectDisplay\IddSampleDriver\Driver.cpp'
(Get-Content $cpp) -replace 'IDD_SAMPLE_MONITOR_COUNT = 3', 'IDD_SAMPLE_MONITOR_COUNT = 1' | Set-Content $cpp
if (-not (Get-Command nuget -ErrorAction SilentlyContinue)) { Invoke-WebRequest https://dist.nuget.org/win-x86-commandline/latest/nuget.exe -OutFile nuget.exe; $env:PATH += ";$pwd" }
nuget restore packages.config -PackagesDirectory .\packages | Out-Null
$build = & "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -latest -find MSBuild\**\Bin\amd64\MSBuild.exe | Select-Object -First 1
& $build video\IndirectDisplay\IddSampleDriver.sln /m /v:q /p:Configuration=Release /p:Platform=x64 2>&1 | Select-String 'error' | Select-Object -First 9
$made = "$pwd\video\IndirectDisplay\x64\Release"
foreach ($where in 'root', 'TrustedPublisher') { certutil -addstore -f $where "$made\IddSampleDriver.cer" | Out-Null }
pnputil /add-driver "$made\IddSampleDriver\IddSampleDriver.inf" /install | Select-Object -Last 3
Pop-Location
if ($env:GITHUB_ENV) { "COOKIMOTE_SECOND=$made\IddSampleApp.exe" | Out-File -Append -Encoding ascii $env:GITHUB_ENV }
"$made\IddSampleApp.exe"
