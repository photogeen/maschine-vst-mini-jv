# MINI-JV for Maschine+

**A Roland JV-880 rack synthesizer running inside standalone Maschine+.** CreativeCave adapted [sd88me’s MINI-JV for MPC and Force](https://github.com/sd88me/mpc-vst-jv880) to Linux VST3, with a touch-sensitive patch browser and dedicated buttons for all four tones.

The emulator runs the JV-880 firmware against your own wave ROMs. Its H8/300 processor and PCM engine come from the work of [nukeykt](https://github.com/nukeykt/Nuked-SC55), [giulioz](https://github.com/giulioz/mini-jv880) and [Charles Vestal](https://github.com/charlesvestal/schwung-jv880). Each patch can layer four tones with independent wave selection, pitch, filtering, envelopes and modulation. Chorus and reverb bring the layers together.

On Maschine+, touch the first two encoders to browse banks and patches on the green LCD. Once a sound is loaded, use the four tone switches on PLAY to hear each layer, then jump straight to its edit pages.

> **Requires your own JV-880 v1.0.0 ROMs.** The instrument is silent without them. [See the required files](#roms-and-banks). Non-commercial use only.

CreativeCave v0.3.2 · NativeOS 2.4 · Maschine 3.7.3 · Linux x86-64 VST3

[All instruments](https://github.com/photogeen/creativecave-plugins) · [**Download SD ZIP**](https://github.com/photogeen/maschine-vst-mini-jv/releases/download/v0.3.2/MINI-JV-0.3.2-MaschinePlus.zip) · [Releases](https://github.com/photogeen/maschine-vst-mini-jv/releases) · [Licence](LICENSE)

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

The five base files give you **Preset A, Preset B and Internal**. Add any combination of SR-JV80 cards 01–19. The numbers can have gaps. RD-500 is independent and requires both `rd500_expansion.bin` and `rd500_patches.bin`.

| Example set | Banks in PANEL | Patch slots |
| --- | ---: | ---: |
| Five base files only | 3 | 192 |
| Base + 06 Dance | 4 | 447 |
| Base + 01 Pop, 03 Piano and 06 Dance | 6 | 703 |
| Base + 02, 04, 08, 11, 14 and 19 | 9 | 1,536 |
| Base + all 19 cards + RD-500 | 23 | 4,325 |

**Adding or removing cards** — Use the `Setup.html` from this release. Select the five base files and all cards you want to keep together. Each SR-JV80 file must be 8,388,608 bytes. Names like `SR-JV80-06.bin`, `SR-JV80-06_Dance.bin` and `SR-JV80-06 Dance - CS 0x3EC462E0.bin` work. Checksum suffixes are verified when present. Supply each card number only once.

Back up the previous `Native Instruments/MINI-JV/jv880-roms/roms` folder and move it off the card before copying a changed set. Merging different sets can leave old card files behind. Keep all generated data private. For a working CreativeCave panel, leave the export field empty when updating cards. To refresh just the list for an existing installation, select its `catalog.tsv` alone.

PANEL skips absent cards. The standard VST3 Bank parameter keeps 23 fixed positions for automation and marks missing cards **Not installed**. Version 0.3.2 stores the card number and patch position when saving a project. If that card is missing on recall, the instrument falls back to the first base sound. Save older projects with the original cards present before changing sets.

## MIDI and troubleshooting

Pitch bend, modulation and sustain use VST3 MIDI mapping. Without a valid ROM set and `catalog.tsv` the output is silent. Check the message on PLAY and rerun the installer. Back up the entire `Native Instruments/MINI-JV` folder before replacing a previous installation.

## Install

1. Download the **MaschinePlus.zip** asset from Releases and unzip it on your computer. Save your project and back up your SD card.
2. Merge the included **Native Instruments** folder into the SD card root. On macOS, use **Merge** or copy the contents into the matching folders. Never replace the entire existing folder.
3. On Maschine+, enable **Settings → System → Advanced → Custom VSTs → RESCAN**. In the first Sound slot choose **Instrument → VST3 → CreativeCave → MINI-JV**.

**MINI-JV requires your own [JV-880 v1.0.0 ROMs](https://github.com/photogeen/maschine-vst-mini-jv#roms-and-banks).** If your SD card already has the CreativeCave ROMs and index, keep them. Otherwise open `Setup.html` and select your five base files and any SR-JV80 cards you own (01–19). You can do this together with panel setup below. For standard controls alone, leave the export field empty. Save and unpack the generated ZIP and merge its **Native Instruments** folder onto the card.

### Interactive PANEL · once for all three instruments

If your current CreativeCave panel already works, skip this step. The VST3 works with standard Maschine controls without a resource export.

1. Choose **Custom Resources → EXPORT** and open the included `Setup.html` on your computer. It works offline in a current desktop browser. No terminal or Python is required.
2. Select the SD card’s `Native Instruments/Maschine Resources/Built-in/3.7.3` folder. For MINI-JV, also select your own ROMs or your existing `catalog.tsv` to preserve the patch list.
3. Click **Prepare SD files → Save ZIP**. Unpack the private ZIP, merge its **Native Instruments** folder onto the card and enable **Custom Resources → RELOAD**. Button 4 opens **PANEL**. Button 1 returns.

Setup uses your local copy of five NI host files to add the PANEL button and browser graphics. The [NI example licence](https://github.com/photogeen/creativecave-plugins/blob/main/panel/LICENSE.txt) excludes host files from the MIT grant. Keep generated files private. If another custom overlay changes these files, back it up and merge the changes manually.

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
