# XEN Creator Studio brand assets

The original XEN mark takes its intersecting strokes, diagonal highlight and restrained blue-violet palette from the approved Light and Dark references. The layout preserves the Windows menu and five working destinations. Wide Studio layouts place the clip list beside the preview and media inspector. Narrow layouts stack these regions with the same keyboard controls. The mockups' account, notification, and Media Library elements remain roadmap items.

| Use | Asset |
| --- | --- |
| App tile, header and scalable browser favicon | [App symbol](../../public/brand/app-icon.svg) |
| Standalone mark and single-color printing | [Compact symbol](../../public/brand/symbol.svg) · [Monochrome](../../public/brand/symbol-monochrome.svg) |
| Primary horizontal lockups | [Light](../../public/brand/xen-horizontal-light.svg) · [Dark](../../public/brand/xen-horizontal-dark.svg) |
| Windows resource, taskbar and shortcut source | [Multi-resolution ICO](../../src-tauri/icons/icon.ico) |
| Raster icon sizes | [16](../../public/brand/16x16.png), [24](../../public/brand/24x24.png), [32](../../public/brand/32x32.png), [48](../../public/brand/48x48.png), [64](../../public/brand/64x64.png), [128](../../public/brand/128x128.png), [256](../../public/brand/256x256.png), [512](../../public/brand/512x512.png) |
| Windows NSIS installer artwork | [150 × 57 header](../../src-tauri/installer/header.bmp) · [164 × 314 sidebar](../../src-tauri/installer/sidebar.bmp) |
| Future update surface | [Update artwork](../../public/brand/update.svg) |

The mark and lettering are drawn SVG paths. The caption uses Windows system typography and does not bundle fonts. Use the provided Tauri CLI icon command with the square source to regenerate the ICO and PNGs. Run the [installer art script](../../scripts/brand-installer-art.ps1) with Windows PowerShell to refresh the BMPs. The interface uses the mark in the shell and the theme-matched lockup in About. Tauri uses the ICO and the NSIS artwork paths. Windows assigns the executable resource to the default taskbar and shortcut, with explicit shortcut details deferred to the installation pilot. The package has no splash asset. Startup is already handled by the native window and workspace.

Public trademark clearance, actual shortcut activation and full installer or updater artwork presentation belong to distribution qualification. The portable candidate leaves the current installation and application identifier intact.
