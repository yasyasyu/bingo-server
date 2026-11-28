@echo off
rem Allow phones on the same (private) network to reach backend.exe.
rem Runs allow-firewall.ps1 in the same folder. Administrator rights are requested.
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0allow-firewall.ps1" %*
