@echo off
chcp 65001 >nul
setlocal
set "LOGDIR=%APPDATA%\VoxelCraft"
if not exist "%LOGDIR%" mkdir "%LOGDIR%"
set "LOGFILE=%LOGDIR%\voxelcraft.log"
echo Iniciando VoxelCraft en modo diagnostico...
echo Registro: "%LOGFILE%"
set "RUST_LOG=info"
set "RUST_BACKTRACE=1"
"%~dp0VoxelCraft.exe" %* > "%LOGFILE%" 2>&1
set "EXITCODE=%ERRORLEVEL%"
if not "%EXITCODE%"=="0" (
    echo.
    echo VoxelCraft se cerro con codigo %EXITCODE%. Revisa el archivo de registro:
    echo %LOGFILE%
    echo.
    pause
)
endlocal
