# Essai réel sur Windows des trois langues : détection, changement, mémoire du choix, et une photo de chaque écran.
# La machine d'essai est en anglais.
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
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr h, ref POINT p);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint x, uint y, uint d, UIntPtr e);
    public struct RECT { public int Left, Top, Right, Bottom; }
    public struct POINT { public int X, Y; }
    public static string Title(IntPtr h) { var s = new StringBuilder(160); GetWindowText(h, s, 160); return s.ToString(); }
    public static string Class(IntPtr h) { var s = new StringBuilder(160); GetClassName(h, s, 160); return s.ToString(); }
    public static IntPtr Find(uint pid, string cls, string start, string end) {
        IntPtr found = IntPtr.Zero;
        EnumWindows((h, p) => { uint id; GetWindowThreadProcessId(h, out id); var t = Title(h);
            if (id == pid && (cls == "" ? IsWindowVisible(h) : Class(h) == cls) && t.StartsWith(start) && t.EndsWith(end)) { found = h; return false; }
            return true; }, IntPtr.Zero);
        return found;
    }
}
'@
$exe = (Resolve-Path nouveau/g3control.exe).Path
$data = "$env:APPDATA\g3control"
$env:G3_NAV = "$PWD\nav.txt"; $env:G3_POS = "$PWD\pos.txt"; $env:G3_TRONQUE = "$PWD\tronques.txt"
$script:echecs = 0
function Verifie($ok, $nom) { if ($ok) { Write-Host "RESULTAT OK : $nom" } else { Write-Host "RESULTAT ECHEC : $nom"; $script:echecs++ } }
function Fenetre { [W]::Find($script:p.Id, '', 'G3 Control', 'Mix') }
function Image-De($h, $nom) {
    $r = New-Object W+RECT; [void][W]::GetWindowRect($h, [ref]$r)
    $image = New-Object System.Drawing.Bitmap ($r.Right - $r.Left), ($r.Bottom - $r.Top)
    $g = [System.Drawing.Graphics]::FromImage($image); $g.CopyFromScreen($r.Left, $r.Top, 0, 0, $image.Size)
    $image.Save("$PWD/$nom.jpg", [System.Drawing.Imaging.ImageFormat]::Jpeg)
    Write-Host "IMAGE $nom $([Convert]::ToBase64String([IO.File]::ReadAllBytes("$PWD/$nom.jpg")))"
    $g.Dispose(); $image.Dispose()
}
function Photo($nom) { Start-Sleep -Milliseconds 700; Image-De (Fenetre) $nom }
function Taille { $r = New-Object W+RECT; [void][W]::GetClientRect((Fenetre), [ref]$r); $r }
function Clic($x, $y) {
    $h = Fenetre; [void][W]::SetForegroundWindow($h)
    $pt = New-Object W+POINT; [void][W]::ClientToScreen($h, [ref]$pt)
    [void][W]::SetCursorPos($pt.X + $x - 4, $pt.Y + $y); Start-Sleep -Milliseconds 120
    [void][W]::SetCursorPos($pt.X + $x, $pt.Y + $y); Start-Sleep -Milliseconds 200
    [W]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 80; [W]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 500
    [void][W]::SetCursorPos(1590, 890)
}
function Onglet($i) { $x = (Get-Content "$PWD\nav.txt" -Raw).Trim() -split ' '; Clic ([int]$x[$i]) 28 }
function Preparer($langue, $reglages, $nouveautes) {
    Get-Process g3control -ErrorAction SilentlyContinue | Stop-Process -Force; Start-Sleep 2
    Remove-Item $data -Recurse -Force -ErrorAction SilentlyContinue
    New-Item -ItemType Directory -Force $data | Out-Null
    [IO.File]::WriteAllText("$data\profile.json", $reglages)
    if ($langue) { [IO.File]::WriteAllText("$data\langue.txt", $langue) }
    if (-not $nouveautes) { [IO.File]::WriteAllText("$data\notes_vues.txt", '99.0') }
}
function Lancer { $script:p = Start-Process $exe -PassThru; Start-Sleep 6; if ((Fenetre) -eq [IntPtr]::Zero) { throw 'la fenêtre ne s''ouvre pas' } }
$usage = '{"welcome":false,"game_mode":false,"assign":[["Volume principal"],["Sons système"],["Micro Windows"],[]]}'

# 1. Détection : sans choix enregistré, la langue de Windows (anglais ici)
Write-Host "Windows : $((Get-UICulture).Name)"
Preparer $null $usage $false; Lancer
Photo 'detection-sans-choix'

foreach ($langue in 'fr', 'en', 'es') {
    foreach ($taille in 'normale', 'mini') {
        Preparer $langue $usage $false; Lancer
        if ($taille -eq 'mini') { [void][W]::SetWindowPos((Fenetre), [IntPtr]::Zero, 40, 40, 400, 300, 4); Start-Sleep 2 }
        $r = Taille; $W0 = $r.Right
        Write-Host "fenêtre $langue $taille : $($r.Right) x $($r.Bottom)"
        $n = "$langue-$taille"
        Onglet 0; Photo "$n-mixage"
        Onglet 1; Photo "$n-soundboard"
        Onglet 2; Photo "$n-rgb"
        $side = [math]::Max(316, [math]::Min(372, ($W0 - 32) * 0.33))
        foreach ($t in 1..4) { Clic ([int]($W0 - 16 - $side + 4 + ($side - 8) / 5 * ($t + 0.5))) 99; if ($taille -eq 'mini') { Photo "$n-rgb$t" } }
        Onglet 3; Photo "$n-profils"
        Onglet 4
        foreach ($s in 0..5) { Clic 100 (97 + 48 * $s); Photo "$n-reglages$s" }
        # L'historique des versions, ouvert depuis la partie Mise à jour
        Clic 100 241
        $r = Taille
        Clic ($r.Right - 125) 225
        Photo "$n-historique"
    }
    # Une piste : la liste des applications et des micros
    Preparer $langue $usage $false; Lancer
    Clic 80 110; Photo "$langue-pistes"
    # La fenêtre des nouveautés
    Preparer $langue '{"welcome":false,"game_mode":false}' $true; Lancer
    Photo "$langue-nouveautes"
    # La présentation de première installation
    Preparer $langue '{"welcome":true,"game_mode":false}' $false; Lancer
    $r = Taille
    $cw = [math]::Min(700, $r.Right - 60); $ch = [math]::Min(520, $r.Bottom - 40)
    $droite = $r.Right / 2 + $cw / 2 - 28; $bas = $r.Bottom / 2 + $ch / 2 - 28
    foreach ($e in 0..5) { Photo "$langue-accueil$e"; if ($e -lt 5) { Clic ([int]($droite - 65)) ([int]($bas - 17)) } }
    # Le menu près de l'horloge
    Preparer $langue $usage $false
    $script:p = Start-Process $exe -ArgumentList '--background' -PassThru; Start-Sleep 6
    $icone = [W]::Find($script:p.Id, 'tray_icon_app', '', '')
    $ecran = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
    [System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point ($ecran.Right - 100), ($ecran.Bottom - 2)
    [void][W]::PostMessage($icone, 6002, [IntPtr]::Zero, [IntPtr]0x205); Start-Sleep 4
    $menu = [W]::Find($script:p.Id, '', 'G3 Control', 'Menu')
    Verifie ($menu -ne [IntPtr]::Zero) "menu près de l'horloge ouvert ($langue)"
    if ($menu -ne [IntPtr]::Zero) { Image-De $menu "$langue-menu" }
}

# 2. Changement à la main, immédiat et gardé après redémarrage, puis retour à la langue de Windows
Preparer 'fr' $usage $false; Remove-Item pos.txt -ErrorAction SilentlyContinue; Lancer
Onglet 4; Clic 100 337
function Place($nom) { $l = Get-Content pos.txt | Where-Object { $_ -like "$nom *" } | Select-Object -Last 1; $a = $l -split ' '; @([int]$a[1], [int]$a[2]) }
function Choix { if (Test-Path "$data\langue.txt") { (Get-Content "$data\langue.txt" -Raw).Trim() } else { '' } }
foreach ($code in 'es', 'en', 'fr', 'es') {
    $ou = Place $code; Clic $ou[0] $ou[1]
    Verifie ((Choix) -eq $code) "clic sur $code : enregistré"
    Photo "change-vers-$code"
}
Stop-Process -Id $p.Id -Force; Start-Sleep 3; Lancer
Verifie ((Choix) -eq 'es') 'le choix reste après redémarrage'
Photo 'relance-es'
Onglet 4; Clic 100 337; Remove-Item pos.txt; Start-Sleep 1; Clic 100 337; Start-Sleep 1
$y = (Place 'suivre')[1]
$r = Taille
Clic ($r.Right - 70) $y
Verifie ((Choix) -eq 'auto') 'suivre la langue de Windows : enregistré'
Photo 'retour-windows'

$coupes = "$PWD\tronques.txt"
if (Test-Path $coupes) { Get-Content $coupes -Encoding UTF8 | Sort-Object -Unique | ForEach-Object { Write-Host "TRONQUE $_" } }
Get-Process g3control -ErrorAction SilentlyContinue | Stop-Process -Force
if (Test-Path "$data\journal_hid.txt") { Get-Content "$data\journal_hid.txt" -Encoding UTF8 | Select-String 'PLANTAGE' | ForEach-Object { Write-Host "RESULTAT ECHEC : $_"; $script:echecs++ } }

# 3. L'installateur : langue de Windows, puis chaque langue demandée
foreach ($langue in 'auto', 'fr', 'es') {
    $options = if ($langue -eq 'auto') { @('/SP-') } else { @('/SP-', "/LANG=$langue") }
    $setup = Start-Process g3control-installeur/sortie/MAONO_G3_Control_Setup.exe -ArgumentList $options -PassThru
    Start-Sleep 7
    $f = [IntPtr]::Zero
    foreach ($q in Get-Process | Where-Object { $_.ProcessName -like 'MAONO_G3_Control_Setup*' }) { if ($q.MainWindowHandle -ne [IntPtr]::Zero) { $f = $q.MainWindowHandle } }
    Verifie ($f -ne [IntPtr]::Zero) "installateur ouvert ($langue)"
    if ($f -ne [IntPtr]::Zero) {
        [void][W]::SetForegroundWindow($f); Start-Sleep 1
        Write-Host "titre installateur $langue : $([W]::Title($f))"
        Image-De $f "installateur-$langue"
        # Bouton Suivant
        $pt = New-Object W+POINT; [void][W]::ClientToScreen($f, [ref]$pt)
        [void][W]::SetCursorPos($pt.X + 765, $pt.Y + 472); Start-Sleep -Milliseconds 300
        [W]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); [W]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
        Start-Sleep 2; Image-De $f "installateur-$langue-dossier"
    }
    Get-Process | Where-Object { $_.ProcessName -like 'MAONO_G3_Control_Setup*' } | Stop-Process -Force
    Start-Sleep 2
}
Write-Host "RESULTAT $($script:echecs) échec(s)"
if ($script:echecs -gt 0) { exit 1 }
