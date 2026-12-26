param(
    [Parameter(Mandatory=$true)][string] $AppDirectory,
    [Parameter(Mandatory=$true)][string] $OutputFile,
    [Parameter(Mandatory=$true)][ValidateSet('RUAT-DISTRIBUTION-LICENSES 1')][string] $LicenseProfile
)
$ErrorActionPreference='Stop'
. (Join-Path $PSScriptRoot 'portable-common.ps1')
Add-Type -AssemblyName System.IO.Compression
$source=Local-PortablePath $AppDirectory
$destination=Local-PortablePath $OutputFile
if([IO.Path]::GetExtension($destination) -ine '.zip'){throw 'Expected a new .zip output path.'}
if(Test-Path -LiteralPath $destination){throw 'Refusing to replace an existing package.'}
$folder=[IO.Path]::GetDirectoryName($destination)
if(!(Test-Path -LiteralPath $folder -PathType Container)){throw 'Choose an existing output directory.'}
Assert-PlainPortableDirectoryChain $folder

Assert-PlainPortableDirectoryChain $source
[byte[]]$releaseLicense=Read-PortableReleaseLicense (Join-Path $PSScriptRoot '..')
[byte[]]$appLicense=Read-PortableFile (Join-Path $source 'LICENSE.txt')
if($LicenseProfile -cne $PortableReleaseLicenseProfile -or (Portable-Hash $appLicense) -cne (Portable-Hash $releaseLicense)){throw 'Build pair is missing its exact reviewed distribution license.'}
$members=[ordered]@{}
foreach($name in @('RUAT.Workbench.exe','ruat.exe')){$members[$name]=Read-PortableFile (Join-Path $source $name)}
$members['LICENSE.txt']=$appLicense
$members['README.txt']=Read-PortableFile (Join-Path $PSScriptRoot 'portable-README.txt')
if(!$PortableUtf8.GetString([byte[]]$members['README.txt']).Contains($PortableReleaseLicenseMarker)){throw 'Missing explicit distribution profile in package README.'}
$members['SHA256SUMS.txt']=$PortableUtf8.GetBytes((Portable-Manifest $members))

$temp=Join-Path $folder ('.ruat-portable-'+[Guid]::NewGuid().ToString('N')+'.tmp')
$owned=$false
try{
    $stream=[IO.FileStream]::new($temp,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
    $owned=$true
    try{
        $zip=[IO.Compression.ZipArchive]::new($stream,[IO.Compression.ZipArchiveMode]::Create,$true,$PortableUtf8)
        try{
            $epoch=[DateTimeOffset]::new(2000,1,1,0,0,0,[TimeSpan]::Zero)
            foreach($name in $members.Keys){
                $entry=$zip.CreateEntry($name,[IO.Compression.CompressionLevel]::NoCompression)
                $entry.LastWriteTime=$epoch
                $entry.ExternalAttributes=0
                $member=$entry.Open()
                try {
                    [byte[]]$bytes=$members[$name]
                    $member.Write($bytes,0,$bytes.Length)
                }finally{$member.Dispose()}
            }
        }finally{$zip.Dispose()}
        $stream.Flush($true)
    }finally{$stream.Dispose()}
    [IO.File]::Move($temp,$destination)
    $owned=$false
    [pscustomobject]@{path=$destination;zip_sha256=(Get-FileHash -LiteralPath $destination -Algorithm SHA256).Hash;
        bytes=(Get-Item -LiteralPath $destination).Length;members=$members.Keys -join ', ';license_profile=$LicenseProfile;license_sha256=(Portable-Hash $appLicense)}
}finally{
    if($owned -and (Test-Path -LiteralPath $temp -PathType Leaf)){[IO.File]::Delete($temp)}
}

