# Sur un vrai Windows : 1) les deux fichiers .bat changent bien le repos du processeur ;
# 2) calcul consommé par changement de page, version 3.3 contre celle du dépôt. Sans table.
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
function Photo($nom) {
    $zone = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $image = New-Object System.Drawing.Bitmap $zone.Width, $zone.Height
    $g = [System.Drawing.Graphics]::FromImage($image); $g.CopyFromScreen(0, 0, 0, 0, $image.Size)
    $petit = New-Object System.Drawing.Bitmap $image, ([int]($zone.Width * 0.5)), ([int]($zone.Height * 0.5))
    $petit.Save("$PWD/$nom.jpg", [System.Drawing.Imaging.ImageFormat]::Jpeg)
    Write-Host "IMAGE $nom $([Convert]::ToBase64String([IO.File]::ReadAllBytes("$PWD/$nom.jpg")))"
    $g.Dispose(); $image.Dispose(); $petit.Dispose()
}
function Fermer { [void][W]::PostMessage([W]::Main($script:p.Id), 0x10, [IntPtr]::Zero, [IntPtr]::Zero) }
function Preparer($reglages) {
    $d = "$env:APPDATA\g3control"
    Remove-Item $d -Recurse -Force -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force $d | Out-Null
    [IO.File]::WriteAllText("$d\profile.json", $reglages)
}

function Lire { (powercfg /qh scheme_current sub_processor IDLEDISABLE | Select-String 'Current AC Power Setting Index').ToString().Trim() }
function Utilite {
    Start-Sleep 8
    $v = (Get-Counter '\Processor Information(_Total)\% Processor Utility', '\Processor Information(_Total)\% Idle Time' -SampleInterval 2 -MaxSamples 5).CounterSamples
    $u = ($v | Where-Object Path -like '*utility' | Measure-Object CookedValue -Average).Average
    $i = ($v | Where-Object Path -like '*idle time' | Measure-Object CookedValue -Average).Average
    "utilisation affichée {0:N0} %, temps inactif {1:N0} %" -f $u, $i
}
foreach ($f in '2-remettre-comme-avant.bat', '1-activer-repos-processeur.bat') {
    cmd /c "essais\$f < NUL"
    Write-Host "RESULTAT $f : $(Lire) | $(Utilite)"
}

foreach ($version in 'ancien', 'nouveau') {
    $exe = (Resolve-Path "$version/g3control.exe").Path
    Preparer '{"welcome":false,"game_mode":false}'
    $script:p = Start-Process $exe -PassThru
    Start-Sleep 12
    $h = [W]::Main($p.Id); if ($h -eq [IntPtr]::Zero) { throw 'la fenêtre ne s''ouvre pas' }
    [void][W]::SetForegroundWindow($h)
    $pt = New-Object W+POINT; [void][W]::ClientToScreen($h, [ref]$pt)
    foreach ($tour in 1..3) {
        $script:p.Refresh(); $cpu = $p.TotalProcessorTime.TotalSeconds; $n = 0
        foreach ($i in 1..12) {
            foreach ($x in 440, 540, 630, 725, 325) {
                [void][W]::SetCursorPos($pt.X + $x, $pt.Y + 28); Start-Sleep -Milliseconds 60
                [W]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 60; [W]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
                Start-Sleep -Milliseconds 380; $n++
            }
        }
        $script:p.Refresh()
        Write-Host ("RESULTAT {0} tour {1} : {2:N1} ms de calcul par changement de page ({3} changements)" -f $version, $tour, (($p.TotalProcessorTime.TotalSeconds - $cpu) * 1000 / $n), $n)
    }
    [void][W]::SetCursorPos($pt.X + 440, $pt.Y + 28); Start-Sleep -Milliseconds 100
    [W]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 80; [W]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep 1; [void][W]::SetCursorPos(1590, 890); Start-Sleep 1
    Photo "$version-soundboard"
    Stop-Process -Id $p.Id -Force; Start-Sleep 3
}
