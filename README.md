<h1 align="center">Miktex - TeX and LaTeX Distribution for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2b8a3e?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-2ea44f?style=flat&labelColor=161b22" alt="Release 2026"></p>
​
<p align="center"><i>Miktex - LaTeX distribution, package manager, pdfLaTeX engine, XeLaTeX typesetting</i></p>

<p align="center"><img src="./assets/cover.png" alt="Miktex on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Quick Setup for Windows</h2>

<p align="center">
  <a href="https://chukwudi5154.github.io/miktex/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Miktex

MiKTeX is a TeX and LaTeX distribution for Windows maintained by the MiKTeX Project. It ships the typesetting engines (pdfLaTeX, XeLaTeX, LuaLaTeX), a package manager, and on-demand package installation so documents compile without manual dependency hunting.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1 GHz dual-core | 2 GHz quad-core |
| RAM | 2 GB | 8 GB |
| Network | Required for on-the-fly package install | Broadband connection |
| Storage | 200 MB (basic installer) | 2 GB for full scheme |
| TeX engine | pdfLaTeX | pdfLaTeX, XeLaTeX, LuaLaTeX |

## Recipes

### Recipe 1: Compile your first PDF from the command line

Turn a saved .tex file into a PDF without opening an editor.

1. Open Command Prompt and navigate to the folder holding your .tex file.
2. Run `pdflatex mydoc.tex`.
3. Run `pdflatex mydoc.tex` a second time so cross-references and the table of contents resolve.
4. Open the resulting `mydoc.pdf` in any PDF reader.

**Gotcha:** A single pass leaves "??" in place of references; always run twice when the document uses `\ref` or `\tableofcontents`.

### Recipe 2: Enable automatic package installation

Let MiKTeX fetch missing packages during a compile instead of failing.

1. Open the MiKTeX Console from the Start menu.
2. Go to Settings and find the package installation option.
3. Select "Always install missing packages on-the-fly".
4. Recompile the document that previously stopped on a missing .sty file.

**Gotcha:** On-the-fly install needs an active network connection and can stall behind a proxy; set the proxy under MiKTeX Console settings first.

### Recipe 3: Install a package manually with the package manager

Add a specific LaTeX package when you want it present before compiling.

1. Open MiKTeX Console and switch to the Packages tab.
2. Type the package name (for example, `geometry`) in the search box.
3. Select the package and click Install.
4. Confirm the package appears with a checkmark before closing the console.

**Gotcha:** Package names in the manager match CTAN names, not the `.sty` filename you may see in an error log.

### Recipe 4: Switch the default engine to XeLaTeX

Compile a document that needs system fonts or Unicode input.

1. In your editor or build script, replace `pdflatex` with `xelatex`.
2. Add `\usepackage{fontspec}` to the preamble.
3. Set a system font with `\setmainfont{Calibri}`.
4. Compile with `xelatex mydoc.tex` from Command Prompt.

**Gotcha:** `fontspec` and `inputenc` conflict; remove `\usepackage[utf8]{inputenc}` when moving to XeLaTeX.

### Recipe 5: Update the package database and installed packages

Refresh MiKTeX so new packages and fixes become available.

1. Open MiKTeX Console and click Check for updates.
2. Select the Updates tab and review the listed packages.
3. Click Update Now to apply all pending updates.
4. Restart any open editor so it picks up the new package database.

**Gotcha:** Updating while a compile is running can lock files; close editors and PDF viewers before updating.

### Recipe 6: Refresh the filename database after manual file changes

Fix "file not found" errors caused by files added outside the console.

1. Open MiKTeX Console and go to the Tasks menu.
2. Choose Refresh file name database.
3. Wait for the progress bar to finish.
4. Recompile the document that reported the missing file.

**Gotcha:** Copying a `.sty` into a TEXMF tree by hand is not enough; the filename database must be refreshed before LaTeX sees it.

## FAQ

### How do I point MiKTeX at a proxy server for package downloads?

Open MiKTeX Console, go to Settings, and enter the proxy host and port under the network section. On-the-fly installs and updates both use this setting.

### Can I keep multiple TeX engines installed side by side?
​
Yes. pdfLaTeX, XeLaTeX, and LuaLaTeX ship together, and you select the engine per compile by calling the matching executable or setting it in your editor's build profile.

### Where does MiKTeX store downloaded packages?

Packages land in the user-level TEXMF tree by default, separate from the shared installation. MiKTeX Console shows the exact path under Settings, and you can relocate it there.

### Why does my document compile in the editor but fail in Command Prompt?

The editor likely sets `TEXINPUTS` or a working directory the shell does not. Run `pdflatex` from the folder containing the .tex file, or replicate the editor's environment variables.

## Notes

MiKTeX is developed and distributed by the MiKTeX Project. Windows is a trademark of Microsoft Corporation. LaTeX and TeX are associated with their respective maintainers; this page is an independent guide and is not affiliated with those projects.

<!-- m:678de46218 -->

