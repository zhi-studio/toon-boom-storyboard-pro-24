<h1 align="center">Toon Boom Storyboard Pro 24 - Storyboarding and Previz Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-ea580c?style=flat" alt="Version 2026"></p>

<p align="center"><i>Toon Boom Storyboard Pro 24 - storyboard software, animatics, camera moves, previz</i></p>

<p align="center"><img src="./assets/cover.png" alt="Toon Boom Storyboard Pro 24 on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">Install Guide for Windows 10/11</h2>

<p align="center">
  <a href="https://zhi-studio.github.io/toon-boom-storyboard-pro-24/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added a 3D scene staging panel that supports per-layer depth offsets and camera path snapping to imported FBX and OBJ geometry.
* Improved animatic playback performance on multi-track audio projects, cutting scrub latency on long timelines by roughly 30 percent.
* Fixed an export bug where PNG sequences with alpha channels lost transparency after the second shot in a scene.
* Added native import of PSD storyboard panels with layer groups mapped to individual panel layers.
* Removed the legacy Flash SWF panel export, which had been deprecated in the previous major version.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 24.1.2 | 2026-02-11 | 3D staging panel, FBX camera snapping, alpha export fix |
| 24.1.1 | 2026-01-20 | PSD layer group import, audio scrub speedup, panel grid fix |
| 24.1.0 | 2025-12-09 | 3D scene staging, camera path editor, avatars on panels |
| 24.0.3 | 2025-11-04 | Timeline zoom bug, PDF export margins, audio sync drift fix |
| 24.0.2 | 2025-10-15 | Startup crash on dual monitor, pen pressure curve fix |

## Core features

* Draw and refine storyboard panels with vector and bitmap brushes, pressure sensitivity, and on-panel text and captions.
* Build animatics on a multitrack timeline with layered audio tracks, waveform display, and frame-accurate scrubbing.
* Animate camera moves along 2D paths and 3D trajectories, with easing controls and live preview in the viewer.
* Stage scenes in 3D with a ground plane, layer depth, and camera perspective matched to the final shot.
* Import scripts and beat sheets, then auto-assign panels to shots and scenes from the breakdown.
* Export to PDF, PNG, JPEG, and movie formats, with per-panel and per-scene batch options.
* Track panel metadata such as shot number, duration, dialogue, and notes, and push it to connected pipeline tools.
* Undo history, autosave intervals, and project templates configurable per user profile.

## Migration from previous versions

Storyboard Pro 24 writes projects in a new SBP file format, and projects saved in 24 cannot be opened by 23.x or earlier. The legacy SWF panel export is gone, and the camera move editor was replaced by the camera path editor, so custom camera presets from previous versions do not carry over. Settings moved from the per-user AppData folder to a versioned profile directory under Documents.

Before upgrading, open each active project in the previous version and export a PDF archive of the panels, then back up the old AppData settings folder. After installing 24, run the profile import from the Preferences dialog, point it at the backup folder, and verify camera presets and brush sets reappear. Projects saved by 23.x open in 24 on first launch and are converted automatically.

## FAQ

### Can I open a project saved in Storyboard Pro 23 after installing version 24?

Yes. Projects from 23.x convert automatically on first open, and the original file is left untouched. The converted copy is saved in the SBP format used by 24, so keep a backup of the 23.x file if you still need to open it in the older version.

### Where did the SWF panel export go?

SWF export was removed in 24.0. Use PDF with embedded raster panels for review copies, or PNG sequences when you need per-panel images for web or compositing. The same batch export dialog handles all three formats.

### Do the 3D staging panel and camera path editor work with imported models?

They do. FBX and OBJ imports place geometry on the 3D ground plane, and camera paths can snap to imported objects. Depth offsets are stored per layer in the scene, so renaming layers keeps the offsets intact.

### How do I move my brush presets and keyboard shortcuts from the old version?

Both live in the old AppData settings folder. Copy that folder to a safe location before uninstalling the previous version, then use the profile import in Preferences to bring brush sets and shortcut maps into 24.

## Notes
​
Toon Boom and Storyboard Pro are trademarks of Toon Boom Animation Inc. This project is not affiliated with or endorsed by Toon Boom Animation Inc. Version numbers and dates reflect the public release history; consult the vendor for current licensing and support terms.

<!-- m:14ff3418f1 -->
