# Écrit la fiche de mise à jour signée d'un installateur.
# Le texte signé est le même que dans read_sheet (g3control/src/update.rs).
param([Parameter(Mandatory)][string]$Installateur, [Parameter(Mandatory)][string]$Version, [Parameter(Mandatory)][string]$Fiche)
$ErrorActionPreference = 'Stop'
$sha = (Get-FileHash -Algorithm SHA256 $Installateur).Hash.ToLower()
$taille = (Get-Item $Installateur).Length
$cle = [Security.Cryptography.ECDsa]::Create()
$cle.ImportFromPem($env:UPDATE_SIGNING_KEY)
$texte = [Text.Encoding]::UTF8.GetBytes("g3control`n$Version`n$taille`n$sha`n")
$signature = -join ($cle.SignData($texte, [Security.Cryptography.HashAlgorithmName]::SHA256) | ForEach-Object { $_.ToString('x2') })
$chemin = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Fiche)
[IO.File]::WriteAllText($chemin, "version=$Version`nsize=$taille`nsha256=$sha`nsignature=$signature`n")
