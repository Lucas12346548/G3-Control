# Mémoire et processeur sur un vrai Windows, fenêtre ouverte sur chaque page puis fermée :
# version 3.11 contre celle du dépôt, puis la fenêtre des nouveautés. Sans table branchée.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
try { Set-DisplayResolution -Width 1600 -Height 900 -Force | Out-Null } catch { Write-Host "résolution inchangée : $_" }
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System; using System.Text; using System.Runtime.InteropServices;
public static class W {
    public delegate bool Each(IntPtr h, IntPtr p);
    [DllImport("user32.dll")] static extern bool EnumWindows(Each f, IntPtr p);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref POINT p);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, uint d, UIntPtr e);
    [DllImport("user32.dll")] public static extern bool SystemParametersInfo(uint a, uint b, IntPtr v, uint f);
    public struct RECT { public int Left, Top, Right, Bottom; }
    public struct POINT { public int X, Y; }
    public static string Title(IntPtr h) { var s = new StringBuilder(128); GetWindowText(h, s, 128); return s.ToString(); }
    public static IntPtr Main(uint pid) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((h, p) => { uint id; GetWindowThreadProcessId(h, out id); var t = Title(h);
            if (id == pid && IsWindowVisible(h) && t.StartsWith("G3 Control") && !t.EndsWith("Menu")) { found = h; return false; }
            return true; }, IntPtr.Zero);
        return found;
    }
}
'@
function Mo { [math]::Round((Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -Filter "IDProcess=$($script:p.Id)").WorkingSetPrivate / 1MB, 1) }
# Laisse le programme se calmer, puis mesure 30 secondes
function Mesurer($nom, $calme = 6) {
    Start-Sleep $calme
    $script:p.Refresh(); $cpu = $script:p.TotalProcessorTime.TotalSeconds; $debut = Get-Date; $m = @()
    foreach ($i in 1..10) { Start-Sleep 3; $m += Mo }
    $script:p.Refresh()
    $pct = ($script:p.TotalProcessorTime.TotalSeconds - $cpu) / ((Get-Date) - $debut).TotalSeconds * 100
    $s = $m | Measure-Object -Average -Maximum
    Write-Host ("RESULTAT {0} : RAM {1:N1} Mo (max {2:N1}), processeur {3:N2} % d'un coeur" -f $nom, $s.Average, $s.Maximum, $pct)
}
function Clic($x, $y) {
    $h = [W]::Main($script:p.Id); [void][W]::SetForegroundWindow($h)
    $pt = New-Object W+POINT; [void][W]::ClientToScreen($h, [ref]$pt)
    [void][W]::SetCursorPos($pt.X + $x - 4, $pt.Y + $y); Start-Sleep -Milliseconds 150
    [void][W]::SetCursorPos($pt.X + $x, $pt.Y + $y); Start-Sleep -Milliseconds 250
    [W]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 90; [W]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 400
    # La souris s'écarte : une bulle d'aide ne compte pas dans la mesure
    [void][W]::SetCursorPos(1590, 890)
}
function Photo($nom) {
    $zone = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $image = New-Object System.Drawing.Bitmap $zone.Width, $zone.Height
    $g = [System.Drawing.Graphics]::FromImage($image); $g.CopyFromScreen(0, 0, 0, 0, $image.Size)
    $petit = New-Object System.Drawing.Bitmap $image, ([int]($zone.Width * 0.5)), ([int]($zone.Height * 0.5))
    $petit.Save("$PWD/$nom.jpg", [System.Drawing.Imaging.ImageFormat]::Jpeg)
    Write-Host "IMAGE $nom $([Convert]::ToBase64String([IO.File]::ReadAllBytes("$PWD/$nom.jpg")))"
    $g.Dispose(); $image.Dispose(); $petit.Dispose()
}
# Processeur dépensé à chaque changement de page, animation comprise
function Changer($nom) {
    $script:p.Refresh(); $cpu = $script:p.TotalProcessorTime.TotalSeconds
    foreach ($i in 1..6) { foreach ($x in 440, 540, 630, 725, 325) { Clic $x 28 } }
    $script:p.Refresh()
    Write-Host ("RESULTAT {0} : {1:N1} ms de processeur par changement de page" -f $nom, (($script:p.TotalProcessorTime.TotalSeconds - $cpu) * 1000 / 30))
}
# Photos prises pendant le passage d'une page à l'autre, avec leur retard sur le clic
function Rafale($nom, $x) {
    $h = [W]::Main($script:p.Id); [void][W]::SetForegroundWindow($h)
    $r = New-Object W+RECT; [void][W]::GetClientRect($h, [ref]$r)
    $pt = New-Object W+POINT; [void][W]::ClientToScreen($h, [ref]$pt)
    [void][W]::SetCursorPos($pt.X + $x, $pt.Y + 28); Start-Sleep -Milliseconds 400
    $taille = New-Object System.Drawing.Size $r.Right, $r.Bottom
    $images = 1..6 | ForEach-Object { New-Object System.Drawing.Bitmap $r.Right, $r.Bottom }
    $dessins = $images | ForEach-Object { [System.Drawing.Graphics]::FromImage($_) }
    $retards = @()
    [W]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 60; [W]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
    $montre = [Diagnostics.Stopwatch]::StartNew()
    foreach ($i in 0..5) { $retards += $montre.ElapsedMilliseconds; $dessins[$i].CopyFromScreen($pt.X, $pt.Y, 0, 0, $taille); Start-Sleep -Milliseconds 25 }
    foreach ($i in 0..5) {
        $petit = New-Object System.Drawing.Bitmap $images[$i], ([int]($r.Right * 0.4)), ([int]($r.Bottom * 0.4))
        $petit.Save("$PWD/$nom-$i.jpg", [System.Drawing.Imaging.ImageFormat]::Jpeg)
        Write-Host "IMAGE $nom-$i-$($retards[$i])ms $([Convert]::ToBase64String([IO.File]::ReadAllBytes("$PWD/$nom-$i.jpg")))"
        $dessins[$i].Dispose(); $images[$i].Dispose(); $petit.Dispose()
    }
    [void][W]::SetCursorPos(1590, 890); Start-Sleep 1
}
function Fermer { [void][W]::PostMessage([W]::Main($script:p.Id), 0x10, [IntPtr]::Zero, [IntPtr]::Zero) }
function Preparer($reglages) {
    $d = "$env:APPDATA\g3control"
    Remove-Item $d -Recurse -Force -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force $d | Out-Null
    [IO.File]::WriteAllText("$d\profile.json", $reglages)
}
# Une autre fenêtre passe devant : G3 reste ouvert mais n'est plus actif
function Autre-Fenetre {
    $n = Start-Process notepad -PassThru; Start-Sleep 3
    [void][W]::SetForegroundWindow($n.MainWindowHandle)
    return $n
}

# Un serveur d'essai coupe les animations de Windows : on les rallume, comme sur un PC
[void][W]::SystemParametersInfo(0x1043, 0, [IntPtr]1, 3)
foreach ($version in 'ancien', 'nouveau') {
    $exe = (Resolve-Path "$version/g3control.exe").Path
    $nom = @{ ancien = 'ancienne'; nouveau = 'nouvelle' }[$version]
    Preparer '{"welcome":false,"game_mode":false}'
    # La fenêtre des nouveautés est testée à part, plus bas
    [IO.File]::WriteAllText("$env:APPDATA\g3control\notes_vues.txt", '99.0')
    $script:p = Start-Process $exe -ArgumentList '--background' -PassThru
    Mesurer "$nom, jamais ouverte" 30
    Start-Process $exe | Out-Null; Start-Sleep 5
    if ([W]::Main($p.Id) -eq [IntPtr]::Zero) { throw 'la fenêtre ne s''ouvre pas' }
    $r = New-Object W+RECT; [void][W]::GetClientRect([W]::Main($p.Id), [ref]$r)
    Write-Host "fenêtre : $($r.Right) x $($r.Bottom)"
    Mesurer "$nom, page Mixage"
    Photo "$nom-mixage"
    $n = Autre-Fenetre
    Mesurer "$nom, fenêtre ouverte mais pas active"
    Stop-Process -Id $n.Id -Force; [void][W]::SetForegroundWindow([W]::Main($p.Id)); Start-Sleep 2
    Changer $nom
    Rafale "$nom-vers-soundboard" 440
    Rafale "$nom-vers-mixage" 325
    if ($version -eq 'nouveau') {
        foreach ($page in @(@('Soundboard', 440), @('RGB', 540), @('Profils', 630), @('Réglages', 725), @('Mixage', 325))) {
            Clic $page[1] 28
            Mesurer "$nom, page $($page[0])"
            if ($page[0] -ne 'Mixage') { Photo "$nom-$($page[1])" }
        }
        # Vingt changements de page à la suite, pour repérer une fuite
        foreach ($i in 1..4) { foreach ($x in 440, 540, 630, 725, 325) { Clic $x 28 } }
        Mesurer "$nom, après 20 changements de page"
    }
    Fermer
    Mesurer "$nom, fenêtre fermée" 20
    foreach ($i in 1..3) { Start-Process $exe | Out-Null; Start-Sleep 5; Fermer; Start-Sleep 3 }
    Mesurer "$nom, après 3 ouvertures de plus puis fermée" 20
    Stop-Process -Id $p.Id -Force; Start-Sleep 3
}

# Les nouveautés : montrées une fois après la mise à jour, jamais au lancement suivant
$exe = (Resolve-Path "nouveau/g3control.exe").Path
$vues = "$env:APPDATA\g3control\notes_vues.txt"
Preparer '{"welcome":false,"game_mode":false}'
$script:p = Start-Process $exe -PassThru; Start-Sleep 6
Photo 'nouveautes-ouvertes'
if (-not (Test-Path $vues)) { throw 'les nouveautés ne sont pas notées comme lues' }
Write-Host "RESULTAT nouveautés affichées, version notée $(Get-Content $vues)"
Mesurer "nouvelle, nouveautés ouvertes"
$r = New-Object W+RECT; [void][W]::GetClientRect([W]::Main($p.Id), [ref]$r)
Clic ([int]($r.Right / 2) + 203) ([int]($r.Bottom / 2) + 210)
Photo 'nouveautes-fermees'
Stop-Process -Id $p.Id -Force; Start-Sleep 3
$script:p = Start-Process $exe -PassThru; Start-Sleep 6
Photo 'nouveautes-relance'
Stop-Process -Id $p.Id -Force
