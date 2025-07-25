@echo off
title TEST
color 0A
echo ========================================
echo     TEST
echo ========================================
echo.
echo Starting development server...
echo System will be available at: http://localhost:3000
echo.
timeout /t 3 /nobreak >nul
start http://localhost:3000
npm run dev
echo.
echo TESTSystem has been stopped.
pause