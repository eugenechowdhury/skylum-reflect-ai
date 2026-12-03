<h1 align="center">Skylum Reflect AI - AI Reflection Removal Tool on Windows 10/11</h1>

<p align="center"><i>Skylum Reflect AI is a Windows application that detects and removes reflections and glare from photographs, primarily those taken through glass. It is aimed at real estate photographers, product shooters, and anyone who regularly photographs interiors, storefronts, or items behind windows and display cases.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-2563eb?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Skylum Reflect AI on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://eugenechowdhury.github.io/skylum-reflect-ai/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Skylum Reflect AI

Skylum Reflect AI belongs to a category of photo editing tools known as reflection removers, and it is developed by Skylum, the company behind Luminar and other consumer photo software. What sets it apart from manual retouching in a general-purpose editor is that it detects glass glare automatically rather than asking the user to paint over reflections by hand, and it processes whole folders of images in a single batch instead of one file at a time.

The program was built for the kind of work where reflections are a recurring nuisance rather than an occasional accident: photographing furnished rooms through windows, shooting products inside display cases, or documenting storefronts from the street. On Windows it fits alongside a standard editing suite rather than replacing it, reading common photo formats and writing results back out for further color or crop work elsewhere. Edits are non-destructive, so the original image stays intact and any cleanup can be revisited or reversed.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit, version 1903 or later) | Windows 11 (64-bit, current release) |
| CPU | Intel Core i5 or AMD equivalent, 4 cores | Intel Core i7 or AMD Ryzen 7, 8 cores |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 12 compatible with 4 GB VRAM | Dedicated GPU with 8 GB VRAM or integrated NPU |
| Storage | 4 GB free space for installation | 20 GB free on an SSD for working folders |
| Input formats | JPEG and PNG | JPEG, PNG, TIFF, and 16-bit TIFF |

## What It Does

* Detects glass reflections and glare in a photo automatically, without requiring the user to select or mask regions by hand.
* Removes detected reflections while reconstructing the detail underneath, such as the contents of a room seen through a window.
* Processes an entire folder of photos in one batch, applying the same detection and cleanup to each file in sequence.
* Preserves the original image and stores each cleanup as a non-destructive layer that can be toggled, adjusted, or discarded later.
* Handles high-resolution files from full-frame and medium-format cameras without downscaling them before processing.
* Exports finished images to JPEG, PNG, or TIFF at a chosen quality and destination folder.

## Why It's Useful

If you photograph interiors for a living, you already know the problem: a room shot through a window picks up the reflection of whatever is behind the camera, and a storefront shot from the sidewalk carries the street and the sky in the glass. Fixing that by hand in a general editor means cloning, healing, and patching for ten or fifteen minutes per image, and on a gallery of thirty listings that adds up to an afternoon. Reflect AI does the detection and the repair in one pass, so the time goes into choosing the best frame rather than rescuing it.

The batch processing matters for the same reason. Real estate and product work arrives in folders, not single files, and a tool that only handles one image at a time forces you to sit and babysit it. Pointing the program at a folder and walking away while it works through the queue changes the shape of the editing day.

Non-destructive editing is the quieter benefit. Reflections are not always unwanted, and a cleaned-up image is not always the right call. Because the original is never overwritten, you can compare the before and after side by side, keep both versions, and change your mind without re-importing anything.

## Getting Started

1. Download the installer from the Skylum website and run it, accepting the default installation path unless you have a reason to change it.
2. Launch Skylum Reflect AI from the Start menu and sign in with your Skylum account when prompted.
3. Open Settings and set the default output folder to a location on your fastest drive, so exported files do not land on a slow external disk.
4. Drag a single test photo into the main window, let the automatic detection finish, and review the result in the before/after preview.
5. Adjust the removal strength slider if the cleanup looks too aggressive or leaves traces, then click Export to write the corrected file to your output folder.
6. Once the single-image result looks right, switch to Batch mode, add the rest of the folder, and start the queue.

## Common Tasks

**Clean up a set of real estate interior shots.** Open the Batch panel, click Add Folder, and select the folder of listing photos. Leave detection on automatic and press Start; the queue processes each image and writes the results to your output folder.

**Photograph a product inside a display case.** Import the image, wait for the automatic glare detection to highlight the glass region, and adjust the removal strength slider until the case contents read clearly. Export as TIFF if the file will go on to further retouching.

**Recover a shot where the reflection is only partly unwanted.** Use the layer panel to toggle the cleanup layer off entirely, or lower its opacity so some of the original glass character remains. The original file is untouched, so nothing is lost by experimenting.

**Send finished images straight to a client folder.** Set the output path in Settings to the delivery folder, choose JPEG at high quality, and run the batch. Files land in the destination with their original names intact.

## FAQ

### Does Skylum Reflect AI work on photos that were not taken through glass?

It can, but it is tuned for glass reflections and glare specifically. Using it on ordinary photos without reflective surfaces usually produces little change rather than damage, since the detection step finds nothing to remove.

### Can I run a batch overnight and check the results the next morning?

Yes. Batch processing runs through the queue without supervision, and because every edit is non-destructive, you can review each result afterward and re-run any image that needs a different removal strength.

### What happens to my original files during batch processing?

Originals are never modified. The program reads each source file and writes a new output file to the destination folder you have configured, leaving the source directory exactly as it was.

### Does Skylum Reflect AI require an internet connection to remove reflections?

The removal itself runs on your machine. An internet connection is needed for sign-in and license validation, and for downloading the current detection models during installation or updates.

## Notes

Skylum Reflect AI is a product of Skylum Software. Windows is a trademark of Microsoft Corporation. Feature availability and system requirements may change between releases; consult the official Skylum documentation for the version you have installed.