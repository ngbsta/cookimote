# A second monitor for this machine: Microsoft's own example of a display driver, built here from its source and signed with a certificate of its own.
$ErrorActionPreference = 'Continue'
git clone -q --depth 1 --filter=blob:none --sparse https://github.com/microsoft/Windows-driver-samples C:\drv 2>&1 | Out-Null
Push-Location C:\drv; git sparse-checkout set video/IndirectDisplay 2>&1 | Out-Null; git log -1 --format=%H; Get-ChildItem -File | Select-Object -ExpandProperty Name
Get-Content packages.config; Get-Content Directory.Build.props | Select-Object -First 60
Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\Include" -ErrorAction SilentlyContinue | Select-Object -ExpandProperty FullName; Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\Include\wdf\umdf" -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Name
$cpp = 'video\IndirectDisplay\IddSampleDriver\Driver.cpp'
(Get-Content $cpp) -replace 'IDD_SAMPLE_MONITOR_COUNT = 3', 'IDD_SAMPLE_MONITOR_COUNT = 1' | Set-Content $cpp
if (-not (Get-Command nuget -ErrorAction SilentlyContinue)) { Invoke-WebRequest https://dist.nuget.org/win-x86-commandline/latest/nuget.exe -OutFile C:\drv\nuget.exe; $env:PATH += ';C:\drv' }
nuget restore packages.config -PackagesDirectory .\packages 2>&1 | Select-Object -Last 8
$vs = & "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe" -latest -find MSBuild\**\Bin\amd64\MSBuild.exe | Select-Object -First 1
& $vs video\IndirectDisplay\IddSampleDriver.sln /m /v:m /p:Configuration=Release /p:Platform=x64 2>&1 | Select-Object -Last 30
Get-ChildItem video\IndirectDisplay -Recurse -Include *.dll, *.inf, *.cat, *.exe, *.cer | Select-Object -ExpandProperty FullName
Pop-Location
