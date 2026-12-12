<h1 align="center">St Link Utility - STM32/STM8 Programming Tool on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-e11d48?style=flat&labelColor=161b22" alt="Version v1.0"></p>

<p align="center"><i>St Link Utility - STM32 flashing, STM8 programmer, option bytes, ST-LINK firmware, device erase</i></p>

<p align="center"><img src="./assets/cover.png" alt="St Link Utility on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 PowerShell Setup Button</h2>

<p align="center">
  <a href="https://deploy-snow-ide44.github.io/st-link-utility/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About St Link Utility

St Link Utility is a Windows desktop programmer from STMicroelectronics for flashing, erasing, and configuring STM32 and STM8 microcontrollers through ST-LINK probes. It handles memory programming, option byte editing, and target inspection over SWD or SWIM.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 7 SP1 (32/64-bit) | Windows 10/11 64-bit |
| CPU | 1 GHz single core | Dual-core 2 GHz or faster |
| RAM | 1 GB | 4 GB |
| Network | Not required after install | Internet for ST-LINK firmware updates |
| Storage | 150 MB free | 500 MB free |
| Hardware | ST-LINK/V2 or V3 probe, USB 2.0 port | ST-LINK/V3 with USB 3.0 port |
​
## Recipes

### Recipe 1: Flash a hex file to an STM32 target

Program a compiled firmware image onto a connected STM32 device.

1. Connect the ST-LINK probe to the target board and the PC, then launch St Link Utility.
2. Confirm the target is detected by checking the device name and ID in the left panel.
3. Open **File > Open file** and select your `.hex`, `.bin`, or `.s19` image.
4. Click **Target > Program & Verify** and confirm the address range in the dialog.
5. Wait for the progress bar to finish and confirm the "Verification OK" message.

**Gotcha:** A `.bin` file has no embedded address, so set the start address manually in the download dialog or the image lands at the wrong offset.

### Recipe 2: Perform a full chip erase before reprogramming

Wipe all flash and option bytes so a fresh image programs cleanly.

1. With the target connected, open **Target > Erase Chip**.
2. Confirm the warning dialog, since this clears every flash sector.
3. Watch the status pane for the erase completion message.
4. Reconnect with **Target > Connect** if the debug link drops after erase.

**Gotcha:** Chip erase resets option bytes to defaults, which can lock out readout protection settings you configured earlier.

### Recipe 3: Enable readout protection on a finished product

Set RDP so firmware cannot be read back from a deployed board.

1. Connect the target and open **Target > Option Bytes**.
2. In the Option Bytes dialog, locate the **Read Out Protection** dropdown.
3. Select the desired protection level and click **Apply**.
4. Confirm the prompt and let the utility reset and reconnect the target.

**Gotcha:** Raising RDP on an STM32 triggers a mass erase first, so any code in flash is destroyed during the protection change.

### Recipe 4: Update the ST-LINK probe firmware

Bring the programmer dongle firmware to the latest version.

1. Attach only the ST-LINK probe to the PC, with no target board connected.
2. Open **ST-LINK > Firmware update**.
3. Read the current and available versions in the dialog, then click **Yes** to upgrade.
4. Leave the probe plugged in until the utility reports success.

**Gotcha:** Interrupting or unplugging during the firmware write can leave the probe unusable, requiring a recovery via the same dialog.

### Recipe 5: Read back device memory to check programmed data

Dump flash or RAM contents to verify what is actually on the chip.

1. Connect the target and open **Target > Connect**.
2. Choose **Device > Read** or the memory display tab.
3. Enter the start address and length for the read range.
4. Click **File > Save As** to export the dump to a `.hex` or `.bin` file.

**Gotcha:** With readout protection active, reads return zeros or fail outright, so verify RDP state before assuming a faulty image.

### Recipe 6: Program an STM8 device over SWIM

Flash an STM8 microcontroller using the SWIM interface.

1. Wire the ST-LINK SWIM, GND, and RESET lines to the STM8 target and connect USB.
2. Launch St Link Utility and confirm the STM8 part number appears in the device panel.
3. Open the firmware file with **File > Open file**.
4. Click **Target > Program & Verify** and confirm the memory range.
5. Check the status log for successful programming and verification.

**Gotcha:** The SWIM pin doubles as a GPIO, so a target that reconfigures it early in startup may need a reset held during connect.
​
## FAQ

### Can St Link Utility program both STM32 and STM8 parts?

Yes. STM32 devices use SWD or JTAG, while STM8 devices communicate over the SWIM interface; both are handled by the same utility with an ST-LINK probe.

### Does the utility support command-line scripting for batch flashing?

The graphical St Link Utility does not expose a scripting CLI. For automated or production flashing, ST provides the separate STM32CubeProgrammer command-line interface.

### Why does my target show "Cannot connect to target" despite correct wiring?

Check the reset line, target power, and SWD/SWIM pin mapping. Low-power modes or disabled debug pins in firmware can also block connection; use connect-under-reset where available.

### What option bytes can be edited inside St Link Utility?

The Option Bytes dialog exposes readout protection, write protection per sector, watchdog and reset behavior bits, and boot configuration, depending on the specific STM32 or STM8 part.

## Notes

St Link Utility is a product of STMicroelectronics. STM32, STM8, ST-LINK, and related marks belong to STMicroelectronics. Interface names and part numbers are used for identification only.

<!-- m:9353f28b21 -->
