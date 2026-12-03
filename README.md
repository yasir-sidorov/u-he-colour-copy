<h1 align="center">U He Colour Copy - Color Picker and Palette Utility for Windows 10/11</h1>

<p align="center"><i>U He Colour Copy is a small Windows utility for grabbing colors off the screen, pulling palettes out of images, and converting between RGB and hex values. It is aimed at designers, print prepress staff, and anyone who has ever squinted at a pixel and wondered what its exact code was.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-e11d48?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="U He Colour Copy on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://yasir-sidorov.github.io/u-he-colour-copy/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About U He Colour Copy

U He Colour Copy is a color matching and palette tool from U He, a small software house that focuses on practical desktop utilities rather than large creative suites. It differs from the color pickers bundled with image editors in that it works across the whole desktop, so you can sample a color from a browser, a PDF, a video frame, or a competitor's packaging photo without first importing anything into a document.

The program was built for the everyday reality of Windows design and print work, where colors arrive from many sources at once: a client sends a JPEG, a colleague quotes a hex code in chat, a printer asks for CMYK-looking RGB values, and a brand guide lives in a PDF. U He Colour Copy sits quietly in the tray and handles those small color chores, leaving your main editor free for actual editing.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit, version 1809) | Windows 11 (64-bit, current release) |
| CPU | Dual-core 1.6 GHz | Quad-core 2.4 GHz or faster |
| RAM | 2 GB | 8 GB |
| GPU or network | Any DirectX 10 capable GPU | DirectX 12 capable GPU |
| Storage | 120 MB free space | 500 MB free space on an SSD |
| Screen color sampling | Single monitor at 100% scaling | Multiple monitors, any scaling level |

## What It Does

* Captures the exact color of any pixel on the desktop, including pixels inside other applications, browsers, and video players.
* Extracts a ranked palette from a still image by analyzing color frequency and clustering near-identical shades together.
* Converts a picked color between RGB, hex, and HSL representations and copies any of them to the clipboard with a single keypress.
* Keeps a rolling clipboard history of recently sampled colors so a shade picked twenty minutes ago can be recalled without resampling.
* Saves palettes to a named file that can be reopened later or shared with a colleague.
* Magnifies the area around the cursor so you can aim at a single pixel rather than a blurry region.
* Restores the palette and history when the program restarts, so a session's work is not lost.

## Why It's Useful

Anyone who has tried to match a color from a photograph knows the problem: the eyedropper in an image editor only reads pixels inside that editor, so you end up screenshotting, pasting, and cropping before you can even start. U He Colour Copy reads the screen directly, which means the color of a button on a website or a stripe on a scanned letter is one click away.

Print workflows have their own version of this pain. A client approves a shade in an email, you sample it, and three hours later you cannot remember whether it was #2E7D32 or #2F7E33. The clipboard history keeps those samples in order, and the saved palettes mean the final set can be reopened next week without digging through chat logs.

The palette extraction is the third reason people keep it installed. Dropping in a logo or a product photo and getting back the dominant five or six colors is far faster than sampling by eye, and it usually surfaces a shade the eye glosses over. For brand-adjacent work, that is often the difference between a palette that feels right and one that merely looks close.

## Getting Started

1. Download the installer from the releases section of this page and run it, accepting the default install location unless you have a reason to change it.
2. Launch U He Colour Copy from the Start menu; it opens a small main window and adds an icon to the system tray.
3. Open Settings > General and choose whether the program should start with Windows; leaving it on is convenient if you sample colors most days.
4. Press the picker hotkey (Ctrl+Shift+C by default) and click any pixel on screen to take your first sample.
5. Confirm the sample appeared in the history panel on the right side of the main window and that the hex value was copied to the clipboard.

## Common Tasks

**Sample a color from a website.** Press Ctrl+Shift+C, hover over the element you want, and click. The hex code lands on the clipboard and the sample is added to the history panel.

**Build a palette from a logo file.** Drag the image onto the main window, choose Extract Palette from the toolbar, and set the palette size in the dialog that appears. The resulting swatches can be saved with File > Save Palette.

**Reuse a color from earlier in the day.** Open the History tab and click any entry to copy it again; right-click an entry to pin it so it survives a history clear.

**Convert a hex code a colleague sent.** Paste the code into the input field at the top of the main window and press Enter. The RGB and HSL equivalents appear below, and each value has its own copy button.

## FAQ

### Can U He Colour Copy sample colors from a game or a video player?
Yes, in most cases. It reads the desktop framebuffer, so anything visible on screen can be sampled. A few full-screen exclusive games block screen capture, but windowed and borderless modes work normally.

### Does it support multiple monitors with different scaling settings?
Yes. The picker accounts for per-monitor DPI scaling, so the sampled color matches the pixel you actually clicked rather than an offset neighbor.

### What image formats can the palette extractor read?
PNG, JPEG, BMP, GIF, TIFF, and WebP are supported. Very large TIFFs are downsampled first, which is faster but can merge near-identical shades.

### Where are saved palettes stored?
By default in your Documents folder under U He Colour Copy\Palettes. The location can be changed in Settings > General if you prefer to keep them on a synced drive.

## Notes

U He Colour Copy is a product of U He. Windows is a trademark of Microsoft Corporation. Other product and company names mentioned on this page are the property of their respective owners.