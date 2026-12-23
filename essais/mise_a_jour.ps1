# Essai de la mise à jour sur un vrai Windows, avec un serveur local et une clé jetable.
$ErrorActionPreference = 'Stop'
$exe = (Resolve-Path 'essai/g3control.exe').Path
$env:UPDATE_SIGNING_KEY = Get-Content -Raw 'essai/cle.pem'
$site = Join-Path $PWD 'site'
$releases = Join-Path $site 'Lucas12346548/G3-Control/releases'
New-Item -ItemType Directory -Force "$releases/latest/download", "$releases/download/v9.0" | Out-Null
$installateur = "$releases/download/v9.0/MAONO_G3_Control_Setup.exe"
$fiche = "$releases/latest/download/g3control-update.txt"
Copy-Item 'essai/faux.exe' $installateur
./g3control-installeur/fiche.ps1 -Installateur $installateur -Version 9.0.0 -Fiche $fiche
$serveur = Start-Process python -ArgumentList '-m', 'http.server', '8765', '--bind', '127.0.0.1', '--directory', $site -PassThru -WindowStyle Hidden
Start-Sleep 3
$recu = Join-Path $env:APPDATA 'g3control/maj/MAONO_G3_Control_Setup.exe.lance.txt'
function Attendre($quoi, $code) { if ($LASTEXITCODE -ne $code) { throw "$quoi : code $LASTEXITCODE au lieu de $code" } }
try {
    $trouve = (& $exe --maj-verifier | Out-String).Trim(); Attendre 'recherche' 0
    if ($trouve -ne '9.0') { throw "version trouvée : '$trouve'" }
    & $exe --maj-installer | Out-Null; Attendre 'installation' 0
    Start-Sleep 5
    if (-not (Select-String -Quiet -SimpleMatch '/VERYSILENT' $recu)) { throw "l'installateur n'a pas été lancé" }
    Remove-Item -Recurse -Force (Split-Path $recu)

    # Installateur modifié après la signature : refusé
    Add-Content -Path $installateur -Value 'x' -NoNewline
    & $exe --maj-installer | Out-Null; Attendre 'installateur modifié' 2
    # Fiche modifiée : refusée
    (Get-Content -Raw $fiche).Replace('9.0.0', '9.9.0') | Set-Content -NoNewline $fiche
    & $exe --maj-verifier | Out-Null; Attendre 'fiche modifiée' 1
    if (Test-Path $recu) { throw 'un installateur refusé a été lancé' }
    Write-Host 'Mise à jour : tous les essais sont bons.'
} finally { Stop-Process -Id $serveur.Id -Force }
# Le dernier essai rend un code 1 attendu : le script, lui, a réussi.
exit 0
