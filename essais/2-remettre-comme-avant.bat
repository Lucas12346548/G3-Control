@echo off
title repos du processeur coupe comme avant
rem Demande les droits administrateur
fltmc >nul 2>&1 || (powershell -NoProfile -Command "Start-Process -FilePath '%~f0' -Verb RunAs" & exit /b)
powercfg /setacvalueindex scheme_current sub_processor IDLEDISABLE 1
powercfg /setdcvalueindex scheme_current sub_processor IDLEDISABLE 1
powercfg /setactive scheme_current
if errorlevel 1 (echo ECHEC : le reglage n a pas change.) else (echo C est fait : repos du processeur coupe comme avant.)
echo Ferme le Gestionnaire des taches puis rouvre le.
pause
