# Misho Joy

[![Windows checks](https://github.com/OXR0/MishoJoy/actions/workflows/windows.yml/badge.svg?branch=main)](https://github.com/OXR0/MishoJoy/actions/workflows/windows.yml)
[![MIT license](https://img.shields.io/badge/license-MIT-24745b)](LICENSE)
[![Windows x64](https://img.shields.io/badge/Windows-x64-1769aa)](https://github.com/OXR0/MishoJoy/releases/latest)
![Rust](https://img.shields.io/badge/Rust-1.85.0-a44a28)

A tiny animated cat for Windows x64, written in Rust. Misho follows your pointer, reaches for the exact spot you click and wanders off to play when you take a break.

**[Download MishoJoy3.exe](https://github.com/OXR0/MishoJoy/releases/download/v3.0.0/MishoJoy3.exe)** · [Build from source](#build-from-source) · [Contribute](CONTRIBUTING.md) · [بالعربي](#بالعربي)

![Misho hugging a teddy, kneading, chasing bubbles, sniffing a flower, waving, dreaming and playing with a kitten](docs/tricks.gif)

## Getting started

1. Close any earlier copy with **Ctrl + Alt + Q**. Run the portable executable. It is unsigned.
2. Open **Tricks** to pick an activity, or leave **Roam** on. Keep the mouse still for two to three seconds to see the first automatic trick at the default setting.
3. Pick a break of **1–2**, **2–4** or **4–8 seconds** between tricks. Moving the mouse calls Misho back. Naps are random.
4. Open **Cat Room** to pet Misho, offer a fish, play with the laser or try accessories.

Scroll faster to spin faster. Choose Random, Roll, Tail chase or Oiia under **Wheel**. Lightning appears only during Roll.

![Roll with lightning next to Tail chase and Oiia without lightning](docs/wheel.gif)

## All 16 tricks

![Trick picker and break settings](tricks.png)

| Trick | What Misho does |
| --- | --- |
| Teddy hug | Squeezes a little bear as hearts float up. |
| Kneading | Alternates paws on a pink cushion. |
| Bubbles | Reaches up to pop bubbles on either side. |
| Tiny friend | Takes a kitten for a walk and stops for a cuddle. |
| Paw wave | Winks and waves a pink paw. |
| Fish dreams | Curls up under a blanket and dreams of a fish. |
| Flower sniff | Leans toward a flower and scatters petals. |
| Peekaboo | Pops out of a cardboard box. |
| Yarn hunt | Pounces on a bouncing yarn ball. |
| Toy mouse | Stalks and swats a toy mouse. |
| Butterfly | Follows a fluttering butterfly. |
| Laser tag | Chases a red dot and tries to catch it. |
| Explore | Walks around, looks about, grooms and stretches. |
| Grooming | Washes up with a paw. |
| Tail chase | Spins in a little circle chasing its tail. |
| Oiia spin | Spins in place like a turntable. |

Random picks skip the last three tricks. Ordinary naps share a cooldown with Fish dreams. Click a card to choose a specific trick yourself.

## Controls

Hold **Ctrl + Alt** and press a key.

| Key | Action |
| --- | --- |
| Q | Quit and restore the Windows cursor |
| P | Pause or resume |
| T | Show or hide the control panel |
| J | Try a random trick |
| R | Toggle roaming |
| S | Change size |
| C | Cycle pointer styles |
| O | Switch between black and orange |
| M | Toggle sound |
| L | Toggle Roll lightning |
| F / B / K | Feed a fish, play peekaboo or pet Misho |

Closing the panel leaves the cat running. Use **Quit** or **Ctrl + Alt + Q** to exit.

## Windows integration

The app uses a transparent overlay, global mouse input and hotkeys. It temporarily changes the standard arrow cursor and reads the system volume for the meow animation. The app runs locally. If a forced shutdown leaves the custom arrow in place, reapply your cursor scheme in Windows Mouse Properties under **Pointers**.

## Build from source

Use PowerShell on Windows x64 with the Rust MSVC toolchain. Tested with Rust 1.85.0 and the bundled `rust-lld` linker. No external Rust crates are required.

```powershell
.\build.ps1
.\build.ps1 -Test
```

The build writes `work\MishoJoy3.exe`. The tests exercise the renderer, pointer targeting, random activity selection, break timing and wheel effects. Run them from a Windows desktop session with audio output available. Test images and measurements stay in `work\`.

The SHA-256 of the prebuilt executable is `657a6c99edbc3c515a50f348021affee5f482dd0bd2afc9196d5e72d73ea333d`.

## Help and contributions

[Report a bug](https://github.com/OXR0/MishoJoy/issues/new?template=bug.yml) · [Suggest a feature](https://github.com/OXR0/MishoJoy/issues/new?template=feature.yml) · [Contributor guide](CONTRIBUTING.md)

Misho Joy is available under the [MIT License](LICENSE). Keep the copyright and permission notice with copies or substantial portions of the software.

## بالعربي

[حمّل البرنامج لويندوز 64 بت](./MishoJoy3.exe?raw=true) وشغّله من غير تثبيت. من **Tricks** تقدر تختار حركة أو تغيّر وقت الراحة بين الحركات. سيب **Roam** شغّال عشان ميشو يلعب لوحده. أول ما تحرّك الماوس هيرجع لك.

اضغط **Ctrl + Alt + T** لفتح لوحة التحكم، و**Ctrl + Alt + J** لحركة عشوائية، و**Ctrl + Alt + Q** لإغلاق البرنامج واسترجاع مؤشر ويندوز.

المشروع مفتوح المصدر برخصة [MIT](LICENSE). تقدر [تبلّغ عن مشكلة](https://github.com/OXR0/MishoJoy/issues/new?template=bug.yml) أو [تقترح حركة جديدة](https://github.com/OXR0/MishoJoy/issues/new?template=feature.yml) بالعربي.
