# Run once on Windows x64 with WSL2 present. Only changes the dedicated Omnitrix-Build distro.
Set-Location (Split-Path $PSScriptRoot)
New-Item -ItemType Directory -Force target | Out-Null
$ErrorActionPreference='Stop'
$distribution = 'Omnitrix-Build'
$install = Join-Path $env:LOCALAPPDATA 'OmnitrixBuild\Alpine'
$archive = Join-Path $PWD 'target\alpine-minirootfs-3.23.8-x86_64.tar.gz'
if (!(Test-Path $archive)) {
    Invoke-WebRequest 'https://dl-cdn.alpinelinux.org/alpine/v3.23/releases/x86_64/alpine-minirootfs-3.23.8-x86_64.tar.gz' -OutFile $archive
}
if ((Get-FileHash $archive).Hash -ne '56e2810205c17a5dff78cdd7b2c2af4ccdef16f18d765d5bb0f527438b136676') { throw 'Incorrect Alpine archive' }
if ((wsl.exe -l -q | ForEach-Object { ($_ -replace "\x00","").Trim() }) -contains $distribution) {
    if (!(Test-Path "$install\ext4.vhdx")) { throw 'This distro name is already in use' }
} else {
    New-Item -ItemType Directory -Force -Path $install | Out-Null
    wsl.exe --import $distribution $install $archive --version 2
    if ($LASTEXITCODE) { throw 'WSL import failed' }
}
wsl.exe -d Omnitrix-Build -u root --cd / --exec /sbin/apk add --no-cache bash bubblewrap python3 nodejs npm cargo rust build-base ripgrep libseccomp icu-libs icu-data-full libgcc libstdc++ krb5-libs libintl lttng-ust openssl zlib libunwind
if ($LASTEXITCODE) { throw 'Installing the build toolchain failed' }
$pwsh = Join-Path $PWD 'target\powershell-7.7.1-linux-musl-x64.tar.gz'
if (!(Test-Path $pwsh)) {
    Invoke-WebRequest 'https://github.com/PowerShell/PowerShell/releases/download/v7.7.1/powershell-7.7.1-linux-musl-x64.tar.gz' -OutFile $pwsh
}
if ((Get-FileHash $pwsh).Hash -ne '988e778e989dd1e78dee7e10915392cf1e29041cc11af848ed215064bd5d0126') { throw 'Incorrect PowerShell archive' }
# Feed a verified binary archive over stdin without mounting the project.
$pi = [Diagnostics.ProcessStartInfo]::new('wsl.exe')
$pi.Arguments = '-d Omnitrix-Build -u root --cd / --exec /bin/sh -ec "mkdir -p /usr/local/pwsh && tar xzf - -C /usr/local/pwsh && chmod +x /usr/local/pwsh/pwsh && ln -sf /usr/local/pwsh/pwsh /usr/local/bin/pwsh"'
$pi.UseShellExecute = $false
$pi.RedirectStandardInput = $true
$pi.CreateNoWindow = $true
$p = [Diagnostics.Process]::Start($pi)
$archiveStream = [IO.File]::OpenRead($pwsh)
try { $archiveStream.CopyTo($p.StandardInput.BaseStream) }
finally { $archiveStream.Dispose(); $p.StandardInput.Close() }
$p.WaitForExit()
if ($p.ExitCode) { throw 'Installing guest PowerShell failed' }
wsl.exe -d Omnitrix-Build -u root --cd / --exec /bin/sh -ec 'id omni >/dev/null 2>&1 || /usr/sbin/adduser -D -s /bin/sh omni; printf "[automount]\nenabled=false\nmountFsTab=false\n[interop]\nenabled=false\nappendWindowsPath=false\n[user]\ndefault=omni\n" >/etc/wsl.conf; cat /etc/wsl.conf'
if ($LASTEXITCODE) { throw 'Configuring the guest failed' }
wsl.exe --terminate Omnitrix-Build
Start-Sleep -Seconds 2
wsl.exe -d Omnitrix-Build -u omni --cd / --exec /usr/bin/bwrap --version
if ($LASTEXITCODE) { throw 'Bubblewrap unavailable' }
