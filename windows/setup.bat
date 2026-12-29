@echo off
rem Makes a LiveSplit layout with the Factorio auto splitter in it, and example splits, and opens LiveSplit with them.
rem It only writes the files Factorio.lsl, Factorio.lss and Factorio.txt in this folder. Splits that are there already are kept.
title Factorio auto splitter
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0setup\setup.ps1"
if errorlevel 1 pause
