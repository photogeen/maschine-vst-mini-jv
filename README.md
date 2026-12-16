# MINI-JV for Maschine+

**A Roland JV-880 rack synthesizer running inside standalone Maschine+.** CreativeCave adapted [sd88me’s MINI-JV for MPC and Force](https://github.com/sd88me/mpc-vst-jv880) to Linux VST3, with a touch-sensitive patch browser and dedicated buttons for all four tones.

The emulator runs the JV-880 firmware against your own wave ROMs. Its H8/300 processor and PCM engine come from the work of [nukeykt](https://github.com/nukeykt/Nuked-SC55), [giulioz](https://github.com/giulioz/mini-jv880) and [Charles Vestal](https://github.com/charlesvestal/schwung-jv880). Each patch can layer four tones with independent wave selection, pitch, filtering, envelopes and modulation. Chorus and reverb bring the layers together.

On Maschine+, touch the first two encoders to browse banks and patches on the green LCD. Once a sound is loaded, use the four tone switches on PLAY to hear each layer, then jump straight to its edit pages.

> **Requires your own JV-880 v1.0.0 ROMs.** The instrument is silent without them. [See the required files](#roms-and-banks). Non-commercial use only.

CreativeCave v0.3.1 · NativeOS 2.4 · Maschine 3.7.3 · Linux x86-64 VST3

[All instruments](https://github.com/photogeen/creativecave-plugins) · [Download with source](https://github.com/photogeen/maschine-vst-mini-jv/archive/refs/heads/main.zip) · [Licence](LICENSE)

## Screens

![MINI-JV on both Maschine+ displays](screens/preview-1.png)

<details>
<summary>Explore the other panel views</summary>

**MACRO**

![MINI-JV MACRO](screens/preview-2.png)

**EFFECTS**

![MINI-JV EFFECTS](screens/preview-4.png)

**Bank selector**

![MINI-JV Bank selector](screens/preview-bank.png)

**Plug-in browser**

![MINI-JV browser](screens/overview.png)

</details>

Rendered from the Maschine+ panel artwork. The host adds the top button row and live value text.

## From the patch list to a single tone

![MINI-JV patch list with the current selection highlighted](screens/preview-patch.png)

Touch encoder 1 on **PLAY** to open the bank list. Turn it to change banks, then touch encoder 2 and turn it to move through patches. The selected row stays in the middle as the list scrolls. Hold **SHIFT** for finer selection. Changing the bank loads its first patch.

The three base banks hold **192 slots**. With the full set of 19 SR-JV80 cards and RD-500 data, the browser indexes **4,325 slots across 23 banks**, including empty locations. The installer reads the names from your files on your computer.

| Button | Page | What you can edit |
| --- | --- | --- |
| 2 | PLAY | Bank, patch, level, pan and four tone switches |
| 3 | MACRO | Cutoff, resonance, filter envelope depth, LFO depth and ADSR |
| 4 | COMMON → EFFECTS → CONTROL | Key assignment, legato, portamento, bend ranges, reverb, chorus and performance controls |
| 5–8 | TONE 1–4 | Press a button to select its tone. Press it again to cycle through that tone’s seven pages. |

For a velocity split, enable two tones on PLAY and mute the other two. Press button 5 to select Tone 1, then advance to FILTER and lower **VEL HIGH** to 80. On Tone 2, set **VEL LOW** to 81. Play the pads softly and then firmly to hear the switch.

![MINI-JV wave selection, tuning, level and pan for Tone 1](screens/preview-6.png)

## How the 33 views fit on Maschine+

Each tone has **Wave, Filter, Pitch Env, Filter Env, Amp Env, LFO 1 and LFO 2**. The four tone buttons select which layer the seven host pages address. Together with the five shared views this gives access to all 33 panel views within the host page limit.

The VST3 exposes 97 parameters. **EDIT TONE** uses ID 96. When opening a project from a previous build with separate tone IDs, work on a copy and check any recorded tone automation.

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
