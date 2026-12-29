param(
    [switch]$Test,
    [string]$Rustc = 'rustc',
    [string]$Sysroot
)
$ErrorActionPreference = 'Stop'
$target = 'x86_64-pc-windows-msvc'
$oldPath = $env:Path
Push-Location $PSScriptRoot
try {
    $toolchain = & $Rustc --print sysroot
    if ($LASTEXITCODE -ne 0) { throw 'Rust toolchain unavailable.' }
    if (!$Sysroot) { $Sysroot = $toolchain }
    $env:Path = "$toolchain\lib\rustlib\$target\bin;$env:Path"
    $flags = @(
        '--sysroot', $Sysroot, '--target', $target,
        '-C', 'linker=rust-lld', '-C', 'lto', '-C', 'panic=abort',
        '-C', 'opt-level=3', '-C', 'link-arg=/entry:entry',
        '-C', 'link-arg=/nodefaultlib', '-C', 'strip=symbols'
    )
    New-Item -ItemType Directory -Path 'work' -Force | Out-Null
    $output = 'work\MishoJoy3.exe'
    if ($Test) {
        $flags += @('--cfg', 'probe', '-A', 'dead_code')
        $output = 'work\MishoTests.exe'
    }
    & $Rustc src\lively.rs @flags -o $output
    if ($LASTEXITCODE -ne 0) { throw 'Compilation failed.' }
    if ($Test) {
        $process = Start-Process -FilePath $output -WindowStyle Hidden -Wait -PassThru
        if ($process.ExitCode -ne 0) { throw "Test failed with code $($process.ExitCode)" }
        Write-Output 'Tests passed.'
    } else {
        Write-Output "Built $output"
    }
} finally {
    $env:Path = $oldPath
    Pop-Location
}
