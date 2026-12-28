; Installateur de G3 Control (logiciel indépendant pour la table MAONO G3).
; Il installe l'exécutable déjà compilé, sans modifier le logiciel.
; Compiler : ISCC.exe MAONO_G3_Control.iss   (après : python visuels.py)
#define Version "3.7"
#define Exe "..\g3control\target\x86_64-pc-windows-gnu\release\g3control.exe"
#ifndef CableUrl
  #define CableUrl "https://download.vb-audio.com/Download_CABLE/VBCABLE_Driver_Pack46.zip"
#endif

[Setup]
AppId={{8B5E2C1A-4F7D-4E0B-9A36-5C3D1F2A7B90}
AppName=G3 Control
AppVersion={#Version}
AppVerName=G3 Control {#Version}
AppPublisher=G3 Control
VersionInfoVersion={#Version}.0.0
VersionInfoDescription=G3 Control Setup (MAONO G3)
DefaultDirName={code:DefaultDir}
DirExistsWarning=no
DisableWelcomePage=no
DisableDirPage=no
DisableProgramGroupPage=yes
DisableReadyPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
CloseApplications=no
OutputDir=sortie
OutputBaseFilename=MAONO_G3_Control_Setup
SetupIconFile=icone\installeur.ico
UninstallDisplayIcon={app}\g3-logo-bleu.ico
; demande à Windows de redessiner les icônes à la fin
ChangesAssociations=yes
UninstallDisplayName=G3 Control
Compression=lzma2/max
SolidCompression=yes
ShowLanguageDialog=no

; La langue suit celle de Windows. Le français, listé en premier, sert quand elle n'est pas prise en charge.
[Languages]
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"

[CustomMessages]
fr.Title=Installation de G3 Control pour MAONO G3
en.Title=G3 Control setup for MAONO G3
es.Title=Instalación de G3 Control para MAONO G3
fr.Files=Installation des fichiers…
en.Files=Installing files…
es.Files=Instalando archivos…
fr.CableGet=Téléchargement du câble audio…
en.CableGet=Downloading the audio cable…
es.CableGet=Descargando el cable de audio…
fr.CablePrepare=Préparation du câble audio…
en.CablePrepare=Preparing the audio cable…
es.CablePrepare=Preparando el cable de audio…
fr.CableInstall=Installation du câble audio. Acceptez la demande de Windows.
en.CableInstall=Installing the audio cable. Accept the Windows prompt.
es.CableInstall=Instalando el cable de audio. Acepta el aviso de Windows.
fr.CableCheck=Vérification du câble audio…
en.CableCheck=Checking the audio cable…
es.CableCheck=Comprobando el cable de audio…
fr.RemoveData=Supprimer aussi vos réglages, vos profils et les sons importés ?%n%nChoisissez Non pour les retrouver à la prochaine installation.%nLe câble audio VB-CABLE reste installé.
en.RemoveData=Also delete your settings, profiles and imported sounds?%n%nChoose No to find them again next time you install.%nThe VB-CABLE audio cable stays installed.
es.RemoveData=¿Borrar también tus ajustes, perfiles y sonidos importados?%n%nElige No para recuperarlos en la próxima instalación.%nEl cable de audio VB-CABLE sigue instalado.

[Files]
Source: "assets\*.bmp"; Flags: dontcopy
Source: "{#Exe}"; DestDir: "{app}"; Flags: ignoreversion
; nom de fichier neuf : Windows ne ressort pas l'ancienne icône de sa mémoire
Source: "..\g3control\icon.ico"; DestDir: "{app}"; DestName: "g3-logo-bleu.ico"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\G3 Control\G3 Control"; Filename: "{app}\g3control.exe"; IconFilename: "{app}\g3-logo-bleu.ico"
Name: "{userdesktop}\G3 Control"; Filename: "{app}\g3control.exe"; IconFilename: "{app}\g3-logo-bleu.ico"; Check: WantDesktop

[UninstallDelete]
Type: dirifempty; Name: "{userprograms}\G3 Control"

[Code]
const
  RunKey = 'Software\Microsoft\Windows\CurrentVersion\Run';
  OldKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\G3Control';
  bNext = 0; bInstall = 1; bCancel = 2; bBack = 3; bBrowse = 4; bFinish = 5; bLaunch = 6; bReboot = 7; Buttons = 8;
  CablePresent = 0; CableInstalled = 1; CableFailed = 2;

type
  TXY = record X, Y: Longint; end;

var
  Factor, Variant, Ticks, Shown, Target, CableState, TimerId: Integer;
  Desktop, Cabling: Boolean;
  LeftImg, RightImg, FillImg, Spinner, Check: TBitmapImage;
  Btn: array of TBitmapImage;
  Normal, Hover, Spins: array of TBitmap;
  Hot: array of Boolean;
  Fill: TPanel;
  CheckArea: TLabel;
  Percent, Status: TNewStaticText;
  Download: TDownloadWizardPage;

function GetDC(Wnd: HWND): Longword; external 'GetDC@user32.dll stdcall';
function ReleaseDC(Wnd: HWND; DC: Longword): Integer; external 'ReleaseDC@user32.dll stdcall';
function GetDeviceCaps(DC: Longword; Index: Integer): Integer; external 'GetDeviceCaps@gdi32.dll stdcall';
function GetSystemMetrics(Index: Integer): Integer; external 'GetSystemMetrics@user32.dll stdcall';
function GetCursorPos(var P: TXY): BOOL; external 'GetCursorPos@user32.dll stdcall';
function ScreenToClient(Wnd: HWND; var P: TXY): BOOL; external 'ScreenToClient@user32.dll stdcall';
function SetTimer(Wnd, Id, Elapse, Func: Longword): Longword; external 'SetTimer@user32.dll stdcall';
function KillTimer(Wnd, Id: Longword): BOOL; external 'KillTimer@user32.dll stdcall';
function DwmSetWindowAttribute(Wnd: HWND; Attr: Integer; var Value: Integer; Size: Integer): Integer;
  external 'DwmSetWindowAttribute@dwmapi.dll stdcall delayload';

function S(V: Integer): Integer;
begin
  Result := (V * Factor) div 100;
end;

function WantDesktop: Boolean;
begin
  Result := Desktop or FileExists(ExpandConstant('{userdesktop}\G3 Control.lnk'));
end;

// Reprend le dossier d'une version installée par l'ancien installateur
function DefaultDir(Param: String): String;
var Old: String;
begin
  Result := ExpandConstant('{localappdata}\Programs\G3Control');
  if RegQueryStringValue(HKCU, OldKey, 'UninstallString', Old) then
    Result := ExtractFileDir(RemoveQuotes(Old));
end;

// Les images avec du texte existent dans chaque langue ; les autres sont communes
function Load(Name: String): TBitmap;
var F: String;
begin
  F := Name + '_' + IntToStr(Variant) + '.bmp';
  if (Pos('check', Name) <> 1) and (Name <> 'bar') and (Pos('spin', Name) <> 1) then
    F := Name + '_' + ActiveLanguage + '_' + IntToStr(Variant) + '.bmp';
  if not FileExists(ExpandConstant('{tmp}\') + F) then ExtractTemporaryFile(F);
  Result := TBitmap.Create;
  Result.LoadFromFile(ExpandConstant('{tmp}\') + F);
end;

procedure SetPicture(Img: TBitmapImage; Name: String);
var B: TBitmap;
begin
  B := Load(Name);
  Img.Bitmap := B;
  B.Free;
end;

function Picture(Parent: TWinControl; X, Y, W, H: Integer): TBitmapImage;
begin
  Result := TBitmapImage.Create(WizardForm);
  Result.Parent := Parent;
  Result.Stretch := True;
  Result.SetBounds(S(X), S(Y), S(W), S(H));
end;

procedure ButtonClick(Sender: TObject);
var I, Code: Integer;
begin
  for I := 0 to Buttons - 1 do
    if Sender = Btn[I] then
      case I of
        bNext, bInstall, bFinish: WizardForm.NextButton.OnClick(WizardForm.NextButton);
        bBack: WizardForm.BackButton.OnClick(WizardForm.BackButton);
        bBrowse: WizardForm.DirBrowseButton.OnClick(WizardForm.DirBrowseButton);
        bCancel:
          // Pendant le téléchargement, « Annuler » abandonne seulement le câble (avec confirmation)
          if Cabling then
            Download.AbortButton.OnClick(Download.AbortButton)
          else if WizardForm.CancelButton.Enabled then
            WizardForm.CancelButton.OnClick(WizardForm.CancelButton);
        bLaunch: begin
            Exec(ExpandConstant('{app}\g3control.exe'), '', '', SW_SHOWNORMAL, ewNoWait, Code);
            WizardForm.NextButton.OnClick(WizardForm.NextButton);
          end;
        bReboot: begin
            Exec(ExpandConstant('{sys}\shutdown.exe'), '/r /t 5', '', SW_HIDE, ewNoWait, Code);
            WizardForm.NextButton.OnClick(WizardForm.NextButton);
          end;
      end;
end;

procedure MakeButton(I: Integer; Name: String; X, Y, W: Integer);
begin
  Btn[I] := Picture(WizardForm, X, Y, W, 36);
  Normal[I] := Load('b_' + Name);
  Hover[I] := Load('h_' + Name);
  Btn[I].Bitmap := Normal[I];
  Btn[I].Cursor := crHand;
  Btn[I].OnClick := @ButtonClick;
  Btn[I].Visible := False;
end;

procedure ToggleDesktop(Sender: TObject);
begin
  Desktop := not Desktop;
  if Desktop then SetPicture(Check, 'check1') else SetPicture(Check, 'check0');
end;

procedure ShowProgress;
begin
  Fill.Width := (S(442) * Shown) div 1000;
  Percent.Caption := IntToStr(Shown div 10) + ' %';
end;

// Une seule minuterie : progression douce, petite roue et survol des boutons
procedure Tick(Wnd, Msg, Id, Time: Longword);
var P: TXY; I: Integer; Inside: Boolean;
begin
  Ticks := Ticks + 1;
  if Fill.Visible then begin
    if Shown < Target then Shown := Shown + (Target - Shown + 3) div 4;
    ShowProgress;
    if Ticks mod 2 = 0 then Spinner.Bitmap := Spins[(Ticks div 2) mod 8];
  end;
  if not GetCursorPos(P) then exit;
  ScreenToClient(WizardForm.Handle, P);
  for I := 0 to Buttons - 1 do begin
    Inside := Btn[I].Visible and (P.X >= Btn[I].Left) and (P.X < Btn[I].Left + Btn[I].Width)
      and (P.Y >= Btn[I].Top) and (P.Y < Btn[I].Top + Btn[I].Height);
    if Inside <> Hot[I] then begin
      Hot[I] := Inside;
      if Inside then Btn[I].Bitmap := Hover[I] else Btn[I].Bitmap := Normal[I];
    end;
  end;
end;

function OnDownload(const Url, FileName: String; const Progress, ProgressMax: Int64): Boolean;
begin
  if ProgressMax > 0 then Target := 600 + (Progress * 250) div ProgressMax;
  Result := True;
end;

procedure Hide(C: TControl);
begin
  C.Visible := False;
end;

procedure OffScreen(B: TNewButton);
begin
  B.Anchors := [akLeft, akTop];
  B.Left := -S(2000);
end;

function Text(X, Y, Size: Integer; Color: TColor): TNewStaticText;
begin
  Result := TNewStaticText.Create(WizardForm);
  Result.Parent := WizardForm;
  Result.Left := S(X);
  Result.Top := S(Y);
  Result.Font.Name := 'Segoe UI';
  Result.Font.Height := -S(Size);
  Result.Font.Color := Color;
  Result.Color := $141313;
  Result.Visible := False;
end;

procedure InitializeWizard;
var DC: Longword; Dpi, SW, SH, I, Dark: Integer;
begin
  DC := GetDC(0);
  Dpi := GetDeviceCaps(DC, 88);
  ReleaseDC(0, DC);
  SW := GetSystemMetrics(0);
  SH := GetSystemMetrics(1);
  Factor := (Dpi * 100) div 96;
  if Factor > (SW - 20) * 100 div 960 then Factor := (SW - 20) * 100 div 960;
  if Factor > (SH - 110) * 100 div 512 then Factor := (SH - 110) * 100 div 512;
  if Factor <= 100 then Variant := 100 else if Factor <= 125 then Variant := 125
  else if Factor <= 150 then Variant := 150 else if Factor <= 175 then Variant := 175 else Variant := 200;
  Desktop := GetPreviousData('desktop', '1') = '1';

  WizardForm.OuterNotebook.Visible := False;
  Hide(WizardForm.Bevel);
  Hide(WizardForm.BeveledLabel);
  WizardForm.Caption := CustomMessage('Title');
  WizardForm.ClientWidth := S(960);
  WizardForm.ClientHeight := S(512);
  WizardForm.Left := (SW - WizardForm.Width) div 2;
  WizardForm.Top := (SH - WizardForm.Height - 40) div 2;
  WizardForm.Color := $141313;
  OffScreen(WizardForm.NextButton);
  OffScreen(WizardForm.BackButton);
  OffScreen(WizardForm.CancelButton);
  try
    Dark := 1;
    DwmSetWindowAttribute(WizardForm.Handle, 20, Dark, 4);
  except
  end;

  LeftImg := Picture(WizardForm, 0, 0, 396, 512);
  SetPicture(LeftImg, 'left');
  RightImg := Picture(WizardForm, 396, 0, 564, 512);

  SetArrayLength(Btn, Buttons);
  SetArrayLength(Normal, Buttons);
  SetArrayLength(Hover, Buttons);
  SetArrayLength(Hot, Buttons);
  MakeButton(bNext, 'next', 710, 454, 110);
  MakeButton(bInstall, 'install', 710, 454, 110);
  MakeButton(bCancel, 'cancel', 828, 454, 110);
  MakeButton(bBack, 'back', 614, 454, 88);
  MakeButton(bBrowse, 'browse', 828, 172, 100);
  MakeButton(bFinish, 'finish', 670, 454, 100);
  MakeButton(bLaunch, 'launch', 778, 454, 160);
  MakeButton(bReboot, 'reboot', 432, 352, 186);

  WizardForm.DirEdit.Parent := WizardForm;
  WizardForm.DirEdit.Anchors := [akLeft, akTop];
  WizardForm.DirEdit.Font.Name := 'Segoe UI';
  WizardForm.DirEdit.Font.Height := -S(13);
  WizardForm.DirEdit.Font.Color := clWhite;
  WizardForm.DirEdit.Color := $222020;
  WizardForm.DirEdit.BorderStyle := bsNone;
  WizardForm.DirEdit.SetBounds(S(444), S(181), S(360), S(20));
  WizardForm.DirEdit.Visible := False;

  Check := Picture(WizardForm, 432, 237, 20, 20);
  SetPicture(Check, 'check0');
  if Desktop then SetPicture(Check, 'check1');
  Check.Cursor := crHand;
  Check.OnClick := @ToggleDesktop;
  CheckArea := TLabel.Create(WizardForm);
  CheckArea.Parent := WizardForm;
  CheckArea.AutoSize := False;
  CheckArea.Transparent := True;
  CheckArea.SetBounds(S(456), S(235), S(240), S(24));
  CheckArea.Cursor := crHand;
  CheckArea.OnClick := @ToggleDesktop;

  Fill := TPanel.Create(WizardForm);
  Fill.Parent := WizardForm;
  Fill.BevelOuter := bvNone;
  Fill.SetBounds(S(432), S(368), 0, S(15));
  FillImg := Picture(Fill, 0, 0, 442, 15);
  SetPicture(FillImg, 'bar');
  Percent := Text(888, 365, 16, clWhite);
  Spinner := Picture(WizardForm, 432, 398, 24, 24);
  SetArrayLength(Spins, 8);
  for I := 0 to 7 do Spins[I] := Load('spin' + IntToStr(I));
  Spinner.Bitmap := Spins[0];
  Status := Text(468, 401, 13, clSilver);
  Fill.Visible := False;
  Spinner.Visible := False;

  Download := CreateDownloadPage('', '', @OnDownload);
  TimerId := SetTimer(0, 0, 40, CreateCallback(@Tick));
end;

procedure DeinitializeSetup;
begin
  if TimerId <> 0 then KillTimer(0, TimerId);
end;

procedure RegisterPreviousData(PreviousDataKey: Integer);
var V: String;
begin
  if Desktop then V := '1' else V := '0';
  SetPreviousData(PreviousDataKey, 'desktop', V);
end;

procedure Buttons_(A, B, C: Integer);
var I: Integer;
begin
  for I := 0 to Buttons - 1 do Btn[I].Visible := (I = A) or (I = B) or (I = C);
end;

procedure CurPageChanged(CurPageID: Integer);
var Folder, Busy: Boolean;
begin
  Folder := CurPageID = wpSelectDir;
  // La page de téléchargement d'Inno reste invisible : on garde notre page d'installation
  Busy := (CurPageID = wpPreparing) or (CurPageID = wpInstalling) or (CurPageID = Download.ID);
  WizardForm.OuterNotebook.Visible := False;
  WizardForm.DirEdit.Visible := Folder;
  Check.Visible := Folder;
  CheckArea.Visible := Folder;
  Fill.Visible := Busy;
  Spinner.Visible := Busy;
  Percent.Visible := Busy;
  Status.Visible := Busy;
  if CurPageID = wpWelcome then begin
    SetPicture(RightImg, 'welcome');
    Buttons_(bNext, bCancel, -1);
  end else if Folder then begin
    SetPicture(RightImg, 'folder');
    Buttons_(bInstall, bCancel, bBack);
    Btn[bBrowse].Visible := True;
  end else if Busy then begin
    SetPicture(RightImg, 'installing');
    Buttons_(bCancel, -1, -1);
  end else if CurPageID = wpFinished then begin
    if CableState = CableInstalled then begin
      SetPicture(RightImg, 'done_reboot');
      Buttons_(bFinish, bLaunch, bReboot);
    end else begin
      if CableState = CableFailed then SetPicture(RightImg, 'done_nocable') else SetPicture(RightImg, 'done_ok');
      Buttons_(bFinish, bLaunch, -1);
    end;
  end;
end;

procedure CurInstallProgressChanged(CurProgress, MaxProgress: Integer);
begin
  Status.Caption := CustomMessage('Files');
  if MaxProgress > 0 then Target := (CurProgress * 600) div MaxProgress;
end;

procedure CloseApp;
var Code: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/IM g3control.exe', '', SW_HIDE, ewWaitUntilTerminated, Code);
  Sleep(1200);
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM g3control.exe', '', SW_HIDE, ewWaitUntilTerminated, Code);
  Sleep(500);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var Data, Backup: String;
begin
  Result := '';
  CloseApp;
  Data := ExpandConstant('{userappdata}\g3control\');
  if FileExists(Data + 'profile.json') then begin
    Backup := Data + 'sauvegardes\avant-{#Version}';
    ForceDirectories(Backup);
    CopyFile(Data + 'profile.json', Backup + '\profile.json', False);
  end;
end;

// Retire les traces de l'ancien installateur pour n'avoir qu'une seule entrée dans Windows
procedure RemoveOldInstaller;
var Old, Dir: String;
begin
  if not RegQueryStringValue(HKCU, OldKey, 'UninstallString', Old) then exit;
  Dir := ExtractFileDir(RemoveQuotes(Old));
  DeleteFile(Dir + '\Desinstaller.exe');
  if CompareText(Dir, ExpandConstant('{app}')) <> 0 then begin
    DeleteFile(Dir + '\g3control.exe');
    RemoveDir(Dir);
  end;
  RegDeleteKeyIncludingSubkeys(HKCU, OldKey);
end;

procedure Stage(Caption: String; Value: Integer);
begin
  Status.Caption := Caption;
  Target := Value;
  WizardForm.Update;
end;

// VB-CABLE (VB-Audio, donationware) : paquet officiel, posé seulement s'il manque
function InstallCable: Integer;
var Dir, Setup: String; Code: Integer;
begin
  Result := CableFailed;
  Cabling := True;
  Stage(CustomMessage('CableGet'), 600);
  Download.Clear;
  Download.Add('{#CableUrl}', 'vbcable.zip', '');
  Download.Show;
  try
    try
      Download.Download;
    except
      Log('Téléchargement : ' + GetExceptionMessage);
      exit;
    end;
    Stage(CustomMessage('CablePrepare'), 880);
    Dir := ExpandConstant('{tmp}\vbcable');
    ForceDirectories(Dir);
    if not Exec(ExpandConstant('{sys}\tar.exe'), '-xf "' + ExpandConstant('{tmp}\vbcable.zip') + '" -C "' + Dir + '"', '',
      SW_HIDE, ewWaitUntilTerminated, Code) or (Code <> 0) then exit;
    Setup := Dir + '\VBCABLE_Setup_x64.exe';
    if not FileExists(Setup) then exit;
    Stage(CustomMessage('CableInstall'), 940);
    if ShellExec('runas', Setup, '-i -h', Dir, SW_SHOWNORMAL, ewWaitUntilTerminated, Code) then
      Result := CableInstalled;
  finally
    Download.Hide;
    Cabling := False;
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var App, V: String; Code: Integer;
begin
  if CurStep <> ssPostInstall then exit;
  App := ExpandConstant('{app}\g3control.exe');
  RemoveOldInstaller;
  if not Desktop then DeleteFile(ExpandConstant('{userdesktop}\G3 Control.lnk'));
  if not (RegQueryStringValue(HKCU, 'Software\G3Control', 'NoAutostart', V) and (V = '1')) then
    RegWriteStringValue(HKCU, RunKey, 'G3Control', '"' + App + '" --background');
  if not WizardSilent then begin
    Stage(CustomMessage('CableCheck'), 600);
    // Code 0 : le câble est déjà là
    if not Exec(App, '--has-cable', '', SW_HIDE, ewWaitUntilTerminated, Code) then CableState := CableFailed
    else if Code = 0 then CableState := CablePresent
    else CableState := InstallCable;
  end;
  Target := 1000;
  Shown := 1000;
  ShowProgress;
  WizardForm.Update;
  // Mise à jour demandée depuis le logiciel (/MAJ=1) : on rouvre sa fenêtre
  if ExpandConstant('{param:MAJ|0}') = '1' then Exec(App, '', '', SW_SHOWNORMAL, ewNoWait, Code)
  else Exec(App, '--background', '', SW_SHOWNORMAL, ewNoWait, Code);
end;

function InitializeUninstall: Boolean;
begin
  CloseApp;
  Result := True;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var Data: String; Code: Integer;
begin
  // Rend à Windows le vrai micro avant d'effacer le logiciel
  if CurUninstallStep = usUninstall then begin
    CloseApp;
    Exec(ExpandConstant('{app}\g3control.exe'), '--restore-mic', '', SW_HIDE, ewWaitUntilTerminated, Code);
  end;
  if CurUninstallStep <> usPostUninstall then exit;
  RegDeleteValue(HKCU, RunKey, 'G3Control');
  Data := ExpandConstant('{userappdata}\g3control');
  DelTree(Data + '\vbcable', True, True, True);
  if UninstallSilent then exit;
  if MsgBox(CustomMessage('RemoveData'), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then begin
    DelTree(Data, True, True, True);
    RegDeleteKeyIncludingSubkeys(HKCU, 'Software\G3Control');
  end;
end;
