param([Parameter(Mandatory=$true)][ValidateSet('Install','Restore')][string]$Mode)
$ErrorActionPreference = 'Stop'
$base = $null
$key = $null
try {
    $principal = New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())
    if (-not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {
        throw 'Right-click the BAT file and select Run as administrator.'
    }
    if (-not [Environment]::Is64BitOperatingSystem) { throw 'Windows x64 is required.' }
    $programFiles = [Environment]::GetEnvironmentVariable('ProgramW6432')
    if ([string]::IsNullOrWhiteSpace($programFiles)) { $programFiles = [Environment]::GetFolderPath('ProgramFiles') }
    $installDir = Join-Path $programFiles 'Dokter Task Manager Native'
    $target = Join-Path $installDir 'Dokter Task manager.exe'
    $expected = '"' + $target + '"'
    $subkey = 'SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\taskmgr.exe'
    $base = [Microsoft.Win32.RegistryKey]::OpenBaseKey([Microsoft.Win32.RegistryHive]::LocalMachine, [Microsoft.Win32.RegistryView]::Registry64)
    $key = $base.OpenSubKey($subkey, $true)
    $hasDebugger = $false
    $current = $null
    if ($null -ne $key) {
        $hasDebugger = $key.GetValueNames() -contains 'Debugger'
        if ($hasDebugger) { $current = $key.GetValue('Debugger', $null, [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames) }
    }
    if ($Mode -eq 'Restore') {
        if (-not $hasDebugger) { Write-Host 'No Task Manager redirect is configured.'; exit 0 }
        if ($current -isnot [string] -or $current -ine $expected) { throw 'Another Task Manager redirect is configured. No registry changes were made.' }
        $key.DeleteValue('Debugger', $true)
        Write-Host 'Original Windows Task Manager restored. Close Dokter and press Ctrl+Shift+Esc.'
        exit 0
    }
    if ($hasDebugger -and ($current -isnot [string] -or $current -ine $expected)) { throw 'An existing Task Manager redirect belongs to another application. It has not been overwritten.' }
    if ($null -ne $key -and $key.GetValue('UseFilter', 0) -ne 0) { throw 'Existing IFEO filters detected. No registry changes were made.' }
    $source = Join-Path $PSScriptRoot 'Dokter Task manager.exe'
    if (-not (Test-Path -LiteralPath $source -PathType Leaf)) { throw 'Build the program with Start_Dokter_RUST_TEST.bat first.' }
    Write-Host 'This changes Task Manager for all users on this PC. Windows system files are not changed.'
    Write-Host "Destination: $target"
    if ((Read-Host 'Type YES to enable or update the redirect') -cne 'YES') { Write-Host 'Cancelled.'; exit 0 }
    if (Test-Path -LiteralPath $installDir) {
        $dir = Get-Item -LiteralPath $installDir -Force
        if (-not $dir.PSIsContainer -or ($dir.Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw 'Unsafe installation directory. Aborted.' }
        # Do not use a pre-existing directory with a custom ACL: the redirected app can be elevated.
        $acl = Get-Acl -LiteralPath $installDir
        if ($acl.AreAccessRulesProtected) { throw 'Installation directory has custom access permissions. Aborted.' }
        if (@($acl.Access | Where-Object { -not $_.IsInherited }).Count -ne 0) { throw 'Installation directory has explicit access rules. Aborted.' }
    } else { New-Item -ItemType Directory -Path $installDir | Out-Null }
    $files = @('Dokter Task manager.exe','Jobliste_Integration.ps1','Gendan_Windows_Jobliste.bat')
    foreach ($name in $files) {
        if (-not (Test-Path -LiteralPath (Join-Path $PSScriptRoot $name) -PathType Leaf)) { throw "Missing source file: $name" }
    }
    foreach ($name in $files) {
        $src = Join-Path $PSScriptRoot $name
        $dest = Join-Path $installDir $name
        if (Test-Path -LiteralPath $dest) {
            $item = Get-Item -LiteralPath $dest -Force
            if ($item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw "Unsafe destination: $name" }
            $fileAcl = Get-Acl -LiteralPath $dest
            if ($fileAcl.AreAccessRulesProtected -or @($fileAcl.Access | Where-Object { -not $_.IsInherited }).Count -ne 0) { throw "Unexpected permissions on $name" }
        }
        # Re-enabling after Restore does not require replacing identical files.
        if (Test-Path -LiteralPath $dest -PathType Leaf) {
            if ((Get-FileHash -LiteralPath $src -Algorithm SHA256).Hash -eq (Get-FileHash -LiteralPath $dest -Algorithm SHA256).Hash) {
                Write-Host "Already up to date: $name"
                continue
            }
        }
        $temp = Join-Path $installDir ([Guid]::NewGuid().ToString('N') + '.tmp')
        $backup = Join-Path $installDir ([Guid]::NewGuid().ToString('N') + '.bak')
        try {
            Copy-Item -LiteralPath $src -Destination $temp -ErrorAction Stop
            if (Test-Path -LiteralPath $dest) {
                # Windows PowerShell 5.1 can coerce $null to an empty string.
                # Use a real same-volume backup path instead.
                [IO.File]::Replace($temp, $dest, $backup)
            } else { [IO.File]::Move($temp, $dest) }
            Write-Host "Installed: $name"
            if (Test-Path -LiteralPath $backup -PathType Leaf) {
                Remove-Item -LiteralPath $backup -Force -ErrorAction SilentlyContinue
            }
        } catch {
            if (Test-Path -LiteralPath $backup -PathType Leaf) { Write-Warning "Previous file backup retained: $backup" }
            throw "Could not install $name. Close all Dokter windows before retrying. $($_.Exception.Message)"
        } finally {
            if (Test-Path -LiteralPath $temp -PathType Leaf) { Remove-Item -LiteralPath $temp -Force -ErrorAction SilentlyContinue }
        }
    }
    if (-not (Test-Path -LiteralPath $target -PathType Leaf)) { throw 'Installation failed. Redirect not changed.' }
    if ($null -eq $key) { $key = $base.CreateSubKey($subkey) }
    $key.SetValue('Debugger', $expected, [Microsoft.Win32.RegistryValueKind]::String)
    if ($key.GetValue('Debugger') -cne $expected) { throw 'Could not verify the registry value.' }
    Write-Host 'Dokter is now configured as Task Manager. Close the old Task Manager and press Ctrl+Shift+Esc.'
    Write-Host "Recovery: run Gendan_Windows_Jobliste.bat as administrator (also in $installDir)."
} catch {
    Write-Host ('ERROR: ' + $_.Exception.Message) -ForegroundColor Red
    exit 1
} finally {
    if ($null -ne $key) { $key.Dispose() }
    if ($null -ne $base) { $base.Dispose() }
}
