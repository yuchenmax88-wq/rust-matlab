# Helpers for the local portable ZIP. No process execution or package discovery.
$PortableMemberLimit = 8 * 1024 * 1024
$PortableArchiveLimit = 26 * 1024 * 1024
$PortableUtf8 = [Text.UTF8Encoding]::new($false,$true)
$PortableRequired = @('RUAT.Workbench.exe','ruat.exe','LICENSE.txt','README.txt','SHA256SUMS.txt')

function Local-PortablePath([string] $Path) {
    $p=[IO.Path]::GetFullPath($Path)
    if($p -notmatch '\A[A-Za-z]:\\'){throw 'Portable packaging requires a local drive path.'}
    $drive=[IO.DriveInfo]::new([IO.Path]::GetPathRoot($p))
    if($drive.DriveType -eq [IO.DriveType]::Network){throw 'Mapped network drives are not supported.'}
    return $p
}

function Read-LimitedPortableStream([IO.Stream] $Stream,[int] $Limit) {
    $memory=[IO.MemoryStream]::new()
    try {
        $buf=[byte[]]::new(65536)
        while(($n=$Stream.Read($buf,0,$buf.Length)) -gt 0) {
            if($memory.Length+$n -gt $Limit){throw "Portable member exceeds $Limit bytes."}
            $memory.Write($buf,0,$n)
        }
        if($memory.Length -eq 0){throw 'Empty portable member.'}
        return ,$memory.ToArray()
    }finally{
        $memory.Dispose()
    }
}

function Read-PortableFile([string] $Path) {
    $entry=Get-Item -LiteralPath $Path
    if($entry.PSIsContainer -or ($entry.Attributes -band [IO.FileAttributes]::ReparsePoint)){
        throw "Not a plain package input: $($entry.Name)"
    }
    $stream=[IO.File]::Open($entry.FullName,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
    try { return ,(Read-LimitedPortableStream $stream $PortableMemberLimit) }
    finally { $stream.Dispose() }
}

function Portable-Hash([byte[]] $Bytes) {
    $sha=[Security.Cryptography.SHA256]::Create()
    try {return [BitConverter]::ToString($sha.ComputeHash($Bytes)).Replace('-','')}
    finally {$sha.Dispose()}
}

function Portable-Manifest($Members) {
    $rows=foreach($key in $Members.Keys){
        if($key -cne 'SHA256SUMS.txt'){"$(Portable-Hash $Members[$key])  $key"}
    }
    return ($rows -join [char]10)+[char]10
}


# Fixed source-scoped release notice profile. The project root LICENSE is unchanged.
# These expected digests are independent of the package's own SHA256SUMS.
$PortableReleaseLicenseProfile = 'RUAT-DISTRIBUTION-LICENSES 1'
$PortableReleaseLicenseSha256 = 'C004FA15D8D6B878B9705C4C55BA3D5AB97239925CDC005E06FD0794C924652B'
$PortableLegacyLicenseSha256 = '2D74D85F7125831BE255473B5C6E19E14AC823C6649A90E2286283BE36B427E3'
$PortableReleaseLicenseMarker = 'License profile: RUAT-DISTRIBUTION-LICENSES 1'

function Assert-PlainPortableDirectoryChain([string] $Path) {
    for($d=Get-Item -LiteralPath (Local-PortablePath $Path) -Force;$d;$d=$d.Parent){
        if($d -isnot [IO.DirectoryInfo] -or !$d.Exists -or ($d.Attributes -band [IO.FileAttributes]::ReparsePoint)){
            throw 'Release notice and package inputs require existing, unredirected local directories.'
        }
    }
}
function Read-ReleaseNoticeInput([string] $Root,[string] $Name) {
    # Callers use only the fixed release input list below.
    $path=Join-Path (Local-PortablePath $Root) $Name
    Assert-PlainPortableDirectoryChain ([IO.Path]::GetDirectoryName($path))
    return ,(Read-PortableFile $path)
}
function Read-PortableReleaseLicense([string] $Root) {
    [byte[]]$mit=Read-ReleaseNoticeInput $Root 'LICENSE'
    [byte[]]$upstream=Read-ReleaseNoticeInput $Root 'licenses/libm-0.2.15-LICENSE.txt'
    [byte[]]$notice=Read-ReleaseNoticeInput $Root 'licenses/RUAT-DISTRIBUTION-LICENSES-v1.txt'
    [byte[]]$derivative=Read-ReleaseNoticeInput $Root 'src/physics/unified/historical_exp.rs'
    if((Portable-Hash $mit) -cne $PortableLegacyLicenseSha256 -or
       (Portable-Hash $upstream) -cne '3823DDA7CF046602F4B4E77EC8E227863DC4736037CC85BB33D9F19FEBE16BB7' -or
       (Portable-Hash $notice) -cne $PortableReleaseLicenseSha256){
        throw 'Original MIT, upstream license or canonical distribution notice differs from the independently reviewed profile.'
    }
    $sun=[regex]::Matches($PortableUtf8.GetString($derivative),'(?s)/\* origin: FreeBSD /usr/src/lib/msun/src/s_expm1\.c \*/\n/\*\n.*?\n \*/\n')
    if($sun.Count -ne 1 -or (Portable-Hash ($PortableUtf8.GetBytes($sun[0].Value))) -cne '3BA10CD82FBAE064287EE39DC35EAC5BBFE75EEC6FA2D0B9CE946BC224B793F1'){
        throw 'The original Sun/FreeBSD permission notice is missing or changed.'
    }
    return ,$notice
}
