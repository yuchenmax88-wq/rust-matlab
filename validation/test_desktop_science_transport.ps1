# Optional Windows C#5 receiver validation; consumes public-synthetic protocol
# frames and Python-independent expectations already generated in C27 evidence.
# Not a WinForms visual test. Writes only one temporary executable.
param([Parameter(Mandatory=$true)][string]$FixtureDirectory)
$ErrorActionPreference='Stop'
$csc=Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
$src=Join-Path $PSScriptRoot '..\desktop\ScienceProjectClient.cs'
$probe=Join-Path $PSScriptRoot 'science_review_transport_probe.cs'
$work=Join-Path ([IO.Path]::GetTempPath()) ('ruat-review-probe-'+[guid]::NewGuid().ToString('N'))
[void](New-Item -Path $work -ItemType Directory)
try {
    $exe=Join-Path $work 'probe.exe'
    & $csc /nologo /langversion:5 /target:exe "/out:$exe" $src $probe
    if($LASTEXITCODE -ne 0){throw 'C# receiver/probe failed to compile.'}
    $o=Get-Content -LiteralPath (Join-Path $FixtureDirectory 'summary.json') -Raw | ConvertFrom-Json
    foreach($e in $o.cases.psobject.Properties){
        $v=$e.Value
        $want=($v.version,$v.coverage[0],$v.coverage[1],$v.project_sha,$v.capture_sha,$v.engineering_sha,$v.preview_sha) -join ' '
        $got=& $exe read (Join-Path $FixtureDirectory ($e.Name+'.frame'))
        if($LASTEXITCODE -ne 0 -or $got -cne $want){throw ('C# frame mismatch: '+$e.Name)}
    }
    foreach($e in $o.invalid_frames_reference_receiver.psobject.Properties){
        & $exe reject (Join-Path $FixtureDirectory ('wire-bad-'+$e.Name+'.frame'))
        if($LASTEXITCODE -ne 0){throw ('C# did not refuse: '+$e.Name)}
    }
    Write-Output 'Windows C# protocol parity passed (not WinForms rendering).'
} finally {
    if(Test-Path -LiteralPath $work){Remove-Item -LiteralPath $work -Force -Recurse}
}
