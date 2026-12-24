@echo off
rem Builds TuringCheck and installs it in release\ (TuringCheck.exe and turingcheck-mcp.exe).
rem Usage: double-click, or "build.bat nopause" from a script.
rem A program that is running is only renamed to *.old-<number>.exe: restart it to use the new version.
setlocal
set "RESULT=1"
pushd "%~dp0" || goto :end

where cargo >nul 2>nul
if errorlevel 1 (
    echo Rust is not installed: see https://rustup.rs
    goto :end
)

rem A local file, not published, can choose another work folder by setting CARGO_TARGET_DIR.
if not defined CARGO_TARGET_DIR if exist "tools\local-env.bat" call "tools\local-env.bat"
rem Compiling on a network drive is slow: by default the work files stay on this PC.
if not defined CARGO_TARGET_DIR set "CARGO_TARGET_DIR=%LOCALAPPDATA%\turingcheck-build"

echo Building TuringCheck, this can take several minutes...
cargo build --release -p turingcheck -p turingcheck-mcp
if errorlevel 1 (
    echo.
    echo BUILD FAILED: nothing was installed.
    goto :end
)

if not exist release mkdir release
call :install turingcheck.exe TuringCheck || goto :end
call :install turingcheck-mcp.exe turingcheck-mcp || goto :end
rem Former name of the program: the AI tool already registered keeps working, the old window is put aside.
if exist "release\checkdeck-mcp.exe" (
    ren "release\checkdeck-mcp.exe" "checkdeck-mcp.old-%RANDOM%%RANDOM%.exe" || goto :end
    copy /y "release\turingcheck-mcp.exe" "release\checkdeck-mcp.exe" >nul || goto :end
)
if exist "release\Checkdeck.exe" ren "release\Checkdeck.exe" "Checkdeck.old-%RANDOM%%RANDOM%.exe"
set "RESULT=0"
echo.
echo Done: "%CD%\release\TuringCheck.exe"
echo If TuringCheck is open, close it and open it again.

:end
popd
if /i not "%~1"=="nopause" pause
exit /b %RESULT%

rem Installs one program: %1 = built file, %2 = installed name without extension.
:install
copy /y "%CARGO_TARGET_DIR%\release\%~1" "release\%~2.new.exe" >nul || goto :failed
if not exist "release\%~2.exe" goto :place
ren "release\%~2.exe" "%~2.old-%RANDOM%%RANDOM%.exe" || goto :failed
:place
ren "release\%~2.new.exe" "%~2.exe" || goto :failed
exit /b 0
:failed
echo INSTALL FAILED for %~2.exe
exit /b 1
