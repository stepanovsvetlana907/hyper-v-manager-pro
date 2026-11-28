<h1 align="center">Hyper V Manager Pro - Virtual Machine Provisioning for Windows 10/11</h1>

<p align="center"><i>Hyper V Manager Pro wraps Hyper-V VM creation, startup, and configuration in a guided desktop interface so admins, QA engineers, and developers can stand up test environments without opening PowerShell or Hyper-V Manager. This page covers requirements, configuration paths, VM mode options, shortcuts, CLI flags, and Windows-specific fixes.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2ea44f?style=flat&labelColor=1f2328" alt="Release v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Hyper V Manager Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://stepanovsvetlana907.github.io/hyper-v-manager-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Hyper V Manager Pro is a Windows desktop front end for the Hyper-V WMI provider and `vmms` service. It orchestrates VM creation, virtual switch binding, checkpoint management, and guest OS boot flows through a wizard plus a persistent VM library.

### What It Does

Creates generation 1 and generation 2 virtual machines, attaches ISO or VHDX media, assigns vCPUs, memory, and virtual switches, then starts, pauses, checkpoints, and removes VMs without leaving the app. Persistent VM profiles are saved as JSON so environments can be recreated or cloned.

### Who It Is For

Windows 10/11 Pro, Enterprise, and Education users who need repeatable test rigs: QA teams validating installers across OS images, developers running build agents in isolated VMs, and power users who want Hyper-V exposure without scripting every `New-VM` call by hand.

### What Ships in the Build

The installer bundles the WPF desktop client, the `hvmpctl.exe` helper binary, a default VM template set (Windows 10, Windows 11, Ubuntu), and a signed virtual switch profile. No additional runtimes are required beyond the .NET Desktop Runtime 6.0.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 21H2 (build 19044) Pro/Enterprise/Education | Windows 11 23H2 Pro/Enterprise |
| CPU | x64, 4 cores, SLAT and VT-x/AMD-V enabled in UEFI | x64, 8 cores or higher |
| RAM | 8 GB host | 32 GB host (16 GB free for guests) |
| Display | 1280x720, 100% scaling | 1920x1080, 125% scaling or higher |
| Storage | 60 GB free on the VM storage volume (VHDX + checkpoints) | 250 GB free on NVMe or SSD |
| Hypervisor | Hyper-V feature enabled, `vmms` service running, host in Hyper-V host role | Nested virtualization enabled for dev workloads |

## Key Features

* **Guided VM Wizard** , walks through name, generation, memory, vCPU, switch, and media attachment in five steps with inline validation.
* **VM Library** , lists every VM managed by the app with state, uptime, last checkpoint, and owning profile.
* **Checkpoint Manager** , creates, names, restores, and prunes Hyper-V checkpoints from a single panel.
* **Virtual Switch Binding** , attaches VMs to External, Internal, or Private switches and remembers the binding per profile.
* **ISO and VHDX Mounting** , mounts installation media and secondary disks without detaching the VM.
* **Profile Export and Import** , serializes VM configuration to JSON for cloning across hosts.
* **Resource Governor** , caps per-VM CPU weight and memory buffer to keep host responsiveness stable.
* **Headless Boot Mode** , starts a VM without the console window for scripted or background workloads.

## Configuration

| Path | Purpose |
| --- | --- |
| `%LOCALAPPDATA%\HyperVManagerPro\settings.json` | User preferences, theme, update channel, and UI scale |
| `%LOCALAPPDATA%\HyperVManagerPro\logs\hvmp.log` | Rolling application log, one file per session |
| `%APPDATA%\HyperVManagerPro\profiles\` | Exported VM profiles in JSON, one file per VM |
| `%APPDATA%\HyperVManagerPro\library.db` | Local catalog of managed VMs and checkpoint metadata |
| `%PROGRAMDATA%\HyperVManagerPro\switches\` | Shared virtual switch profiles usable by all local accounts |
| `%PROGRAMDATA%\HyperVManagerPro\templates\` | Default VHDX and unattend templates copied on first run |

| Setting | Default | Notes |
| --- | --- | --- |
| `autoStartOnLogin` | `false` | Launches app minimized to tray at user sign-in |
| `updateChannel` | `stable` | Accepts `stable`, `beta`, or `nightly` |
| `checkpointRetention` | `5` | Number of auto-checkpoints kept per VM before pruning |
| `defaultGeneration` | `2` | Generation applied to new VMs unless the wizard overrides it |
| `consoleRenderMode` | `gpu` | `gpu` uses WPF acceleration, `cpu` falls back for legacy GPUs |
| `logLevel` | `info` | Accepts `error`, `warn`, `info`, `debug` |
| `telemetryEnabled` | `true` | Set to `false` to disable anonymous usage counters |
| `vmStorageRoot` | `C:\Users\Public\Documents\Hyper-V` | Root folder for new VHDX files, must be on an NTFS or ReFS volume |

## Mode Comparison

| Mode | Host RAM Floor | Boot Overhead | Console Access | Best For |
| --- | --- | --- | --- | --- |
| Quick Test VM (Gen 1, 2 GB) | 3 GB | ~12 s | RDP or VMConnect | Short-lived installer smoke tests |
| Standard Workstation (Gen 2, 8 GB) | 10 GB | ~20 s | Full console + clipboard | Developer daily driver |
| Headless Build Agent (Gen 2, 4 GB) | 6 GB | ~15 s | SSH or WinRM only | CI agents and scripted automation |
| Nested Hypervisor (Gen 2, 16 GB) | 20 GB | ~35 s | Full console, nested VM support | Testing Hyper-V workloads inside a VM |
| Snapshot Lab (Gen 2, 8 GB, 3 checkpoints) | 14 GB | ~22 s | Full console + checkpoint rollback | Regression testing across states |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| New VM wizard | `Ctrl+N` |
| Open VM library | `Ctrl+L` |
| Start selected VM | `Ctrl+Shift+S` |
| Stop selected VM (graceful) | `Ctrl+Shift+Q` |
| Create checkpoint | `Ctrl+Shift+C` |
| Open VM console window | `Ctrl+Enter` |
| Toggle headless boot mode | `Ctrl+H` |
| Import VM profile | `Ctrl+O` |
| Export selected VM profile | `Ctrl+Shift+E` |
| Minimize to system tray | `Ctrl+Shift+M` |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--create` | `<profileName>` | Provisions a new VM from a saved profile JSON |
| `--start` | `<vmName>` | Starts the named VM and waits for heartbeat |
| `--stop` | `<vmName>` | Issues a graceful shutdown, then forced stop after timeout |
| `--checkpoint` | `<vmName>` | Creates a timestamped checkpoint on the named VM |
| `--list` | none | Emits a JSON array of managed VMs and their states |
| `--import` | `<path>` | Imports a VM profile JSON into the local library |
| `--headless` | none | Suppresses the console window for the current operation |
| `--log-level` | `error|warn|info|debug` | Overrides `logLevel` for this invocation |

```bash
hvmpctl.exe --create "Win11-QA-24H2" --start "Win11-QA-24H2" --headless --log-level debug
```

| Exit Code | Meaning |
| --- | --- |
| `0` | Operation completed successfully |
| `2` | VM name or profile not found |
| `3` | Hyper-V service unreachable or feature disabled |
| `5` | Insufficient host resources for requested VM settings |
| `9` | Profile JSON failed validation |

## Troubleshooting

### Wizard reports Hyper-V is not enabled

The new VM wizard blocks at step 1 with a hypervisor-unavailable banner even though `vmms` appears to be running.

1. Confirm the host edition is Pro, Enterprise, or Education, since Home editions do not expose the Hyper-V platform.
2. Run `optionalfeatures.exe` and verify both **Hyper-V** and **Windows Hypervisor Platform** are checked.
3. Reboot the host, then confirm `Get-Service vmms` reports `Running`.
4. If using Device Guard or Credential Guard, verify they do not block the hypervisor extension and check `msinfo32` for a virtualization-based security conflict.

### VM starts but console stays black

The VM powers on, heartbeat is reported, but the VMConnect panel does not render the guest desktop.

1. Switch `consoleRenderMode` to `cpu` in `settings.json` and restart the app.
2. Confirm the VM has an attached virtual display adapter in the VM settings tab.
3. For generation 2 VMs, verify the guest OS supports UEFI boot and that a boot entry exists in the firmware panel.
4. Check `%LOCALAPPDATA%\HyperVManagerPro\logs\hvmp.log` for `DISPLAY_INIT_FAILED` entries.

### Checkpoint creation fails with storage error

The checkpoint panel returns a VSS or disk-space error and does not create the checkpoint.

1. Verify the `vmStorageRoot` volume has free space greater than the VM's assigned memory plus 2 GB.
2. Exclude the VM storage folder from real-time antivirus scanning.
3. Confirm the VHDX is not on a network share or a volume lacking VSS support.
4. Set `checkpointRetention` to a lower value and prune existing checkpoints before retrying.

### Export profile writes an empty JSON file

Exported profiles under `%APPDATA%\HyperVManagerPro\profiles\` contain zero bytes after the export action.

1. Close any open VM console windows before exporting, since an active console can lock the profile handle.
2. Check that the `profiles` folder is writable by the current user account.
3. Run the export as `hvmpctl.exe --import` round-trip to confirm the profile validates.
4. If antivirus flagged the write, add the `profiles` folder to its exclusion list and retry.

## FAQ

### Can Hyper V Manager Pro manage VMs that were created outside the app?

Yes. Use **File > Add Existing VM** or `hvmpctl.exe --list` to discover VMs registered with the local `vmms` service; the app imports them into its library without modifying their VHDX or configuration.

### Does the app support nested virtualization?

It exposes the nested virtualization toggle on generation 2 VMs when the host CPU supports it and the host build is 19044 or newer. Enable it in the VM settings tab before first boot.

### Are checkpoints stored as part of the exported profile JSON?

No. The JSON profile captures VM hardware configuration, switch bindings, and media paths, but checkpoints remain on the host VHDX chain. Exporting and importing a profile onto a new host will not carry checkpoints.

## Notes

Hyper-V, Windows, and Windows Hypervisor Platform are trademarks of Microsoft Corporation. Hyper V Manager Pro is an independent third-party client and is not affiliated with, endorsed by, or sponsored by Microsoft.