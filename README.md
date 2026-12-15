<h1 align="center">Zoner Photo Studio X - Photo Editor and Catalog Manager on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-0969da?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Zoner Photo Studio X - photo editor, image catalog, RAW processing, batch editing</i></p>

<p align="center"><img src="./assets/cover.png" alt="Zoner Photo Studio X on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">⬇️ Setup and Launch</h2>

<p align="center">
  <a href="https://martinr1105.github.io/zoner-photo-studio-x/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a Develop module history panel that stores up to 50 edit steps per photo and restores any step with a single click.
* Improved RAW decode speed by roughly 30 percent for 45 megapixel and larger files in the Develop and Editor modules.
* Fixed a catalog indexing bug that left imported HEIC files without thumbnails until the folder was reopened.
* Added batch export presets for WebP and AVIF under File > Export, including size limits and metadata stripping.
* Removed the legacy TWAIN scanner driver bridge; scanning now goes through the WIA interface only.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-10 | Develop history panel, faster RAW decode, WebP and AVIF export |
| 2026.1 | 2025-11-18 | Catalog sync fixes, new lens profiles, GPU memory handling |
| 2025.3 | 2025-08-26 | HEIC import rework, XMP sidecar fixes, batch rename presets |
| 2025.2 | 2025-05-13 | Print module color fix, catalog backup scheduling, video trim |
| 2025.1 | 2025-02-04 | Startup speed, thumbnail cache rebuild, panorama stitch fixes |

## Core features

* Manage large image libraries in the Catalog module with keywords, ratings, color labels, and smart collections.
* Edit photos non-destructively in the Develop module with layers, masks, healing brush, and gradient filters.
* Open and process RAW files from Canon, Nikon, Sony, Fujifilm, Olympus, and Panasonic cameras.
* Run batch operations such as resize, rename, watermark, and format conversion across selected folders.
* Browse, rate, and cull photos quickly in the Manager module with side by side comparison views.
* Create prints, calendars, and photo books in the Print module with ICC profile support.
* Process HDR, panorama, and focus stacking composites from the Tools menu.
* Back up and synchronize catalogs to local drives or cloud folders on a schedule.

## Migration from previous versions

Version 2026.2 moves the catalog database to a new schema and stops reading catalogs created before version 2024.1. The legacy TWAIN scanner bridge is gone, and export presets saved in older formats are converted on first launch. Edited photos keep their sidecar and history data, but Develop history recorded before 2025.1 is flattened into the final rendered state.

Before upgrading, open Catalog > Backup Catalog and save a copy to a separate drive. Install 2026.2 over the existing installation, then let the first launch convert the catalog. If you keep catalogs in a custom location, point Settings > Catalog to the converted file after the import finishes.

## FAQ

### Does the 2026.2 catalog conversion overwrite my original catalog file?

No. The conversion writes a new catalog file and keeps the old one in the same folder with a backup suffix until you delete it manually.

### Can I keep using my saved export presets from 2025.x?

Yes. Presets are converted on first launch, and any preset that used the removed TWAIN output is flagged in the Export dialog so you can pick a WIA target.

### Where are Develop history steps stored after the update?

History is stored inside the catalog database rather than in sidecar files, so copying a sidecar to another machine carries only the final edit state.

### Do scheduled catalog backups still run after upgrading?
​
Yes, existing schedules carry over. Check Catalog > Backup Catalog after the first launch to confirm the destination path and retention count.

## Notes

Zoner Photo Studio X is a product of Zoner Software. Windows is a trademark of Microsoft Corporation. Camera and lens names are trademarks of their respective manufacturers. Feature availability and file format support may vary by release and license tier.

<!-- m:0b74c0f468 -->

