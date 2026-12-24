# Essai réel sur Windows : clic droit sur l'icône près de l'horloge, menu, mode jeu et mémoire.
$ErrorActionPreference = 'Stop'
$exe = (Resolve-Path nouveau/g3control.exe).Path
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System; using System.Text; using System.Runtime.InteropServices; using System.Collections.Generic;
public static class W {
    public delegate bool Each(IntPtr h, IntPtr p);
    [DllImport("user32.dll")] static extern bool EnumWindows(Each f, IntPtr p);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    public struct RECT { public int Left, Top, Right, Bottom; }
    static string Text(IntPtr h, bool cls) { var s = new StringBuilder(128); if (cls) GetClassName(h, s, 128); else GetWindowText(h, s, 128); return s.ToString(); }
    public static IntPtr Find(uint pid, string cls, string title) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((h, p) => { uint id; GetWindowThreadProcessId(h, out id);
            if (id == pid && (String.IsNullOrEmpty(cls) || Text(h, true) == cls) && (String.IsNullOrEmpty(title) || (Text(h, false).StartsWith("G3 Control") && Text(h, false).EndsWith(title)))) { found = h; return false; }
            return true; }, IntPtr.Zero);
        return found;
    }
}
'@
function Mo($id) { [math]::Round((Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -Filter "IDProcess=$id").WorkingSetPrivate / 1MB, 1) }
function Visible($titre) { $h = [W]::Find($script:p.Id, $null, $titre); $h -ne [IntPtr]::Zero -and [W]::IsWindowVisible($h) }
function Photo($nom) {
    $zone = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $image = New-Object System.Drawing.Bitmap $zone.Width, $zone.Height
    $g = [System.Drawing.Graphics]::FromImage($image); $g.CopyFromScreen(0, 0, 0, 0, $image.Size)
    $image.Save("$PWD/$nom.png"); $g.Dispose(); $image.Dispose()
}
function Clic-Droit {
    $icone = [W]::Find($script:p.Id, 'tray_icon_app', $null)
    if ($icone -eq [IntPtr]::Zero) { throw 'icône près de l''horloge introuvable' }
    $ecran = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
    [System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point ($ecran.Right - 100), ($ecran.Bottom - 2)
    # 6002 : message de l'icône ; 0x205 : bouton droit relâché
    [void][W]::PostMessage($icone, 6002, [IntPtr]::Zero, [IntPtr]0x205)
}

# Déjà passé la présentation : on mesure l'usage de tous les jours
New-Item -ItemType Directory -Force "$env:APPDATA\g3control" | Out-Null
[IO.File]::WriteAllText("$env:APPDATA\g3control\profile.json", '{"welcome":false}')
$script:p = Start-Process $exe -ArgumentList '--background' -PassThru
Start-Sleep 30
Write-Host "RESULTAT mémoire sans fenêtre : $(Mo $p.Id) Mo"

Clic-Droit; Start-Sleep 4
$ouvert = Visible 'Menu'
Photo 'menu'
Write-Host "RESULTAT menu ouvert par clic droit : $ouvert, mémoire $(Mo $p.Id) Mo"
if (-not $ouvert) { throw 'le clic droit n''ouvre pas le menu' }
[void][W]::PostMessage([W]::Find($p.Id, $null, 'Menu'), 0x10, [IntPtr]::Zero, [IntPtr]::Zero)
Start-Sleep 20
Write-Host "RESULTAT menu fermé : $(-not (Visible 'Menu')), mémoire $(Mo $p.Id) Mo"

Clic-Droit; Start-Sleep 4
Add-Type -Name Souris -Namespace N -MemberDefinition '[DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, uint d, UIntPtr e);'
[System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point 200, 200
[N.Souris]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); [N.Souris]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
Start-Sleep 3
Write-Host "RESULTAT clic ailleurs, menu fermé : $(-not (Visible 'Menu'))"

# Ouvre la fenêtre (deuxième lancement), puis un faux jeu en plein écran
Start-Process $exe | Out-Null
Start-Sleep 8
if (-not (Visible 'Mixage')) { throw 'la fenêtre ne s''ouvre pas' }
Photo 'fenetre'
Write-Host "RESULTAT fenêtre ouverte : mémoire $(Mo $p.Id) Mo"
$jeu = Start-Process powershell -PassThru -ArgumentList '-NoProfile', '-Command', @'
"Add-Type -AssemblyName System.Windows.Forms; $f = New-Object System.Windows.Forms.Form; $f.FormBorderStyle = 'None'; $f.Bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds; $f.StartPosition = 'Manual'; $f.TopMost = $true; $f.BackColor = 'DarkGreen'; $f.Add_Shown({ $f.Activate() }); [System.Windows.Forms.Application]::Run($f)"
'@
Start-Sleep 25
Photo 'jeu'
$ferme = -not (Visible 'Mixage')
Write-Host "RESULTAT mode jeu, fenêtre fermée : $ferme, mémoire $(Mo $p.Id) Mo"
Stop-Process -Id $jeu.Id -Force
Stop-Process -Id $p.Id -Force
if (-not $ferme) { Write-Host 'ATTENTION : le mode jeu n''a pas fermé la fenêtre sur cette machine' }

# Présentation de première installation
Remove-Item "$env:APPDATA\g3control" -Recurse -Force
$script:p = Start-Process $exe -PassThru
Start-Sleep 10
Photo 'bienvenue'
$avant = $p.TotalProcessorTime
Start-Sleep 10; $p.Refresh()
Write-Host "RESULTAT présentation : mémoire $(Mo $p.Id) Mo, processeur $([math]::Round(($p.TotalProcessorTime - $avant).TotalSeconds * 10 / [Environment]::ProcessorCount, 1)) %"
Stop-Process -Id $p.Id -Force

# Petites images dans le journal, pour les relire sans télécharger d'archive
foreach ($nom in 'menu', 'fenetre', 'jeu', 'bienvenue') {
    $source = [System.Drawing.Image]::FromFile("$PWD/$nom.png")
    $petit = New-Object System.Drawing.Bitmap $source, ([int]($source.Width * 0.6)), ([int]($source.Height * 0.6))
    $petit.Save("$PWD/$nom.jpg", [System.Drawing.Imaging.ImageFormat]::Jpeg)
    Write-Host "IMAGE $nom $([Convert]::ToBase64String([IO.File]::ReadAllBytes("$PWD/$nom.jpg")))"
    $source.Dispose(); $petit.Dispose()
}
