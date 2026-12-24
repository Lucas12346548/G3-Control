# Compare la consommation de la version publiée et de la version du dépôt, fenêtre fermée,
# avec la voix mélangée dans un câble virtuel (comme chez un utilisateur de Discord).
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$dossier = "$env:RUNNER_TEMP\conso"
New-Item -ItemType Directory -Force $dossier | Out-Null
$racine = $env:GITHUB_WORKSPACE
Set-Location $dossier

function Faire-Confiance($d) {
    foreach ($f in Get-ChildItem $d -Recurse -Include *.cat, *.sys) {
        $cert = (Get-AuthenticodeSignature $f.FullName).SignerCertificate
        if ($cert) { $m = New-Object System.Security.Cryptography.X509Certificates.X509Store('TrustedPublisher', 'LocalMachine'); $m.Open('ReadWrite'); $m.Add($cert); $m.Close() }
    }
}
Start-Service audiosrv -ErrorAction SilentlyContinue
foreach ($base in 'HKLM:', 'HKCU:') { foreach ($sous in 'microphone', 'microphone\NonPackaged') {
    $cle = "$base\SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\$sous"
    New-Item -Path $cle -Force | Out-Null; Set-ItemProperty -Path $cle -Name Value -Value Allow
} }
foreach ($carte in @(@('cable', 'VBCABLE_Driver_Pack46', 'VBCABLE_Setup_x64.exe'), @('vm', 'VoicemeeterSetup_v1134', '*setup*.exe'))) {
    $nom, $zip, $setup = $carte
    curl.exe -sS -L --fail -o "$nom.zip" "https://download.vb-audio.com/Download_CABLE/$zip.zip"
    Expand-Archive "$nom.zip" $nom -Force
    Faire-Confiance $nom
    $exe = Get-ChildItem $nom -Recurse -Filter $setup | Select-Object -First 1
    $p = Start-Process $exe.FullName -ArgumentList '-i', '-h' -WorkingDirectory $exe.DirectoryName -PassThru
    if (-not $p.WaitForExit(150000)) { throw "installation de $nom sans réponse" }
}
Restart-Service audiosrv -Force
Start-Sleep 10

# Les noms des cartes changent d'une machine à l'autre : ils sont relus tels que Windows les donne aux programmes
function Noms($arguments) { & "$racine\son.exe" @arguments 2>$null | ForEach-Object { if ($_ -match ' : (.+)$') { $Matches[1].Trim() } } }
$rendus = @(Noms 'jouer', 'aucune-carte')
$entrees = @(Noms 'ecouter', 'aucune-carte', '1')
$cableIn = $rendus | Where-Object { $_ -match '\(VB-Audio Virtual Cable\)' -and $_ -notmatch '^CABLE In ' } | Select-Object -First 1
$cableOut = $entrees | Where-Object { $_ -match '\(VB-Audio Virtual Cable\)' } | Select-Object -First 1
$vm = @('^Voicemeeter Input ', '^Speakers \(VB-Audio Voicemeeter', 'Voicemeeter') | ForEach-Object { $m = $_; $rendus | Where-Object { $_ -match $m } } | Select-Object -First 1
Write-Host "cartes : $cableIn | $cableOut | $vm"
if (-not ($cableIn -and $cableOut -and $vm)) { $rendus + $entrees | ForEach-Object { Write-Host "  $_" }; throw 'cartes virtuelles introuvables' }

$profil = @{ welcome = $false; discord_auto = $false; auto_done = $true; mic_on = $true; monitor_on = $true
    input = $cableOut; output = $vm
    monitor_dev = $cableIn; assign = @(@('Discord'), @('Volume principal'), @('brave'), @('Micro Windows')) } | ConvertTo-Json -Depth 4

function Mesurer($nom, $exe) {
    $reglages = "$env:APPDATA\g3control"
    Remove-Item $reglages -Recurse -Force -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force $reglages | Out-Null
    [IO.File]::WriteAllText("$reglages\profile.json", $profil)
    $p = Start-Process $exe -ArgumentList '--background' -PassThru
    Start-Sleep 40
    function Lire { Get-CimInstance Win32_Process -Filter "ProcessId=$($p.Id)" }
    $avant = Lire; $p.Refresh(); $cpu = $p.TotalProcessorTime.TotalSeconds; $debut = Get-Date
    $memoire = @()
    while (((Get-Date) - $debut).TotalSeconds -lt 200) {
        Start-Sleep 4
        $memoire += (Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -Filter "IDProcess=$($p.Id)").WorkingSetPrivate / 1MB
    }
    $apres = Lire; $p.Refresh(); $duree = ((Get-Date) - $debut).TotalSeconds
    $m = $memoire | Measure-Object -Average -Minimum -Maximum
    $pct = ($p.TotalProcessorTime.TotalSeconds - $cpu) / $duree * 100
    $minutes = $duree / 60
    Write-Host ("RESULTAT {0} : processeur {1:N2} % d'un coeur, mémoire moyenne {2:N2} Mo (de {3:N1} à {4:N1}), écrit {5:N0} Ko/min, lu {6:N0} Ko/min, défauts de page {7:N0}/min, fils {8}" -f `
        $nom, $pct, $m.Average, $m.Minimum, $m.Maximum, (($apres.WriteTransferCount - $avant.WriteTransferCount) / 1KB / $minutes),
        (($apres.ReadTransferCount - $avant.ReadTransferCount) / 1KB / $minutes), (($apres.PageFaults - $avant.PageFaults) / $minutes), $p.Threads.Count)
    Stop-Process -Id $p.Id -Force; Start-Sleep 3
}
foreach ($tour in 1, 2) {
    Mesurer "ancienne, tour $tour" "$racine\ancien\g3control.exe"
    Mesurer "nouvelle, tour $tour" "$racine\nouveau\g3control.exe"
}
# son.exe laisse un code d'erreur en listant les cartes : l'essai, lui, a réussi
exit 0
