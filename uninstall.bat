@echo off
rem ============================================================
rem  CRC32 - удаление пункта из контекстного меню Windows
rem ============================================================
cd /d "%~dp0"

if not exist "%~dp0crc32menu.exe" (
    echo [ОШИБКА] Рядом с этим файлом должен лежать crc32menu.exe
    pause
    exit /b 1
)

start "" "%~dp0crc32menu.exe" --uninstall
exit /b 0
