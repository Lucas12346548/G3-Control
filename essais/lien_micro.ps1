# Essai réel du bouton « lien » : une application joue un son sur une sortie, et on écoute
# ce que Discord recevrait (la sortie du câble virtuel), bouton éteint puis allumé.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$dossier = "$env:RUNNER_TEMP\son"
New-Item -ItemType Directory -Force $dossier | Out-Null
Set-Location $dossier

# Sert aussi à vérifier le mélange après un changement du volume ou du retour casque
function Faire-Confiance($dossierPilote) {
    foreach ($cat in Get-ChildItem $dossierPilote -Recurse -Include *.cat, *.sys) {
        $cert = (Get-AuthenticodeSignature $cat.FullName).SignerCertificate
        if ($cert) {
            $magasin = New-Object System.Security.Cryptography.X509Certificates.X509Store('TrustedPublisher', 'LocalMachine')
            $magasin.Open('ReadWrite'); $magasin.Add($cert); $magasin.Close()
        }
    }
}
Start-Service audiosrv -ErrorAction SilentlyContinue
# Windows Server refuse l'écoute d'une entrée tant que l'accès au micro n'est pas autorisé
foreach ($racine in 'HKLM:', 'HKCU:') {
    foreach ($sous in 'microphone', 'microphone\NonPackaged') {
        $cle = "$racine\SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\$sous"
        New-Item -Path $cle -Force | Out-Null
        Set-ItemProperty -Path $cle -Name Value -Value Allow
    }
}

# Première carte virtuelle : le câble, comme chez l'utilisateur
curl.exe -sS -L --fail -o cable.zip https://download.vb-audio.com/Download_CABLE/VBCABLE_Driver_Pack46.zip
Expand-Archive cable.zip cable -Force
Faire-Confiance cable
$p = Start-Process "$dossier\cable\VBCABLE_Setup_x64.exe" -ArgumentList '-i', '-h' -WorkingDirectory "$dossier\cable" -PassThru
if (-not $p.WaitForExit(120000)) { throw 'installation du câble sans réponse' }

# Deuxième carte virtuelle, signée par le même éditeur : le « casque » sur lequel l'application joue
curl.exe -sS -L --fail -o vm.zip https://download.vb-audio.com/Download_CABLE/VoicemeeterSetup_v1134.zip
Expand-Archive vm.zip vm -Force
$exe = Get-ChildItem vm -Recurse -Filter *.exe | Where-Object Name -match 'setup' | Select-Object -First 1
if (-not $exe) { Get-ChildItem vm -Recurse | ForEach-Object { Write-Host $_.FullName }; throw 'installateur Voicemeeter introuvable' }
Faire-Confiance vm
$p = Start-Process $exe.FullName -ArgumentList '-i', '-h' -WorkingDirectory $exe.DirectoryName -PassThru
if (-not $p.WaitForExit(150000)) { throw 'installation de la deuxième carte sans réponse' }
Restart-Service audiosrv -Force
Start-Sleep 10
Get-PnpDevice -Class AudioEndpoint -ErrorAction SilentlyContinue | ForEach-Object { Write-Host "périph : $($_.FriendlyName) $($_.Status)" }

$son = "$env:GITHUB_WORKSPACE\nouveau\son.exe"
$g3 = "$env:GITHUB_WORKSPACE\nouveau\g3control.exe"

function Mesurer([bool]$allume, [string]$piste) {
    Get-Process g3control, son -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep 2
    $reglages = "$env:APPDATA\g3control"
    Remove-Item $reglages -Recurse -Force -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force $reglages | Out-Null
    $profil = @{ assign = @(@($piste), @(), @(), @()); to_mic = @($allume, $false, $false, $false) } | ConvertTo-Json -Depth 4
    [IO.File]::WriteAllText("$reglages\profile.json", $profil)
    Start-Process $g3 -ArgumentList '--background' | Out-Null
    Start-Sleep 4
    $joue = Start-Process $son -ArgumentList 'jouer', '"Voicemeeter VAIO"' -PassThru -NoNewWindow -RedirectStandardOutput joue.txt
    $lignes = & $son ecouter 'CABLE Output' 34
    $g = Get-Process g3control -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($g) { $c = Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -Filter "IDProcess=$($g.Id)"; Write-Host "RESULTAT mémoire, bouton $(if ($allume) { 'allumé' } else { 'éteint' }) : $([math]::Round($c.WorkingSetPrivate / 1MB, 1)) Mo" }
    $trous = @($lignes | Where-Object { $_ -match '^seconde\s+([3-7]|2[5-9]|3[01]) : 0[.,][0-2]' }).Count
    if ($allume) { Write-Host "RESULTAT secondes à 100 % avec un son faible ou coupé : $trous" }
    $joue.WaitForExit()
    Get-Content joue.txt | Write-Host
    $lignes | Write-Host
    $niveaux = @{}
    foreach ($l in $lignes) { if ($l -match '^seconde\s+(\d+) : ([\d.,]+)') { $niveaux[[int]$Matches[1]] = [double]($Matches[2] -replace ',', '.') } }
    # milieu de chaque tranche de 8 secondes : 100 %, 25 %, muet, 100 %
    return @(@(3, 4, 5), @(11, 12, 13), @(19, 20, 21), @(27, 28, 29) | ForEach-Object { ($_ | ForEach-Object { $niveaux[$_] } | Measure-Object -Average).Average })
}

Write-Host '=== bouton éteint'
$eteint = Mesurer $false 'son'
Write-Host '=== bouton allumé'
$allume = Mesurer $true 'son'
Write-Host '=== piste « Volume principal », bouton allumé'
$tout = Mesurer $true 'Volume principal'
Get-Process g3control, son -ErrorAction SilentlyContinue | Stop-Process -Force

$f = { param($n) ($n | ForEach-Object { '{0:N3}' -f $_ }) -join '  ' }
Write-Host "RESULTAT éteint          (100 %, 25 %, muet, 100 %) : $(& $f $eteint)"
Write-Host "RESULTAT allumé          (100 %, 25 %, muet, 100 %) : $(& $f $allume)"
Write-Host "RESULTAT volume principal (100 %, 25 %, muet, 100 %) : $(& $f $tout)"
if (($eteint | Measure-Object -Maximum).Maximum -gt 0.01) { throw 'du son arrive alors que le bouton est éteint' }
if ($allume[0] -lt 0.1) { throw 'bouton allumé : rien n''arrive dans le câble' }
if ($tout[0] -lt 0.1) { throw 'volume principal : rien n''arrive dans le câble' }
