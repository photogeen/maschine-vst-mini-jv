# MINI-JV for Maschine+

**JV-880 emulator** · CreativeCave · v0.3.1 · Linux x86-64 VST3

Browse patches by touch, shape four tones and edit filters, envelopes and LFOs across both displays.

[All instruments](https://github.com/photogeen/creativecave-plugins) · [Download with source](https://github.com/photogeen/maschine-vst-mini-jv/archive/refs/heads/main.zip) · [Original by sd88me](https://github.com/sd88me/mpc-vst-jv880) · [Licence](LICENSE)

## Screens

![MINI-JV on both Maschine+ displays](screens/preview-1.png)

<details>
<summary>Explore the other panel views</summary>

**MACRO**

![MINI-JV MACRO](screens/preview-2.png)

**EFFECTS**

![MINI-JV EFFECTS](screens/preview-4.png)

**TONE 1 · WAVE**

![MINI-JV TONE 1 · WAVE](screens/preview-6.png)

**Bank selector**

![MINI-JV Bank selector](screens/preview-bank.png)

**Patch selector**

![MINI-JV Patch selector](screens/preview-patch.png)

**Plug-in browser**

![MINI-JV browser](screens/overview.png)

</details>

These are rendered views of the Maschine+ port. The host draws the top button row and live value text.

**Non-commercial use only.** The emulator requires your own JV-880 firmware, wave ROMs and NVRAM. No ROMs or extracted patch catalogue are distributed.

## ROMs and banks

Use firmware **v1.0.0**. The emulator can crash with v1.0.1. Give the installer a directory containing these exact filenames.

| File | Bytes |
| --- | ---: |
| `jv880_rom1.bin` | 32,768 |
| `jv880_rom2.bin` | 262,144 |
| `jv880_waverom1.bin` | 2,097,152 |
| `jv880_waverom2.bin` | 2,097,152 |
| `jv880_nvram.bin` | 32,768 |

The base set supplies Preset A, Preset B and Internal. Stay in those three banks when using the base set. Other bank slots remain visible and are marked unavailable in the patch list. For full expansion support, add all 19 cards named like `SR-JV80-01 Pop - CS 0x3F1CF705.bin` plus `rd500_expansion.bin` and `rd500_patches.bin`. The current importer accepts either the five base files or the complete set. It builds the private index and panel labels locally. Keep the generated folder private.

## Playing and editing

Touch encoder 1 or 2 on PLAY to open the bank or patch list. Turn to scroll. SHIFT doubles the travel. A bank change selects its first patch. Use MACRO for quick edits, then press COMMON repeatedly to reach effects and controller settings.

Buttons 5–8 select Tones 1–4. Press a tone button again to cycle through Wave, Filter, Pitch Env, Filter Env, Amp Env, LFO 1 and LFO 2. The four tones share seven host pages. The VST3 exposes 97 parameters including EDIT TONE at ID 96. This keeps all 33 panel views accessible within the host page limit. Automation from earlier builds with separate tone IDs may need remapping.

## MIDI and troubleshooting

Pitch bend, modulation and sustain use VST3 MIDI mapping. Without a valid ROM set and `catalog.tsv` the output is silent. Check the message on PLAY and rerun the installer. Back up the entire `Native Instruments/MINI-JV` folder before replacing a previous installation.

## Install

Tested target **NativeOS 2.4.0 · Maschine 3.7.3 · standalone Maschine+**. Save your project and back up your SD card first.

1. Download this repository and the [CreativeCave installer](https://github.com/photogeen/creativecave-plugins/archive/refs/heads/main.zip). Unzip side by side and remove the `-main` suffix from both folder names.
2. On Maschine+, open **Settings → System → Advanced → Custom Resources → EXPORT**. Use the resulting Built-in folder on your computer. Run the following in the parent directory with Python 3.10 or later.

```sh
python3 creativecave-plugins/install.py "/path/to/Built-in/3.7.3" SD-ready maschine-vst-mini-jv --roms "/path/to/your/roms"
```

3. Merge the contents of `SD-ready` into the SD card root. Preserve existing files. If you have other overlays or CreativeCave instruments, follow the [combined installation guide](https://github.com/photogeen/creativecave-plugins#installation) before copying.
4. Enable **Custom VSTs → RESCAN** and **Custom Resources → RELOAD**. In the first Sound slot select **Instrument → VST3 → CreativeCave → MINI-JV**. Press button 4 for **PANEL** and button 1 for **BACK**. Turn the encoder below a control to change it.

## Build from source

The Linux bundle in [SD/Native Instruments/VST](SD/Native%20Instruments/VST) ships with its source. Use Rust 1.100.1, the `x86_64-unknown-linux-gnu` target, Zig 0.14.1 and Python 3. The Rust dependencies are vendored. From this directory run

```sh
rustup target add x86_64-unknown-linux-gnu
chmod +x zigcc
sh build.sh
```

The build writes the bundle under `SD`. The installer verifies the original bundle and panel PNGs against `SHA256SUMS`. For a modified build, review the changes and update the corresponding hashes before packaging. The test host in [examples](examples) loads the Linux module directly. The shared [panel code](https://github.com/photogeen/creativecave-plugins/tree/main/panel) uses your local NI export.

## Licence and credits

**[Original MAME licence • non-commercial only](LICENSE)**. CreativeCave adapted the VST3 wrapper, parameter layout, state handling and panel for Maschine+ on 17 December 2026.

Thank you to **[sd88me](https://github.com/sd88me/mpc-vst-jv880/tree/25f7527c675198a5d9635fd021b64017c062fdb9)** for the original port and for publishing the sources. Thank you to [nukeykt](https://github.com/nukeykt/Nuked-SC55) for the emulator core, [giulioz](https://github.com/giulioz/mini-jv880) for the JV adaptation and [Charles Vestal](https://github.com/charlesvestal/schwung-jv880) for the Schwung port. The [DSP notes](upstream/VENDORED.md) document the lineage. The Maschine port changes the live rendering wait behaviour and adds a local bank index. Emulator copyright © 2021, 2024 nukeykt. See [libresample BSD terms](upstream/dsp/resample/LICENSE-BSD.txt), [Schwung API notice](upstream/dsp/plugin_api_v1.h) and the original licence below. Do not sell the software or use it in a commercial product or activity. Redistribute modified versions with complete source and notices.

The VST3 wrapper builds on [vst3-rs](https://github.com/coupler-rs/vst3-rs) and its gain example. See [VST3-RS-LICENSE](VST3-RS-LICENSE), [vendored licences](vendor), [runtime notices](licenses) and the [NI Lab panel licence](https://github.com/photogeen/creativecave-plugins/blob/main/panel/LICENSE.txt). The browser instrument illustration is AI-generated. Product names belong to their respective owners. This independent community port has no manufacturer affiliation.
