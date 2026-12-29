# Contributing to Misho Joy

English and Arabic reports are welcome. تقدر تكتب المشكلة أو الاقتراح بالعربي.

[Report a bug](https://github.com/OXR0/MishoJoy/issues/new?template=bug.yml) · [Suggest a feature](https://github.com/OXR0/MishoJoy/issues/new?template=feature.yml)

## Try a change

1. Fork the project, clone your fork and create a branch from `main`.
2. On Windows x64 with Rust MSVC 1.85.0, run `.\build.ps1` in PowerShell. Close any running copy with Ctrl + Alt + Q before launching `work\MishoJoy3.exe`.
3. Run `.\build.ps1 -Test`. The test program renders to hidden surfaces and checks click alignment, random behavior and wheel effects. Volume is checked when a playback device is available.
4. Open a pull request against `main`. Describe what changed and how you tested it. For animation changes, a short recording of just the cat helps reviewers.

## Where to edit

| File under src | Purpose |
| --- | --- |
| lively.rs | Win32 overlay, input, drawing and shortcuts |
| lively_play.rs | Roaming, timing, wheel selection and toy movement |
| lively_room.rs and lively_tab.rs | Cat Room and Tricks controls |
| joy_moves.rs, extras.rs and tricks.rs | Animation poses, toys and accessories |
| arc_fx.rs | Lightning during Roll |
| lively_tests.rs | Regression tests |

## Before submitting

- Test a click near each screen edge, drag and release, then scroll slowly and quickly.
- Let Misho roam, interrupt a trick and confirm the cursor returns to your click. Check that quitting restores the Windows pointer.
- Keep generated files in `work/`. Leave the published executable untouched in source changes.
- Crop personal information out of screenshots and use only artwork you can share under the [MIT license](LICENSE).
