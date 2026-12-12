# File operations shared by the Windows installer, ZIP builder and package tests.

function Get-DesktopArchitecture([string]$Executable) {
    # A native ARM64 host can also produce an x64 executable.
    $reader = [IO.BinaryReader]::new([IO.File]::OpenRead($Executable))
    try {
        if ($reader.ReadUInt16() -ne 0x5a4d) { throw "Invalid Windows executable: $Executable" }
        $reader.BaseStream.Position = 60
        $reader.BaseStream.Position = $reader.ReadUInt32()
        if ($reader.ReadUInt32() -ne 0x4550) { throw "Invalid PE header: $Executable" }
        switch ([int]$reader.ReadUInt16()) {
            34404 { return 'x64' }
            43620 { return 'arm64' }
            332   { return 'x86' }
            default { throw "Unsupported Windows architecture in $Executable" }
        }
    } finally { $reader.Dispose() }
}

function Copy-DesktopArtwork([string]$Source, [string]$Destination) {
    # Match the other platforms. Never ship an export workspace or a second pack.
    foreach ($item in Get-ChildItem -LiteralPath $Source -Force) {
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) {
            throw "Artwork cannot contain links: $($item.FullName)"
        }
        $output = Join-Path $Destination $item.Name
        if ($item.PSIsContainer) {
            Copy-DesktopArtwork $item.FullName $output
        } elseif ($item.Extension -in '.glb','.png','.jpg','.jpeg','.json','.txt','.md') {
            $stream = $item.OpenRead()
            try {
                $start = [byte[]]::new(80)
                $count = $stream.Read($start, 0, $start.Length)
                if ([Text.Encoding]::ASCII.GetString($start, 0, $count).StartsWith('version https://git-lfs.github.com/spec/v1')) {
                    throw "Git LFS pointer instead of artwork: $($item.FullName). Run git lfs pull."
                }
            } finally { $stream.Dispose() }
            [void][IO.Directory]::CreateDirectory($Destination)
            [IO.File]::Copy($item.FullName, $output)
        }
    }
}

function Test-DesktopInstallation([string]$Directory, [string]$Scratch) {
    # A Windows GUI executable may return control to PowerShell before it exits.
    # Use an empty working directory and isolated profile to test default discovery.
    $probe = Join-Path $Scratch 'probe'
    [void][IO.Directory]::CreateDirectory($probe)
    $oldData = $env:LOCALAPPDATA
    $oldModels = $env:CRYSTAL_OPEN_MODEL_ROOT
    try {
        $env:LOCALAPPDATA = $probe
        $env:CRYSTAL_OPEN_MODEL_ROOT = $null
        $stderr = Join-Path $probe 'stderr.txt'
        $process = Start-Process -FilePath (Join-Path $Directory 'Geothite.exe') -ArgumentList '--check-installation' -WorkingDirectory $probe -WindowStyle Hidden -Wait -PassThru -RedirectStandardError $stderr
        if ($process.ExitCode -ne 0) {
            throw "Installation check failed (exit $($process.ExitCode)). $([IO.File]::ReadAllText($stderr))"
        }
    } finally {
        $env:LOCALAPPDATA = $oldData
        $env:CRYSTAL_OPEN_MODEL_ROOT = $oldModels
    }
}

function Get-DesktopDigest([string]$Path) {
    # Nested Windows PowerShell hosts can lack the Get-FileHash module.
    $hash = [Security.Cryptography.SHA256]::Create()
    try {
        $stream = [IO.File]::OpenRead($Path)
        try { return [BitConverter]::ToString($hash.ComputeHash($stream)).Replace('-', '').ToLowerInvariant() }
        finally { $stream.Dispose() }
    } finally { $hash.Dispose() }
}

function New-DesktopZip([string]$Directory, [string]$Archive, [string]$Scratch) {
    Add-Type -AssemblyName System.IO.Compression
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    # Windows PowerShell's CreateFromDirectory writes backslashes to ZIP entry
    # names. Use standard paths, stable order and a single build timestamp.
    $files = @(Get-ChildItem -LiteralPath $Directory -Recurse -Force -File | Sort-Object FullName)
    $timestamp = [DateTimeOffset][IO.File]::GetLastWriteTimeUtc((Join-Path $Directory 'Geothite.exe'))
    $zip = [IO.Compression.ZipFile]::Open($Archive, [IO.Compression.ZipArchiveMode]::Create)
    try {
        foreach ($file in $files) {
            $name = 'Geothite/' + $file.FullName.Substring($Directory.Length + 1).Replace('\', '/')
            $entry = $zip.CreateEntry($name, [IO.Compression.CompressionLevel]::Optimal)
            $entry.LastWriteTime = $timestamp
            $output = $entry.Open()
            try {
                $source = $file.OpenRead()
                try { $source.CopyTo($output) } finally { $source.Dispose() }
            } finally { $output.Dispose() }
        }
    } finally { $zip.Dispose() }
    # Inspect the files a player actually extracts, including artwork and licenses.
    $extract = Join-Path $Scratch 'unpacked'
    [IO.Compression.ZipFile]::ExtractToDirectory($Archive, $extract)
    $unpacked = Join-Path $extract 'Geothite'
    if (@(Get-ChildItem -LiteralPath $extract -Recurse -Force -File).Count -ne $files.Count) {
        throw 'ZIP contents do not match the staged game.'
    }
    foreach ($file in $files) {
        $name = $file.FullName.Substring($Directory.Length + 1)
        $copy = Join-Path $unpacked $name
        if ((Get-DesktopDigest $copy) -ne (Get-DesktopDigest $file.FullName)) {
            throw "ZIP verification failed for $name"
        }
    }
    Test-DesktopInstallation $unpacked $Scratch
    $digest = Get-DesktopDigest $Archive
    [IO.File]::WriteAllText("$Archive.sha256", "$digest  $([IO.Path]::GetFileName($Archive))`n", [Text.Encoding]::ASCII)
}

function Publish-DesktopFiles([string]$Source, [string]$Destination, [string]$Scratch, [switch]$Archive) {
    # Both the game and ZIP/checksum pair are prepared on the destination volume.
    # Replace only our files, preserving unrelated files and previously portable saves.
    $backup = Join-Path $Scratch 'previous'
    $published = [Collections.Generic.Stack[string]]::new()
    $files = @(Get-ChildItem -LiteralPath $Source -File -Recurse -Force | Sort-Object FullName)
    $complete = $false
    $priorChecksum = Join-Path $backup 'prior-checksum'
    [void][IO.Directory]::CreateDirectory($Destination)
    try {
        if ($Archive) {
            if ($files.Count -ne 2 -or $files[1].Name -ne ($files[0].Name + '.sha256')) {
                throw 'Expected an archive and matching checksum file.'
            }
            # A visible checksum marks a finished download. Retire the old one
            # first and publish the new one only after its ZIP is in place.
            $checksum = Join-Path $Destination $files[1].Name
            if ([IO.File]::Exists($checksum)) {
                [void][IO.Directory]::CreateDirectory($backup)
                [IO.File]::Move($checksum, $priorChecksum)
            }
        }
        foreach ($file in $files) {
            $name = $file.FullName.Substring($Source.Length + 1)
            $target = Join-Path $Destination $name
            $parent = [IO.DirectoryInfo]::new([IO.Path]::GetDirectoryName($target))
            while ($parent -and $parent.FullName -ne $Destination) {
                if ($parent.Exists -and ($parent.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
                    throw "Cannot update a linked directory: $($parent.FullName)"
                }
                $parent = $parent.Parent
            }
            [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($target))
            $published.Push($name)
            if ([IO.File]::Exists($target)) {
                if ([IO.File]::GetAttributes($target) -band [IO.FileAttributes]::ReparsePoint) {
                    throw "Cannot update a linked file: $target"
                }
                $old = Join-Path $backup $name
                [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($old))
                [IO.File]::Replace($file.FullName, $target, $old)
            } else {
                [IO.File]::Move($file.FullName, $target)
            }
        }
        $complete = $true
    } finally {
        # A finally block also runs on a PowerShell interruption. A file is
        # committed only if the atomic move consumed its staged copy.
        while (-not $complete -and $published.Count) {
            $name = $published.Pop()
            if ([IO.File]::Exists((Join-Path $Source $name))) { continue }
            $target = Join-Path $Destination $name
            $old = Join-Path $backup $name
            if ([IO.File]::Exists($old)) {
                [IO.File]::Replace($old, $target, (Join-Path $Source $name))
            } else {
                [IO.File]::Move($target, (Join-Path $Source $name))
            }
        }
        if (-not $complete -and $Archive -and [IO.File]::Exists($priorChecksum)) {
            [IO.File]::Move($priorChecksum, $checksum)
        }
    }
}
