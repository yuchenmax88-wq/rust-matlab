#requires -Version 7.2
param([Parameter(Mandatory=$true)][string] $OutputFile)
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'portable-common.ps1')
$dest=Local-PortablePath $OutputFile
$root=Local-PortablePath (Join-Path $PSScriptRoot '..')
$seen=[Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
$auditedHashes=[Collections.Generic.Dictionary[string,string]]::new([StringComparer]::Ordinal)

function Assert-PlainDirectoryChain([string] $Directory) {
    for($entry=Get-Item -LiteralPath $Directory -Force;$entry;$entry=$entry.Parent){
        if($entry -isnot [IO.DirectoryInfo] -or !$entry.Exists -or ($entry.Attributes -band [IO.FileAttributes]::ReparsePoint)){
            throw 'Source fingerprints require existing, unredirected local directories.'
        }
    }
}

function Get-PublicInput([string] $Relative) {
    if(($Relative -cne '.cargo/config.toml' -and $Relative -cne '.gitattributes' -and $Relative -cnotmatch '\A[A-Za-z0-9_-][A-Za-z0-9_./-]*\z') -or
        @($Relative.Split('/')|Where-Object {$_ -eq '' -or $_ -eq '.' -or $_ -eq '..'}).Count){
        throw 'Unexpected repository-relative source name.'
    }
    $absolute=[IO.Path]::GetFullPath((Join-Path $root $Relative))
    if(!$absolute.StartsWith($root.TrimEnd('\')+'\',[StringComparison]::OrdinalIgnoreCase)){
        throw 'Source fingerprint may not leave the repository.'
    }
    Assert-PlainDirectoryChain ([IO.Path]::GetDirectoryName($absolute))
    $item=Get-Item -LiteralPath $absolute -Force
    if($item -isnot [IO.FileInfo] -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) -or
        $item.Length -le 0 -or $item.Length -gt $PortableMemberLimit){
        throw "Unexpected public build input: $Relative"
    }
    $item.FullName
}

function Add-ListedSource([string] $Name) {
    if(!$seen.Add($Name)){throw "Repeated or case-colliding public build input: $Name"}
}

function Add-AuditedSource([string] $Name,[string] $Expected) {
    if($Expected -cnotmatch '\A[a-f0-9]{64}\z'){throw "Invalid audited digest: $Name"}
    # The final sorted fingerprint loop verifies the real bytes, not just
    # the declared manifest/checksum. Keep one shared duplicate/case check.
    Add-ListedSource $Name
    $auditedHashes.Add($Name,$Expected.ToUpperInvariant())
}

function Add-VendoredSourceManifest {
    $manifest=Get-Content -Raw -Encoding UTF8 -LiteralPath (Get-PublicInput 'THIRD_PARTY_NOTICES/vendor-manifest.json') | ConvertFrom-Json -AsHashtable
    if($manifest.schema -ne 1 -or $manifest.packages.Count -ne $manifest.vendor_union_count -or !$manifest.packages.Count){
        throw 'Invalid audited vendor manifest.'
    }
    $rootPackages=[Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    foreach($package in $manifest.root_registry_allowlist){
        if(!$manifest.packages.ContainsKey([string]$package) -or !$rootPackages.Add([string]$package)){
            throw 'Invalid root registry allowlist in audited manifest.'
        }
    }
    if(!$rootPackages.Count){throw 'Empty root registry allowlist.'}
    [long]$sourceCount=0
    foreach($package in $manifest.packages.Keys){
        if($package -cnotmatch '\A[a-z][a-z0-9_-]*-[0-9]+(?:\.[0-9]+){2}\z'){
            throw 'Invalid audited vendored package directory.'
        }
        $entry=$manifest.packages[$package]
        if($entry.package -cne $package -or $entry.package_sha256 -cnotmatch '\A[a-f0-9]{64}\z' -or
            $entry.regular_files -ne $entry.vendor_file_manifest.Count -or !$entry.regular_files){
            throw "Invalid audited package declaration: $package"
        }
        $sourceCount += $entry.regular_files
        $checksumPath="vendor/$package/.cargo-checksum.json"
        Add-AuditedSource $checksumPath $entry.vendor_checksum_sha256
        $checksum=Get-Content -Raw -Encoding UTF8 -LiteralPath (Get-PublicInput $checksumPath) | ConvertFrom-Json -AsHashtable
        if($checksum.package -cne $entry.package_sha256 -or $checksum.files.Count -ne $entry.vendor_file_manifest.Count){
            throw "Registry checksum declaration differs from audit: $package"
        }
        foreach($relative in $entry.vendor_file_manifest.Keys){
            $hash=$entry.vendor_file_manifest[$relative]
            if(!$checksum.files.ContainsKey([string]$relative) -or $checksum.files[$relative] -cne $hash){
                throw "Registry checksum file map differs from audit: $package/$relative"
            }
            Add-AuditedSource "vendor/$package/$relative" $hash
        }
        foreach($relative in $entry.notices.Keys){
            if($package -ceq 'pulp-wasm-simd-flag-0.1.1' -and $relative -ceq 'LICENSE-upstream-MIT'){
                # This package has no bundled standalone license file. The
                # audited common upstream Pulp MIT text is the exact notice.
                $noticeSource=$manifest.packages['pulp-0.22.3'].vendor_file_manifest['LICENSE']
            }else{
                $noticeSource=$entry.vendor_file_manifest[$relative]
            }
            if($entry.notices[$relative] -cne $noticeSource){
                throw "Notice declaration differs from package audit: $package/$relative"
            }
            Add-AuditedSource "THIRD_PARTY_NOTICES/$package/$relative" $entry.notices[$relative]
        }
    }
    if($sourceCount -ne $manifest.vendor_regular_file_count){throw 'Audited vendor file count differs from manifest.'}
}

# The fingerprint describes build and packaging inputs; QA fixtures should
# have their own test-run manifest. It never receives a recursive user path.
Assert-PlainDirectoryChain $root
Assert-PlainDirectoryChain ([IO.Path]::GetDirectoryName($dest))
if(Test-Path -LiteralPath $dest){throw 'Source inventory output already exists.'}
Push-Location -LiteralPath $root
try {
    [void](Read-PortableReleaseLicense $root)
    $fixed=@(
        'Cargo.toml','Cargo.lock','.cargo/config.toml','.gitattributes','engine-backends/gemm-pulp/Cargo.toml','engine-backends/gemm-pulp/src/lib.rs',
        'THIRD_PARTY_NOTICES/vendor-manifest.json','LICENSE','licenses/libm-0.2.15-LICENSE.txt','licenses/RUAT-DISTRIBUTION-LICENSES-v1.txt',
        'validation/check_distribution_notices.py','validation/check_linux_portable_pilot.py',
        'src/report.html','tools/xlsx/XlsxPackage.cs',
        'ui/bridge.rs','ui/workbench.html','examples/offline.rs','data/catalog.tsv','projects/rc.ruat',
        'examples/fit.m','examples/solve.m','examples/signal.m','examples/frequency.m','examples/sparse.m',
        'desktop/build.ps1','desktop/model-library.tsv','desktop/portable-rust-inputs.txt',
        'desktop/portable-README.txt','desktop/portable-common.ps1','desktop/package-portable.ps1',
        'desktop/verify-portable.ps1','desktop/fingerprint-portable-source.ps1',
        'desktop/measure-portable.ps1','desktop/measure-app-start.ps1','desktop/probe-portable-builds.ps1'
    )
    foreach($name in $fixed){Add-ListedSource $name}
    # Vendor source files, checksum metadata and notices are individually
    # named by the audited manifest, not found by arbitrary recursive scan.
    Add-VendoredSourceManifest

    # This explicit release roster is built from verified public blobs and
    # the approved 0.5 additions. A source archive needs no .git directory.
    $rust=@(Get-Content -Encoding UTF8 -LiteralPath (Get-PublicInput 'desktop/portable-rust-inputs.txt'))
    if($rust.Count -lt 2 -or 'src/lib.rs' -cnotin $rust -or 'src/main.rs' -cnotin $rust){
        throw 'Unable to establish the bounded Rust build inventory.'
    }
    foreach($name in $rust){
        if($name -cnotmatch '\Asrc/(?:[a-z0-9_-]+/)*[a-z0-9_-]+(?:\.[a-z0-9_-]+)*\.rs\z'){
            throw 'Unsupported name in public Rust build inventory.'
        }
        Add-ListedSource $name
    }

    # Parse, do not execute, the native builder's single literal source list.
    # Pure V0.5 neither pulls an external managed helper nor walks the desktop.
    $tokens=$null;$errors=$null
    $ast=[Management.Automation.Language.Parser]::ParseFile((Get-PublicInput 'desktop/build.ps1'),[ref]$tokens,[ref]$errors)
    if($errors.Count){throw 'Cannot parse the desktop source roster.'}
    $assignments=@($ast.FindAll({
        param($node)
        $node -is [Management.Automation.Language.AssignmentStatementAst] -and
            $node.Left -is [Management.Automation.Language.VariableExpressionAst] -and
            $node.Left.VariablePath.UserPath -ieq 'sources'
    },$true))
    if($assignments.Count -ne 1){throw 'The desktop source roster changed; review its public inputs.'}
    $roster='\A\$sources\s*=\s*@\((?<items>\s*''[A-Za-z0-9_]+\.cs''(?:\s*,\s*''[A-Za-z0-9_]+\.cs'')*\s*)\)\s*\|\s*ForEach-Object\s*\{\s*Join-Path\s+\$PSScriptRoot\s+\$_\s*\}\z'
    $baseRoster=[regex]::Match($assignments[0].Extent.Text,$roster)
    if(!$baseRoster.Success){throw 'Expected a literal pure Workbench source list.'}
    $desktop=@([regex]::Matches($baseRoster.Groups['items'].Value,"'(?<name>[A-Za-z0-9_]+\.cs)'"))
    if($desktop.Count -lt 2 -or $desktop.Count -gt 256){throw 'Unexpected native build source count.'}
    foreach($entry in $desktop){Add-ListedSource ('desktop/'+$entry.Groups['name'].Value)}

    $library=@(Get-Content -Encoding UTF8 -LiteralPath (Get-PublicInput 'desktop/model-library.tsv'))
    if($library.Count -lt 2 -or $library.Count -gt 257 -or $library[0] -cne 'RUAT-MODEL-LIBRARY 1'){
        throw 'Invalid built-in model roster.'
    }
    foreach($line in ($library|Select-Object -Skip 1)){
        if(!$line.Trim()){continue}
        $fields=$line.Split([char]9)
        if($fields.Length -ne 11 -or $fields[1] -cnotmatch '\A[a-z][a-z0-9-]{0,39}\.(graph|ruat)\z' -or
            $fields[10] -cnotmatch '\A[A-F0-9]{64}\z'){
            throw 'Invalid compiled model declaration.'
        }
        $name='projects/'+$fields[1]
        if((Get-FileHash -LiteralPath (Get-PublicInput $name) -Algorithm SHA256).Hash -cne $fields[10]){
            throw "Built-in model bytes differ from the declared digest: $name"
        }
        Add-ListedSource $name
    }

    [string[]]$files=@($seen)
    [Array]::Sort($files,[StringComparer]::Ordinal)
    $lines=foreach($f in $files){
        $hash=(Get-FileHash -LiteralPath (Get-PublicInput $f) -Algorithm SHA256).Hash
        if($auditedHashes.ContainsKey($f) -and $hash -cne $auditedHashes[$f]){throw "Audited vendor/notice bytes differ: $f"}
        $hash+'  '+$f
    }
    $stream=[IO.FileStream]::new($dest,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
    try {
        [byte[]]$bytes=$PortableUtf8.GetBytes(($lines -join [char]10)+[char]10)
        $stream.Write($bytes,0,$bytes.Length)
        $stream.Flush($true)
    }finally{$stream.Dispose()}
    [pscustomobject]@{files=$lines.Count;sha256=(Get-FileHash -LiteralPath $dest -Algorithm SHA256).Hash}
}finally{Pop-Location}
