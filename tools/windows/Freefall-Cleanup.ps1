# Windows PowerShell 5.1. Legacy standalone helper for hosts allowing scripts.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, Microsoft.VisualBasic

function Confirm-Cleanup([string]$Message) {
    [System.Windows.Forms.MessageBox]::Show(
        $Message, 'Freefall Cleanup', 'YesNo', 'Warning', 'Button2'
    ) -eq 'Yes'
}

function Assert-Closed {
    if (Get-Process -Name Freefall, freefall-demo -ErrorAction SilentlyContinue) {
        throw 'Close all Freefall windows and run cleanup again.'
    }
}

function Move-ToRecycleBin([string]$Path) {
    Assert-Closed
    $item = Get-Item -LiteralPath $Path
    if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
        throw "Skipping link or junction: $Path"
    }
    if ($item.PSIsContainer) {
        [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteDirectory(
            $item.FullName, 'OnlyErrorDialogs', 'SendToRecycleBin', 'ThrowException'
        )
    } else {
        [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteFile(
            $item.FullName, 'OnlyErrorDialogs', 'SendToRecycleBin', 'ThrowException'
        )
    }
}

try {
    Assert-Closed
    $registered = Get-ItemProperty -LiteralPath 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\FreefallWindowsAgent_is1' -ErrorAction SilentlyContinue
    if ($registered) {
        $installed = Join-Path $env:LOCALAPPDATA 'Programs\Freefall'
        if ($registered.UninstallString -match '^"([^"]+)"\s*$') {
            $uninstaller = Get-Item -LiteralPath $Matches[1] -ErrorAction SilentlyContinue
        }
        if ($uninstaller -and $uninstaller.DirectoryName -eq $installed -and
            $uninstaller.Name -match '^unins[0-9]+\.exe$' -and
            -not ($uninstaller.Attributes -band [IO.FileAttributes]::ReparsePoint) -and
            -not ($uninstaller.Directory.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            if (Confirm-Cleanup "Uninstall the registered Freefall copy (version $($registered.DisplayVersion))? Skip if this is your new build. This keeps shared settings. Path:`n$installed") {
                Assert-Closed
                $process = Start-Process -FilePath $uninstaller.FullName -ArgumentList '/SILENT','/NORESTART' -Wait -PassThru
                if ($process.ExitCode -ne 0) { throw "Uninstaller exited with code $($process.ExitCode)." }
                Write-Host 'Uninstaller completed.'
            }
        } else {
            Write-Host 'For a custom installation use Settings > Apps > Installed apps > Freefall > Uninstall.'
        }
    }

    $picker = New-Object System.Windows.Forms.FolderBrowserDialog
    $picker.Description = 'Select one OLD extracted Portable folder to remove, or Cancel to skip.'
    $picker.ShowNewFolderButton = $false
    if ($picker.ShowDialog() -eq 'OK') {
        $folder = Get-Item -LiteralPath $picker.SelectedPath
        $manifestPath = Join-Path $folder.FullName 'build-manifest.json'
        if (-not $folder.Parent -or $folder.FullName -eq (Join-Path $env:LOCALAPPDATA 'Programs\Freefall') -or
            @(Get-ChildItem -LiteralPath $folder.FullName -Filter 'unins*.exe' -File).Count -gt 0 -or
            -not (Test-Path -LiteralPath (Join-Path $folder.FullName 'Freefall.exe') -PathType Leaf) -or
            -not (Test-Path -LiteralPath $manifestPath -PathType Leaf)) {
            throw 'Select an extracted Freefall Portable folder with Freefall.exe and build-manifest.json.'
        }
        $manifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
        if ($manifest.commit -notmatch '^[a-f0-9]{40}$') { throw 'Invalid Freefall build manifest.' }
        if (Confirm-Cleanup "Send this entire folder to Recycle Bin, including Data and reports inside it?`n$($folder.FullName)`nBuild: $($manifest.commit)") {
            Set-Location -LiteralPath $env:LOCALAPPDATA
            Move-ToRecycleBin $folder.FullName
            Write-Host 'Portable folder moved to Recycle Bin.'
        }
    }

    $downloads = Join-Path $env:USERPROFILE 'Downloads'
    if (Test-Path -LiteralPath $downloads -PathType Container) {
        $archives = @(Get-ChildItem -LiteralPath $downloads -File | Where-Object {
            $_.Name -match '^Freefall-0\.6\.6-dev\.1-(windows-x64(?: \(\d+\))?\.zip|Portable-x64(?: \(\d+\))?\.zip|Setup-x64(?: \(\d+\))?\.exe)$'
        })
        foreach ($archive in $archives) {
            if (Confirm-Cleanup "Send this old download to Recycle Bin? Keep it if it is the new build.`n$($archive.FullName)") {
                Move-ToRecycleBin $archive.FullName
                Write-Host "Moved to Recycle Bin: $($archive.Name)"
            }
        }
    }
    Write-Host 'Done. Review Recycle Bin before emptying it. Ollama and shared Freefall settings were kept.'
} catch {
    Write-Host "Cleanup stopped: $($_.Exception.Message)"
    exit 1
}
