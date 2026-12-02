@echo off
setlocal EnableExtensions DisableDelayedExpansion
cd /d "%~dp0" || goto fail
title PROJECT X - Unified Launcher
where rustc >nul 2>&1 || (echo [ERRO] rustc nao encontrado. & goto fail)
where cargo >nul 2>&1 || (echo [ERRO] Cargo nao encontrado. & goto fail)
:temp
set "GUARD_DIR=%TEMP%\project-x-guard-%RANDOM%-%RANDOM%-%RANDOM%"
if exist "%GUARD_DIR%" goto temp
mkdir "%GUARD_DIR%" || goto fail
echo [INFO] Preparando protecao de instancia...
rustc --edition=2024 "%~dp0tools\launcher_guard.rs" -o "%GUARD_DIR%\guard.exe"
if errorlevel 1 goto cleanup_fail
"%GUARD_DIR%\guard.exe"
set "RESULT=%ERRORLEVEL%"
rmdir /s /q "%GUARD_DIR%"
if not "%RESULT%"=="0" goto fail
echo [OK] Encerrado normalmente.
pause
exit /b 0
:cleanup_fail
rmdir /s /q "%GUARD_DIR%"
:fail
echo [ERRO] Inicializacao interrompida. Consulte a etapa acima e a pasta logs.
pause
exit /b 1
