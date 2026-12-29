# Volume du micro et reconnaissance de Discord, sur un vrai Windows avec deux cartes son virtuelles.
# Le câble sert de faux micro, une sortie Voicemeeter reçoit ce que G3 envoie.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$dossier = "$env:RUNNER_TEMP\micro"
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
function Noms($arguments) { & "$racine\nouveau\son.exe" @arguments 2>$null | ForEach-Object { if ($_ -match ' : (.+)$') { $Matches[1].Trim() } } }
$rendus = @(Noms 'jouer', 'aucune-carte')
$entrees = @(Noms 'ecouter', 'aucune-carte', '1')
$cableIn = $rendus | Where-Object { $_ -match '\(VB-Audio Virtual Cable\)' -and $_ -notmatch '^CABLE In ' } | Select-Object -First 1
$cableOut = $entrees | Where-Object { $_ -match '\(VB-Audio Virtual Cable\)' } | Select-Object -First 1
$vm = @('^Voicemeeter Input ', '^Speakers \(VB-Audio Voicemeeter', 'Voicemeeter') | ForEach-Object { $m = $_; $rendus | Where-Object { $_ -match $m } } | Select-Object -First 1
Write-Host "cartes : $cableIn | $cableOut | $vm"
if (-not ($cableIn -and $cableOut -and $vm)) { $rendus + $entrees | ForEach-Object { Write-Host "  $_" }; throw 'cartes virtuelles introuvables' }

$son = "$racine\nouveau\son.exe"
$g3 = "$racine\nouveau\g3control.exe"
$reglages = "$env:APPDATA\g3control"

try { Set-DisplayResolution -Width 1600 -Height 900 -Force | Out-Null } catch { Write-Host "résolution inchangée : $_" }
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class W {
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref POINT p);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, uint d, UIntPtr e);
    public struct POINT { public int X, Y; }
}
'@
function Ouvrir-Soundboard {
    $h = (Get-Process g3control | Where-Object MainWindowHandle -ne 0 | Select-Object -First 1).MainWindowHandle
    if (-not $h) { throw 'fenêtre de G3 introuvable' }
    [void][W]::SetForegroundWindow($h)
    $pt = New-Object W+POINT; [void][W]::ClientToScreen($h, [ref]$pt)
    [void][W]::SetCursorPos($pt.X + 436, $pt.Y + 28); Start-Sleep -Milliseconds 150
    [void][W]::SetCursorPos($pt.X + 440, $pt.Y + 28); Start-Sleep -Milliseconds 250
    [W]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 90; [W]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
}

function Lancer($volume, $arguments) {
    Get-Process g3control -ErrorAction SilentlyContinue | Stop-Process -Force
    Start-Sleep 2
    Remove-Item $reglages -Recurse -Force -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force $reglages | Out-Null
    $profil = @{ welcome = $false; discord_auto = $false; auto_done = $true; mic_on = $true; monitor_on = $false; mic_volume = $volume
        input = $cableOut; output = $vm } | ConvertTo-Json
    [IO.File]::WriteAllText("$reglages\profile.json", $profil)
    # Sinon les nouveautés couvrent la fenêtre et le clic sur Soundboard ne passe pas
    [IO.File]::WriteAllText("$reglages\notes_vues.txt", '99.0.0')
    if ($arguments) { Start-Process $g3 -ArgumentList $arguments | Out-Null } else { Start-Process $g3 | Out-Null }
    Start-Sleep 6
}
function Mesurer($volume) {
    Lancer $volume '--background'
    $ecoute = Start-Process $son -ArgumentList 'boucle', "`"$vm`"", '34' -PassThru -NoNewWindow -RedirectStandardOutput ecoute.txt
    $joue = Start-Process $son -ArgumentList 'jouer', "`"$cableIn`"" -PassThru -NoNewWindow -RedirectStandardOutput joue.txt
    $joue.WaitForExit(); $ecoute.WaitForExit()
    Write-Host "fils de G3 : $((Get-Process g3control).Threads.Count)"
    Get-Content "$reglages\journal_hid.txt" -Encoding UTF8 -ErrorAction SilentlyContinue | ForEach-Object { Write-Host "journal : $_" }
    Write-Host "profil : $(Get-Content "$reglages\profile.json" -Raw -Encoding UTF8)"
    # La source elle-même : le son joué doit ressortir du câble
    $joue = Start-Process $son -ArgumentList 'jouer', "`"$cableIn`"" -PassThru -NoNewWindow -RedirectStandardOutput joue2.txt
    & $son ecouter 'CABLE Output' 6 | Select-String 'seconde +[3-5]' | ForEach-Object { Write-Host "cable : $_" }
    Stop-Process -Id $joue.Id -Force -ErrorAction SilentlyContinue
    $niveaux = @{}
    foreach ($l in Get-Content ecoute.txt) { Write-Host $l; if ($l -match '^seconde\s+(\d+) : ([\d.,]+)') { $niveaux[[int]$Matches[1]] = [double]($Matches[2] -replace ',', '.') } }
    return @(@(3, 4, 5), @(11, 12, 13), @(19, 20, 21), @(27, 28, 29) | ForEach-Object { ($_ | ForEach-Object { $niveaux[$_] } | Measure-Object -Average).Average })
}
$normal = Mesurer 1.0
$fort = Mesurer 9.7
$f = { param($n) ($n | ForEach-Object { '{0:N3}' -f $_ }) -join '  ' }
Write-Host "RESULTAT micro à 100 % (voix forte, faible, coupée, forte) : $(& $f $normal)"
Write-Host "RESULTAT micro à 970 % (voix forte, faible, coupée, forte) : $(& $f $fort)"

# Un faux Discord enregistre le câble, puis un micro directement : G3 doit faire la différence
Copy-Item $son Discord.exe -Force
foreach ($cas in @(@('"CABLE Output"', 'le câble'), @('"Voicemeeter Out"', 'un micro directement'))) {
    $entree, $attendu = $cas
    Lancer 1.0 $null
    $d = Start-Process ./Discord.exe -ArgumentList 'ecouter', $entree, '14' -PassThru -NoNewWindow -RedirectStandardOutput discord.txt
    # G3 ne regarde Discord que sur la page Soundboard, qui l'affiche : on l'ouvre
    Start-Sleep 1
    Ouvrir-Soundboard
    Start-Sleep 10
    $journal = Get-Content "$reglages\journal_hid.txt" -Encoding UTF8 -ErrorAction SilentlyContinue | Where-Object { $_ -like 'Discord*' }
    Write-Host "RESULTAT faux Discord sur $entree : $($journal -join ' puis ')"
    $d.WaitForExit()
    if (-not ($journal -match $attendu)) { throw "G3 n'a pas vu que Discord enregistre $attendu" }
}
Get-Process g3control -ErrorAction SilentlyContinue | Stop-Process -Force
if ($normal[0] -lt 0.1 -or $fort[1] -lt $normal[1] * 4) { throw 'à 970 % la voix faible n''est pas nettement plus forte' }
