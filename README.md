<h1 align="center">Macrium Reflect X - Disk Imaging and Bare-Metal Recovery for Windows 10/11</h1>

<p align="center"><i>Macrium Reflect X writes whole-disk and partition images to compressed archive files, clones drives to new SSDs, and restores a bootable system after hardware failure or ransomware encryption. This page documents requirements, configuration paths, imaging formats, shortcuts, and CLI flags for admins and power users deploying Reflect X on Windows 10/11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-23a5d5?style=flat" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Macrium Reflect X on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://querylabsflux.github.io/macrium-reflect-x/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#format-comparison">Format Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Macrium Reflect X is a Windows block-level backup and clone utility. It captures NTFS, FAT32, ReFS, and ext2/3/4 volumes into the `.mrimg` container, supports incremental and differential chains via CBT (Change Block Tracking), and boots a WinPE recovery environment for full-system restoration.

### What It Does

Reflect X reads sectors below the filesystem, writes them into a compressed image set, and verifies each backup with SHA-256 manifests. Restore operations can replay an entire disk to bare metal or mount an image as a read-only drive letter for file-level extraction.

### Who It Is For

IT administrators maintaining workstation fleets, power users migrating from HDD to NVMe, and anyone who needs a scheduled image before a Windows feature upgrade. The CLI surface targets scripted, unattended backup jobs on servers and lab machines.

### What Ships in the Build

The installer bundles the Reflect X GUI, the `reflect.exe` scheduler engine, a WinPE 11 rescue media builder, `mrcbt.sys` for change tracking, and the `mrimgctl` verification helper. Rescue media is generated separately either to ISO or to a USB device.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 1809 x64 | Windows 11 23H2 x64 |
| CPU | 1.0 GHz dual-core | 4-core with SSE4.2 |
| RAM | 2 GB | 8 GB for concurrent imaging |
| Display | 1024x768 | 1920x1080 |
| Storage | 1.5 GB install, target equal to source disk | Separate SSD for image repository |
| VSS | Windows VSS enabled | Dedicated shadow storage, 10% of volume |

## Key Features

* **Full and Incremental Imaging** , writes whole-disk or per-partition archives into `.mrimg` files with optional AES-256 encryption.
* **Change Block Tracking** , tracks modified sectors through `mrcbt.sys` so differential and incremental backups skip unchanged data.
* **Direct Disk Clone** , copies a live disk to a new SSD or NVMe target without producing an intermediate image file.
* **Rescue Media Builder** , generates WinPE 11 bootable USB or ISO for bare-metal restore when Windows will not start.
* **Image Mount** , maps an `.mrimg` archive to a read-only volume inside Explorer for selective file recovery.
* **Scheduled Task Engine** , registers imaging jobs with Windows Task Scheduler through `reflect.exe` with retention rules.
* **Ransomware Rollback** , restores from an unmodified image chain when files are encrypted by attached malicious processes.
* **Verification Pass** , re-reads every block after write and compares against the stored SHA-256 manifest.

## Configuration

| Path | Purpose |
|------|---------|
| `%PROGRAMDATA%\Macrium\Reflect\Reflect.cfg` | Master application configuration, schedule list, and default profile |
| `%PROGRAMDATA%\Macrium\Reflect\vss.log` | Volume Shadow Copy service handshake and writer status |
| `%PROGRAMDATA%\Macrium\Reflect\Logs\` | Per-run backup, restore, and verify logs |
| `%LOCALAPPDATA%\Macrium\Reflect\Layouts\` | Saved GUI layouts and column presets |
| `%APPDATA%\Macrium\Reflect\Scripts\` | User PowerShell and batch wrappers invoked by scheduled tasks |
| `%PROGRAMDATA%\Macrium\Reflect\Defaults\` | Default backup definition templates and retention policies |

| Setting | Default | Notes |
|---------|---------|-------|
| Compression level | Medium | Toggle Low, Medium, High in task definition; High adds CPU cost |
| Encryption | Off | Enable AES-256 and set passphrase per definition |
| Verification | Off | Turn on for critical images, adds one full read pass after write |
| Retention (full backups) | 2 | Set in Retention Rules per definition; keep at least 1 offsite |
| CBT enabled | On | Required for incremental and differential chains |
| Update check | Weekly | Adjustable in Settings, About, or disable for air-gapped hosts |
| Sleep on completion | Never | Per-task power option; useful for overnight jobs |

## Format Comparison

| Output | Container | Compression | Relative Throughput | When to Pick |
|--------|-----------|-------------|---------------------|--------------|
| `.mrimg` incremental chain | Proprietary image | Medium (default) | ~1.4 GB/min on NVMe | Routine scheduled backups |
| `.mrimg` differential | Proprietary image | Medium | ~1.2 GB/min | Weekly full with daily diffs |
| `.mrimg` encrypted | Proprietary image | AES-256 on top | ~0.9 GB/min | Offsite or removable media |
| Direct clone | None (raw copy) | N/A | ~2.5 GB/min NVMe to NVMe | SSD migration or staff turnover |
| WinPE restore playback | Reads `.mrimg` | N/A | ~1.1 GB/min | Bare-metal recovers |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| New backup definition | `Ctrl+N` |
| Run selected definition now | `F5` |
| Refresh backup history | `F5` (in History tab) |
| Open Reflect settings | `Ctrl+,` |
| Toggle tree pane | `Ctrl+T` |
| Copy selected log line | `Ctrl+C` |
| Mount selected image | `Ctrl+M` |
| Verify selected image | `Ctrl+V` |
| Open rescue media builder | `Ctrl+R` |
| Exit application | `Alt+F4` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `-e` | `-e` | Enable scripted (non-interactive) mode, suppress prompts |
| `-f` | `-f <file>` | Path to a `.mrxml` backup definition file |
| `-b` | `-b <letter>` | Source drive letter or volume identifier |
| `-y` | `-y` | Agree to all prompts, required for unattended runs |
| `-o` | `-o <path>` | Destination directory for produced image files |
| `-inc` | `-inc` | Execute an incremental instead of full |
| `-diff` | `-diff` | Execute a differential instead of full |
| `-verify` | `-verify` | Run block verification after write completes |

```bash
reflect.exe -e -y -f "D:\Defs\workstation.mrxml" -inc -verify
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | Job completed and verified |
| 1 | Job completed with non-fatal warning |
| 2 | Backup aborted, see `%PROGRAMDATA%\Macrium\Reflect\Logs` |
| 3 | Image written but verification failed |
| 4 | Configuration or definition file error |

## Troubleshooting

### VSS Writer Fails During Image Capture
The log reports a timed-out writer and the task aborts before the first block is copied.
1. Open an elevated prompt and run `vssadmin list writers` to identify the failed writer.
2. Restart the associated Windows service (typically SQL, Exchange, or the Hyper-V VMMS).
3. Confirm shadow storage with `vssadmin list shadowstorage` and resize if below 10% of volume.
4. Re-run the definition with `-e -y -verify` and inspect `vss.log`.

### Rescue Media Fails to Boot on New Hardware
The WinPE USB lands on a black screen or cannot bind the storage controller.
1. Rebuild media from Reflect with the "Inject drivers" option selected.
2. Add the storage and chipset INF files from the manufacturer driver package.
3. On UEFI systems, confirm the USB was written as GPT with a FAT32 partition.
4. Disable Secure Boot only for the duration of the recovery, then re-enable.

### Incremental Chain Broken After a Resize
CBT metadata is invalidated when a partition is resized outside Reflect, forcing a new full backup.
1. Open the definition and run a fresh full backup to start a new chain.
2. Delete or archive the orphaned incremental files from the repository.
3. Re-enable CBT from Settings if the toggle was cleared by the OS.
4. Confirm the next scheduled run picks up the new chain without error.

### Restore to Dissimilar Hardware Fails to Boot
A successful restore ends at a Windows recovery screen or INACCESSIBLE_BOOT_DEVICE.
1. Boot Reflect rescue media and re-run the restore with "Redeploy" enabled.
2. Allow the redeploy step to inject storage and chipset drivers from a driver folder.
3. After first boot, install the vendor chipset package and remove stale storage drivers.
4. If the volume is BitLocker protected, suspend protection before imaging next time.

## FAQ

### Does Reflect X support ReFS volumes as a backup source?
Yes. Reflect X images ReFS volumes and restores them at the block level. Mounting an ReFS image as a drive letter also works, though ReFS integrity streams are preserved only on restore, not on image mount.

### How does CBT interact with BitLocker?
CBT runs below the BitLocker driver, so images are captured as encrypted ciphertext. Restoring to new hardware requires the recovery key. Suspend BitLocker before a clone to a replacement SSD, then re-enable it after the first boot.

### Can scheduled tasks run without a logged-in user?
Yes, when the task is registered to run as SYSTEM or a service account with backup privileges. Reflect registers the task through Windows Task Scheduler, so the account needs "Log on as a batch job" and read access to the definition file.

## Notes

Macrium Reflect X and the `.mrimg` container are products and trademarks of Paramount Software UK Ltd. Windows, WinPE, BitLocker, and ReFS are trademarks of Microsoft Corporation. Version-specific behavior may differ by build.