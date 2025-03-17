@echo off
cargo build
xcopy /Y target\debug\*.dll lib\
xcopy /Y target\debug\*.lib lib\
xcopy /Y target\release\*.dll lib\
xcopy /Y target\release\*.lib lib\
