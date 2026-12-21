param(
  [Parameter(Mandatory)]
  [string]$Path,
  [switch]$RequireSignature
)

$ErrorActionPreference = 'Stop'
$file = (Get-Item -LiteralPath $Path -ErrorAction Stop).FullName
if (!$RequireSignature) {
  if ((Get-AuthenticodeSignature -LiteralPath $file).Status -ne 'NotSigned') {
    throw "Expected unsigned CI artifact $file"
  }
  return
}
$kits = Join-Path ${env:ProgramFiles(x86)} 'Windows Kits\10\bin'
$tool = Get-ChildItem -Path "$kits\*\x64\signtool.exe", "$kits\*\arm64\signtool.exe" -File |
  Where-Object { $_.Directory.Name -eq 'x64' -or $env:PROCESSOR_ARCHITECTURE -eq 'ARM64' } |
  Sort-Object { [version]$_.Directory.Parent.Name } -Descending |
  Select-Object -First 1
if (!$tool) { throw 'Windows SDK SignTool missing' }
# Keep the verbose certificate report out of public logs. Warnings fail too.
& $tool.FullName verify /pa /all /tw /v $file *> $null
if ($LASTEXITCODE -ne 0) { throw 'SignTool trust or timestamp check failed' }
$sig = Get-AuthenticodeSignature -LiteralPath $file
if ($sig.Status -ne 'Valid' -or $sig.SignatureType -ne 'Authenticode' -or
    !$sig.TimeStamperCertificate) {
  throw 'Invalid or untimestamped Authenticode signature'
}
$fields = @{}
foreach ($rdn in $sig.SignerCertificate.SubjectName.EnumerateRelativeDistinguishedNames()) {
  if ($rdn.HasMultipleElements) { throw 'Unexpected certificate attribute group' }
  $oid = $rdn.GetSingleElementType().Value
  # Permit CN, organization, locality, state and country only.
  if ($oid -notin @('2.5.4.3','2.5.4.10','2.5.4.7','2.5.4.8','2.5.4.6') -or
      $fields.ContainsKey($oid)) {
    throw 'Unexpected or duplicate certificate subject field'
  }
  $fields[$oid] = $rdn.GetSingleElementValue()
}
if ($fields['2.5.4.3'] -cne 'Scryer Media LLC' -or
    $fields['2.5.4.10'] -cne 'Scryer Media LLC') {
  throw 'Wrong publisher'
}
Write-Host "Verified timestamped Scryer Media LLC signature on $file"
