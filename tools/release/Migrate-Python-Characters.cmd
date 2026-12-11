@echo off
rem Imports the characters, guilds and mail of a v0.7.0-alpha (Python) install into the
rem Rust server's database. Stop the server and close the launcher first.
cd /d "%~dp0"
"%~dp0darkblood-tools.exe" migrate-python-db %*
echo.
pause
