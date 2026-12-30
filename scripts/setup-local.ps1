# Run in PowerShell 7 from the Omnitrix checkout. Requires Git, uv and Rust/MSVC.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)
New-Item -ItemType Directory -Force target/local | Out-Null
$root = (Resolve-Path target).Path
$env:UV_PYTHON_INSTALL_DIR = "$root\hermes-python"
$env:UV_CACHE_DIR = "$root\hermes-cache"
$env:UV_PYTHON_BIN_DIR = "$root\hermes-bin"
$env:UV_HTTP_TIMEOUT = '180'
$uv = if (Test-Path target/hermes-tools/bin/uv.exe) {
    (Resolve-Path target/hermes-tools/bin/uv.exe).Path
} else { (Get-Command uv -ErrorAction Stop).Source }

$revision = '69d903e9bd534542b8c8a72cc5171d0a6d881835'
if (!(Test-Path target/hermes-runtime)) {
    git init target/hermes-runtime
    if ($LASTEXITCODE) { throw 'Git init failed' }
    git -C target/hermes-runtime fetch --depth=1 https://github.com/NousResearch/hermes-agent.git $revision
    if ($LASTEXITCODE) { throw 'Hermes download failed' }
    git -C target/hermes-runtime checkout --detach $revision
    if ($LASTEXITCODE) { throw 'Hermes checkout failed' }
} elseif (Test-Path target/hermes-runtime/.git) {
    if ((git -C target/hermes-runtime rev-parse HEAD) -ne $revision) { throw 'Unexpected Hermes revision' }
} elseif (!(Test-Path target/hermes-runtime/.venv/Scripts/python.exe)) {
    throw 'Unexpected partial Hermes checkout. Check target/hermes-runtime.'
}
& $uv sync --directory target/hermes-runtime --frozen --python 3.14 --extra acp
if ($LASTEXITCODE) { throw 'Hermes dependencies failed' }
if (!(Test-Path target/hindsight/Scripts/python.exe)) {
    & $uv venv target/hindsight --python 3.12
    if ($LASTEXITCODE) { throw 'Hindsight environment failed' }
}
& $uv pip install --python target/hindsight/Scripts/python.exe 'hindsight-api-slim[local-onnx,embedded-db]==1.4.1' 'flashrank==0.2.10'
if ($LASTEXITCODE) { throw 'Hindsight installation failed' }
if (!(Test-Path target/workspace-env/Scripts/python.exe)) {
    & $uv venv target/workspace-env --python 3.12
    if ($LASTEXITCODE) { throw 'Workspace environment failed' }
}
& $uv pip install --python target/workspace-env/Scripts/python.exe -r services/harness/requirements-workspace.txt
if ($LASTEXITCODE) { throw 'Workspace tools installation failed' }
$env:PLAYWRIGHT_BROWSERS_PATH = "$root\assistant-browser"
& target/workspace-env/Scripts/python.exe -m playwright install chromium --only-shell
if ($LASTEXITCODE) { throw 'Assistant browser installation failed' }

$ErrorActionPreference="Stop"
$archives=@{
    "llama-b13810-bin-win-cuda-13.5-x64.zip"="2a3cc52466584f68a44306c59bdb2bafd0f6af91611ba20de95c5ce8e1aa39d8"
    "cudart-llama-bin-win-cuda-13.5-x64.zip"="c2bf4cc202bfbaaa7a0b75f5082457c3811326947bb216059b72839d844e9cba"
}
foreach($file in $archives.Keys) {
    $dest="target/local/$file"
    if(!(Test-Path $dest)){curl.exe -fsSL --retry 3 -o $dest "https://github.com/ggml-org/llama.cpp/releases/download/b13810/$file"}
    if ((Get-FileHash $dest).Hash -ne $archives[$file]) {throw 'Incorrect llama.cpp checksum'}
    Expand-Archive -LiteralPath $dest -DestinationPath target/local/cuda -Force
}
& target/local/cuda/llama-server.exe --list-devices
if ($LASTEXITCODE) { throw 'Check NVIDIA GPU and driver' }

$ErrorActionPreference='Stop'
$revision='e1bd2361e113c6445bcacb4f1f9c8b99e46a2dda'
$hashes=@('b8c795d710b3c5c52a2546948237c2816d2b968ac1555ff6e357e85b265fbbad','419b93856e79a6f2338160d98d3b6b75042c57786af92c3010405b7b808dc4b4')
foreach ($i in 1,2) {
    $file="Qwen4-35B-A3B-UD-IQ2_XS-0000$i-of-00002.gguf"
    $dest="target/local/$file"
    if (!(Test-Path $dest)) {
        curl.exe --fail -sSL --retry 4 --continue-at - -o "$dest.part" "https://huggingface.co/unsloth/Qwen4-35B-A3B-GGUF/resolve/$revision/UD-IQ2_XS/$file"
        if($LASTEXITCODE){throw 'Qwen4 download failed'}
        if ((Get-FileHash "$dest.part").Hash -ne $hashes[$i-1]) {throw 'Bad Qwen4 checksum'}
        Rename-Item -LiteralPath "$dest.part" -NewName $file
    }
    elseif ((Get-FileHash $dest).Hash -ne $hashes[$i-1]) {throw 'Bad local Qwen4 checksum'}
}
cargo build --release --locked -p omni-desktop
if ($LASTEXITCODE) { throw 'Native build failed' }
Write-Output 'Launch target/release/omni-desktop.exe'
