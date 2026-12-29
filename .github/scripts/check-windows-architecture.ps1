# Confirm the installed binary is native even when the runner can emulate x64.
# spec/winget rule 4 and spec/cargo-dist rule 5.
param(
    [Parameter(Mandatory)] [string] $Path,
    [Parameter(Mandatory)] [ValidateSet('X64', 'ARM64')] [string] $Architecture
)

$ErrorActionPreference = 'Stop'
$expected = if ($Architecture -eq 'ARM64') { 'Arm64' } else { 'Amd64' }
$stream = [IO.File]::OpenRead($Path)
try {
    $reader = [System.Reflection.PortableExecutable.PEReader]::new($stream)
    try {
        $machine = $reader.PEHeaders.CoffHeader.Machine
        if ($machine.ToString() -ne $expected) {
            throw "Expected $expected, found $machine in $Path"
        }
    } finally {
        $reader.Dispose()
    }
} finally {
    $stream.Dispose()
}
