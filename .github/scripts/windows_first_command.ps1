$ErrorActionPreference = 'Stop'
$progressPreference = 'SilentlyContinue'
# Exercise the same script-text invocation as the documented one-liner,
# but use the checked-out installer so changes are tested before release.
$installer = [scriptblock]::Create((Get-Content scripts/install.ps1 -Raw))
& $installer
$expected = Join-Path $env:LOCALAPPDATA 'bigt\bin\bigt.exe'
if ((Get-Command bigt -CommandType Application).Source -ne $expected) {
  throw 'The freshly installed launcher did not win command resolution'
}
& bigt --version
if ($LASTEXITCODE -ne 0) { throw 'Installed CLI failed to start' }
& bigt --help
if ($LASTEXITCODE -ne 0) { throw 'Installed CLI failed to display help' }
$persisted = [Environment]::GetEnvironmentVariable('Path', 'User') -split ';'
if ($persisted -notcontains (Split-Path $expected)) { throw 'Launcher missing from persistent PATH' }
