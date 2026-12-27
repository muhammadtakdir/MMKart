param(
    [string]$Abi = "arm64-v8a",
    [string]$OutDir = "android/app/src/main/jniLibs"
)

if (-not (Get-Command cargo-ndk -ErrorAction SilentlyContinue)) {
    Write-Error "cargo-ndk not found. Install it with: cargo install cargo-ndk"
    exit 1
}

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
cargo ndk -t $Abi --platform 26 -o $OutDir build --lib --release
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}

Write-Host "Built Android shared library into $OutDir\$Abi\libmmkart.so"
