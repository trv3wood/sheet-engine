@echo off
cargo build --release
xcopy /Y target\release\formula* ..\install\
xcopy /Y target\release\formula* ..\install\
