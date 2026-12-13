@echo off
chcp 65001 >nul
cd /d "%~dp0"
echo ============================================
echo   FrameCraft 摄影边框工作室 启动中...
echo   启动后将自动打开 http://localhost:5178
echo ============================================
start "" cmd /c "timeout /t 2 /nobreak >nul && start http://localhost:5178"
npm run dev
pause
