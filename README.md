<div align="center">
  <img src="assets/logo.png" alt="Dokter Task Manager logo" width="120" />
  <h1>Dokter Task Manager</h1>
  <p><strong>A lightweight, native alternative to Windows Task Manager.</strong></p>
  <p>Made in Rust. Built for Windows. Designed to use fewer resources.</p>
  <p>
    <img src="https://img.shields.io/badge/Version-0.6.13-8b5cf6" alt="Version 0.6.13" />
    <img src="https://img.shields.io/badge/Made%20in-Rust-f97316?logo=rust" alt="Made in Rust" />
    <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 and 11" />
    <img src="https://img.shields.io/badge/Architecture-x64-6366f1" alt="x64" />
    <img src="https://img.shields.io/badge/Status-Experimental-f59e0b" alt="Experimental" />
  </p>
</div>

## Overview

Dokter Task Manager is a Windows-native system monitoring and process management application written in Rust. It combines a custom dark purple and orange interface with direct Windows API access, aiming to make everyday system management fast, responsive and resource-efficient.

The native version uses Win32 controls and GDI rendering instead of a browser-based interface or the previous egui/eframe rendering stack. It can run independently or optionally replace the default Task Manager launch experience.

## Memory usage comparison

In the following user-provided screenshot, Dokter Task Manager reports **10.6 MB** of memory usage compared with **77.8 MB** for Windows Task Manager (`Taskmgr`).

<div align="center">
  <img src="assets/memory-comparison.webp" alt="Taskmgr: 0.1% CPU and 77.8 MB displayed RAM; Dokter Task Manager: 0.0% CPU and 10.6 MB displayed RAM" width="933" />
</div>

| Application | Displayed RAM | Displayed CPU |
| :--- | ---: | ---: |
| Windows Task Manager | 77.8 MB | 0.1% |
| **Dokter Task Manager** | **10.6 MB** | **0.0%** |

**Approximately 86% less displayed memory usage in this snapshot** — a difference of 67.2 MB.

> This is a single observed comparison, not a controlled benchmark. The screenshot does not show the selected memory metric, test hardware, sampling interval or workload. CPU values are rounded, and 0.0% does not mean zero CPU activity. Actual results vary. The development target of 5–15 MB is a goal, not a guarantee.

## Features

| Section | Capabilities |
| :--- | :--- |
| Processes | Search by name, window title or PID; sort common columns; inspect CPU and RAM; terminate processes or process trees. |
| Performance | Monitor CPU, GPU, RAM, storage and network activity, with live graphs and hardware specifications. |
| App history | Track CPU time, peak working set and last-seen time during the current Dokter session. |
| Startup apps | Inspect startup entries, commands and locations; toggle supported entries. |
| Users | Inspect Windows sessions and their process, CPU and memory usage; manage supported session actions. |
| Details | Inspect PID, threads, handles, priority, CPU time, working set, private working set and private bytes. |
| Services | View Windows services and start, stop or restart them where permissions allow. |

Additional features:

- Custom dark interface with purple and orange accents and native Windows icons.
- Switch between private working set and total working set in the process view.
- Change process priority, open executable locations and set basic CPU affinity.
- Pause live updates, manually refresh and launch a new task through a file picker.
- Optional integration with **Ctrl + Shift + Esc**, with a restoration script for Windows Task Manager.

## Designed for efficiency

The native architecture is designed to minimize unnecessary allocations, rendering overhead and background activity:

- Native **Win32 / GDI** interface and virtual ListView (`LVS_OWNERDATA`).
- Reusable process-sampling buffers and process-row storage.
- Shared Windows system icon lists rather than individual image textures.
- Stack-based UTF-16 formatting for list rendering.
- Direct Windows APIs for CPU and memory sampling, with PDH performance counters for GPU, disk and network data.
- DXGI for GPU identification, WMI for hardware inventory and SCM for Windows services.
- Background sampling with only the latest snapshot retained.
- Adaptive refresh intervals: **1.5 s** in the foreground, **5 s** in the background and **10 s** when minimized.

## Getting started

### Requirements

- Windows 10 or Windows 11, 64-bit (x64).
- [Rustup](https://rustup.rs/) with the stable MSVC toolchain.
- [Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with **Desktop development with C++** and a Windows SDK.

### Build and run

1. Download or clone this repository and open its root directory.
2. Double-click `Start_Dokter_RUST_TEST.bat`.
3. The script installs the required Rust target, builds the release executable and starts `Dokter Task manager.exe`.

The first build downloads dependencies from crates.io.

Alternatively, run the following commands in PowerShell from the repository root:

```powershell
rustup target add x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
& .\target\x86_64-pc-windows-msvc\release\dokter-task-manager.exe
```

Run the backend tests with:

```powershell
cargo test --target x86_64-pc-windows-msvc
```

A Windows GitHub Actions workflow is included to check, test and build the application and upload the resulting executable as a workflow artifact.

## Use Dokter as the default Task Manager (optional)

Dokter can be used without changing Windows settings. If you want it to open when pressing **Ctrl + Shift + Esc**:

1. Build the application with `Start_Dokter_RUST_TEST.bat` and close Dokter.
2. Run `Brug_Dokter_som_Jobliste.bat` as administrator.
3. Enter `YES` when prompted.
4. Close any existing Task Manager windows and press **Ctrl + Shift + Esc**.

The integration redirects `taskmgr.exe` through the Windows registry for all users on the computer. It does not replace Windows system files, and the script refuses to overwrite an existing third-party redirect.

To restore the original Windows Task Manager, run `Gendan_Windows_Jobliste.bat` as administrator. Restore the original redirect **before** deleting the installed Dokter files. The restore script removes Dokter's redirect but retains its installed files.

## Development status

**Version 0.6.13 — experimental native build.**

The project is under development. The source notes do not document a full Windows runtime test for this release. The v0.6.13 update addresses reinstalling the optional Task Manager integration after restoring the original Windows Task Manager.

Current limitations include:

- The interface currently uses Danish labels.
- CPU affinity is limited to all supported CPUs or CPU 0; new-task creation uses a file picker without custom arguments.
- Sorting is fully implemented only for common process columns; some visual details from the previous UI are not ported.
- Hardware counters depend on Windows and driver support; some readings may be unavailable or need a warm-up period.
- Some CPU measurements have processor-group limitations. Administrator privileges may be needed for certain actions.

## Feedback and contributions

Bug reports, performance measurements and feature suggestions are welcome through GitHub Issues. For a useful bug report, include the Dokter version, Windows version, a description of the problem and steps to reproduce it. For performance comparisons, include the selected memory metric, hardware and sampling conditions.

---

<div align="center">
  <strong>Dokter Task Manager</strong><br />
  Made in Rust · Windows Native
</div>
