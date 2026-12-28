# Settings map

Where each Rocket League setting is stored (Epic build, game of 2026-12-22). Found by diffing a backup against
the files after changing settings in game. No account IDs or names here.
Status: **confirmed** = pair matches exactly and the field is unambiguous; **by value** = matched by before/after
values, to be isolated; **ambiguous** = several fields flipped together.

## Files
| File | Content |
|---|---|
| `Config\TAInput.ini`, `Config\TASystemSettings.ini` | **Unchanged by every setting we changed** (camera, controls, FPS cap, key and pad bindings). The game does not use them for these settings, at least on this Epic build. Do not write them. |
| `SaveDataEpic\DBE_Production\<id>.save`, `<id>_1.save`, `<id>_2.save` | Per-account profile: camera, controls, gameplay, video (FPS cap), key and pad bindings. One file group per account. |

The game rotates the file names: the base `.save` disappeared and `_1`, `_2` were written. Read all files of
the group and take the newest valid one.

## Save file format (our own reading, from public notes and diffs)
- 8-byte header: `u32` length of the encrypted data, `u32` checksum. Then the data, AES-256 in ECB mode, no padding.
- Decrypted: magic `F005BA11 7FFFFFFF`, three `i32` (version-like), `u32` length of the save block (counts itself),
  the block, then a table of object types (`str` class, `u32` position, `u32` index), zero padding to 16.
- Block: for each object, marker `FFFFFFFF` then a property list ended by the name `None`.
- Property: `str name`, `str type`, `i32 size`, `i32 array index`, then the value. Types seen: Bool (1 byte, size 0),
  Int, Float, QWord, Str, Name, Byte (enum name first), Struct (struct name first), Array (`i32` count first).
- Strings: `i32` length incl. terminator, Latin-1; negative length = UTF-16.

## Several player profiles in one account
Once a second local player has joined, the save holds two `TAGame.Profile_TA`, each with its own camera, pad,
keyboard and controls. The root lists them in `Profiles`; each lists its objects in `SaveObjects` (references do
not count the root: 0 is the second object of the file). The first player stores no `LocalId`, the second has
`LocalId` 1. We only read and write the first player's objects. Video and gameplay settings exist once per account.

## Only non-default values are stored
A field that equals the game default is **absent** from the file (an old value disappears when you set it back to
the default). To read a setting: absent = default. To write the default: remove the field. A written value is a
plain float, no scaling. Defaults in the tables are given in brackets.

## Camera: class `TAGame.ProfileCameraSave_TA`
| Menu setting | Field | Before -> after | Status |
|---|---|---|---|
| FOV | `Camera.FOV` | 110 -> 109 | confirmed |
| Distance | `Camera.Distance` | 300 -> absent (270 = default) | confirmed |
| Height | `Camera.Height` | 110 -> 120 | confirmed |
| Angle | `Camera.Pitch` | -6 -> -7 | confirmed |
| Stiffness | `Camera.Stiffness` | 0.35 -> 0.40 | confirmed |
| Swivel speed | `Camera.SwivelSpeed` | 4.3 -> 3.8 | confirmed |
| Transition speed | `Camera.TransitionSpeed` | 1.5 -> 1.4 | confirmed |
| Demolition transition | `PrespawnLerpSpeed` (top level) | 0.0 -> 0.1 | by value |
| Respawn transition preview | `DemoSelectLerpTime` (top level) | absent (0.25) -> 0.1 | by value |
| Respawn switch transition preview | `DemoSelectChangeSpawnTime` (top level) | absent (0.10) -> 0.2 | by value |
| Free cam acceleration (KBM) | `CameraKBM.CameraAccelRate` (also copied in `Camera.CameraAccelRate`) | absent (5.8) -> 14.6 | confirmed |
| Free cam deceleration (KBM) | `CameraKBM.CameraDecelRate` (also in `Camera`) | absent (10.8) -> 15.4 | confirmed |
| Free cam speed (KBM) | `CameraKBM.FreeLookSpeed` (also in `Camera`) | absent (2.5) -> 4.8 | confirmed |
| Free cam acceleration (controller) | `CameraController.CameraAccelRate` | absent -> 15.6 | confirmed |
| Free cam deceleration (controller) | `CameraController.CameraDecelRate` | absent -> 15.2 | confirmed |
| Free cam speed (controller) | `CameraController.FreeLookSpeed` | absent -> 6.6 | confirmed |

`Camera`, `CameraKBM` and `CameraController` are sub-structs (`ProfileCameraSettings`, `ProfileCameraInputSettings`).
The KBM free cam values are written twice (in `Camera` and in `CameraKBM`); we must write both.

### Camera checkboxes (all flipped together)
| Menu setting | Field | Before -> after | Status |
|---|---|---|---|
| Invert swivel KBM | `CameraKBM.bInvertSwivelPitch` | absent -> 1 | by struct name |
| Invert swivel controller | `CameraController.bInvertSwivelPitch` | absent -> 1 | by struct name |
| Free cam only when ball cam off | `bDisableFreeLookInBallCam` (top level) | absent -> 1 | confirmed (only one such field) |
| Free cam KBM | `CameraKBM.bUnconstrainRotation` | absent -> 1 | ambiguous (also changed in `Camera`) |
| Free cam controller | `CameraController.bUnconstrainRotation` | absent -> 1 | by struct name |
| Free cam smoothing KBM | `CameraKBM.bFreeLookSmoothing` | 0 -> absent (default = on) | by struct name |
| Free cam smoothing controller | unchanged | | |

Also changed, role unknown: top-level `bInvertSwivelPitch` 0 -> absent, and `Camera.bFreeLookSmoothing` 0 -> absent,
`Camera.bUnconstrainRotation` absent -> 1. These look like legacy copies of the KBM values.

## Controls
| Menu setting | Class . field | Before -> after | Status |
|---|---|---|---|
| Steering sensitivity | `ProfileGamepadSave_TA.SteeringSensitivity` | 3.5 -> 5.8 | confirmed |
| Aerial sensitivity | `ProfileGamepadSave_TA.AirControlSensitivity` | 5.04 -> 6.44 | confirmed |
| Controller deadzone | `ProfileGamepadSave_TA.ControllerDeadzone` | 0.30 -> 0.47 | confirmed |
| Free cam deadzone (controller) | `ProfileGamepadSave_TA.ControllerFreeLookDeadzone` | absent (0.10) -> 0.5 | confirmed |
| Dodge deadzone | `ProfileGamepadSave_TA.DodgeInputThreshold` | absent (0.80) -> 0.53 | confirmed |
| Mouse free cam safe zone (KBM) | `ProfilePCSave_TA.MouseFreeLookSafety` | absent (0.10) -> 0.55 | confirmed |
| Mouse sensitivity | `ProfilePCSave_TA.MouseSensitivity` | absent (10) -> 37 | confirmed |
| Keyboard accelerated input response | `ProfilePCSave_TA.KeyboardAxisBlendTime` | 0 -> 0.14 | confirmed |
| Keyboard aerial safety | `ProfilePCSave_TA.bAirPitchSafetyEnabled` | absent (on) -> 0 | confirmed |
| Vibration | `ProfileControlsSave_TA.ForceFeedbackMode` | enum `ForceFeedbackMode_Disabled` -> absent (Default) | confirmed |
| Vibration intensity | `ProfileControlsSave_TA.ForceFeedbackScale` | absent (1.0) -> 1.8 | confirmed |
| Rumble activation delay | `GameplaySettingsSave_TA.PickupActivationBuffer` | absent (0) -> 0.55 | confirmed |

Deadzone shape (Cross/Circle/Square): **no game setting on PC.** No field changed; never write it.

## Video: class `TAGame.VideoSettingsSavePC_TA`
| Menu setting | Field | Before -> after | Status |
|---|---|---|---|
| FPS cap | `MaxFPS` (Int) | 240 -> 120 | confirmed |

Only the FPS cap was tested (another account stores `MaxFPS` 10000, probably "uncapped"). Other video settings are probably in the same object (to check one by one).

## Bindings
Both are arrays of structs, each with, in this order: `Action` (name), `Key` (name), `AxisSign`, `PressType`,
`Speed`, `bRequired`, `Remappable`. Observed values for the last five: `AxisSign_None`, `BPT_Normal`, `Remappable_All`, 0.0, 0.
| Device | Field | Class | Change | Status |
|---|---|---|---|---|
| Keyboard | `PCBindings` | `ProfilePCSave_TA` | `JumpAlternative`: `None` -> `L`; `ThrottleForward`: `Z` -> `K` | confirmed |
| Controller | `GamepadBindings` | `ProfileGamepadSave_TA` | new entries `ThrottleReverse` = `XboxTypeS_B`, `ThrottleForward` = `XboxTypeS_X` | confirmed |

- The entry is edited in place when it exists (keyboard: same count, 17 -> 17). An unbound action is an entry with
  `Key` = `None`.
- Controller list: only overridden actions are stored (4 -> 6 entries). Default pad bindings are absent. Key names
  use the Xbox naming (`XboxTypeS_*`) even for other pads (the game maps them per vendor).
- The keyboard list holds 17 actions and not all the game's actions (no `ThrottleReverse`, for example), so it
  looks like overrides plus a few explicit ones. To isolate: reset one key to its default and see if the entry vanishes.
- Same-key conflicts are not resolved by the file (X is both `SecondaryCamera` and `ThrottleForward` on the pad now).
  The app must warn about them.

## Noise
Save counters and timestamps in the root object and a few statistics objects change at every save. Ignore them.

## Still unknown / to isolate next
1. The three transition settings (`PrespawnLerpSpeed`, `DemoSelectLerpTime`, `DemoSelectChangeSpawnTime`) are matched
   by value only. Change just "Demolition transition" next, then the two respawn ones one by one.
2. The seven checkboxes: flip only "Free cam KBM" (to see if `Camera.bUnconstrainRotation` follows it or the
   controller one), then only "Invert swivel KBM", then only "Invert swivel controller".
3. Whether the top-level and `Camera` copies matter to the game or are legacy leftovers (test by editing only one).
4. Defaults: 270 (distance), 0.25, 0.10 and the free cam defaults come from your pre-change values; the other
   defaults (mouse 10, dodge 0.80, ...) also come from your notes. Check each by setting it back to default.
5. Other video settings (resolution, quality, vsync...): same object as `MaxFPS`, not tested. Two or three more
   (one number, one on/off, one list) before writing video presets.
6. Keyboard list: are defaults ever stored? Reset `ThrottleForward` to its default key and look.
   Also: a binding with an analog axis (steering, yaw) and a modifier/press type other than normal.
7. Which of the two newest `.save` files the game reads first, and the checksum (to implement and test on copies
   before any write). Other accounts' save files were not touched in these steps.

## Property order
The game writes the properties of each object in a fixed order (seen in files it wrote itself). Our writer inserts a
new property at that place (`ORDER` in `src-tauri/src/save/settings.rs`), and refuses to add one when the file has
unknown properties where it should go. Order inside the struct `Camera` between `bInvertSwivelPitch`,
`bUnconstrainRotation` and `bFreeLookSmoothing` is a guess (no file showed them together). Whether the game accepts
another order is untested.
