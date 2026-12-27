# nuccbin
A tool to serialize/deserialize several nuccChunkBinary .xfbin's from JoJo's Bizzarre Adventure: All Star Battle R

## Usage
- Get the latest version from [releases](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/releases).
- Drag and drop any of the .xfbin files in the list onto the nuccbin-asbr.exe.
- Add the changes to your .json file(s) by adding, removing, or editing entries.
- Apply your changes to the .xfbin file by dragging and dropping the newly created folder onto nuccbin-asbr.exe.

## Formats

### StageInfo (ASBR version 1003)

Drop `StageInfo.bin.xfbin` onto the tool to export `StageInfo.bin/stageInfo.json`.
Edit the JSON, then drop the `StageInfo.bin` folder onto the tool to rebuild the
original XFBIN beside it. Back up that XFBIN first.

The `stages` list contains each stage's `name`, `files`, and `objects`. Objects
expose `object_path`, `object_name`, `position_path`, and `position_name`.
To add a stage, duplicate a complete stage entry, give it a unique `STAGE_...`
name (uppercase letters, digits and underscores), and update its resource paths
and object names. Counts and relative pointers are rebuilt automatically, with
separate file/object arrays for every stage as required by the native loader.

Keep `version` at 1003. Reserved and unknown fields are preserved as hexadecimal
strings: `reserved_0c_0f` and `reserved_1c_1f` are 4 bytes each, `raw_28_af` is
136 bytes, and each object's `raw_20_37` is 24 bytes. Copy these unchanged from
a suitable donor unless you know the field you are changing. Names and paths
must be ASCII. Unsupported versions, malformed pointers, duplicate stage
names/hash collisions, and incorrect raw-field lengths are rejected.

This edits stage definitions; it does not generate stage meshes, collision,
textures or audio. A new selectable stage also needs an ExtraStageSlots XML
entry referencing the same stage name. Unchanged data round-trips semantically;
pointer placement and padding can differ from the original binary.

### Extra selection XML parameters

`extraCharacterSelectParam.bin.xfbin` and `extraStageSelectParam.bin.xfbin` now export their XML even though their internal paths end in `.bin`. Drop the XFBIN onto the tool, edit the `.xml` in the sibling `.bin` folder, then drop that folder onto the tool to update the original XFBIN. Keep the original XFBIN beside the folder; it supplies the container metadata.

Exports are plain UTF-8 XML without a trailing NUL. Repacking preserves the original payload's NUL termination. XML comments and unknown attributes remain intact. Unpack output is created beside the input XFBIN regardless of the working directory.

### duelPlayerParam

`duelPlayerParam.xfbin` holds one `<code>prm_bas` chunk per character. Unpacking writes one JSON file per character (`1jnt01prm_bas.json`, ...). To add a character, copy an existing JSON file to `<newcode>prm_bas.json`, change `code` (and `motion_code` / `costume_models` / `companion_code` as needed) and give it two unused registration keys; repacking adds a chunk for every new file. Fields named `unk_XXX` are not identified yet and are named by their offset in the record.

nuccbin supports a number of in game nuccChunkBinary param / bin formats:
| File | Serialize | Deserialize | Extension |
| --- | --- | --- | --- |
| [anmofs](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/anm_offset.rs) | ✔️ | ✔️ | `json` |
| [CharViewerParam](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/char_viewer_param.rs) | ✔️ | ✔️ | `json` |
| [Characode](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/characode.rs) | ✔️ | ✔️  | `json` |
| [CommandListParam](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/command_list_param.rs) | ✔️ | ✔️ | `json` |
| [CustomCardParam](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/custom_card_param.rs) | ✔️ | ✔️ | `json` |
| [CustomizeDefaultParam](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/customize_default_param.rs) | ✔️ | ✔️ | `json` |
| [dds](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/dds.rs) | ✔️ | ✔️ |  `dds` |
| [DictionaryParam](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/dictionary_param.rs) | ✔️ | ✔️ |  `dds` |
| [DlcInfoParam](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/dlc_info_param.rs) | ✔️ | ✔️ | `json` |
| [duelPlayerParam](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/duel_player_param.rs) | ✔️ | ✔️ | `json` |
| [effectprm](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/effectprm.rs) | ✔️ | ✔️ | `json` | 
| [ev](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/ev.rs) | ✔️ | ✔️ | `json` | 
| [lua](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/lua.rs) | ✔️ | ✔️ | `lua` | 
| [messageInfo](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/message_info.rs) | ✔️ | ✔️ | `json` | 
| [PlayerColorParam](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/player_color_param.rs) | ✔️ | ✔️ | `json` | 
| [prmload](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/prm_load.rs) | ✔️ | ✔️ | `json` |
| [SoundTestParam](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/sound_test_param.rs) | ✔️ | ✔️ | `json` | 
| [SpeakingLineParam](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/speaking_line_param.rs) | ✔️ | ✔️ | `json` | 
| [SupportCharaParam](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/support_chara_param.rs) | ✔️ | ✔️ | `json` |
| [xml](https://github.com/JoJosBizarreModdingCommunity/nuccbin-asbr/blob/main/src/nucc_binary/xml.rs) | ✔️ | ✔️ | `xml` | 


## Credits
This project is based on the [initial work](https://github.com/SutandoTsukai181/xfbin-nucc-binary) by SutandoTsukai181 on the original nuccChunkBinary parser for the All Star Battle R series.

Special thanks goes to:
* [HydraBladeZ](https://github.com/Al-Hydra) for reversing some formats.
* [SutandoTsukai181](https://github.com/SutandoTsukai181) for his initial work on the tool.
