# Changelog

## 0.3.2 (not released yet)

### Fixed

- Export: staggered transitions across video lanes near batch boundaries no
  longer drop frames or fail to connect; timelines with 100+ keyframes or
  ducking ranges stay inside FFmpeg's expression depth limit; multi-clip
  audio mixes keep stereo when the earliest clip is mono; freeze frames at
  the end of a source hold their frame instead of going blank; blurred
  backgrounds behind chroma-keyed clips keep transparency; and timelines too
  short to render a single frame report an error cleanly instead of
  panicking.
- Preview and media: transparent indexed PNGs and GIFs keep their alpha in
  preview and contact sheets; `Slide` transitions with blurred backgrounds
  no longer black out the outgoing clip; HEIF tile grids check missing
  extradata and stream bounds; stabilizing to a relative output path finds
  its motion file; audio playback recovers cleanly if output startup fails;
  contact-sheet encoding cannot deadlock on FFmpeg stderr; and paused stills
  refresh when a clip's underlying source changes.
- Editor and CLI: `eddie new <name>` without `.eddie` no longer overwrites
  an existing `<name>.eddie`; `eddie export` waits for pending noise
  profiles; captions work on stabilized and reversed clips; voiceover refuses
  untitled projects cleanly; undo during a shape slider drag preserves
  redo-referenced drafts; silence tightening checks blocked lanes; forward
  `trimClip` moves past the old end cleanly; and switching projects stops
  in-flight remakes, loudness scans, and voiceover cleanly.
- Window: dragging pictures or titles on the monitor coalesces into one undo
  step; disabled gallery, media-menu, and keyframe controls ignore clicks;
  hiding the media bin clears search focus so shortcuts keep working;
  Details reset and Mask/Chroma disable actions discard field focus so blur
  commits do not revert them; Mask Rotation steps by whole degrees; filter
  tiles follow colour keyframes; Esc cancels chroma eyedropper and Settings
  format picker before closing modals; and the timeline zoom tooltip matches
  the platform modifier key.
- Updates and packaging: macOS updater verifies bundle identifier, version,
  and codesign exit status, preserves the previous app if rollback fails,
  caps downloads, validates HTTPS and release-note URLs, defers auto-restart
  while dialogs, drags, proxies, or live agent jobs are active, and recovers
  if the installer worker exits unexpectedly. Rolling preview uploads replace
  assets before updating `update.json` without a 404 window, patch release
  tags no longer overwrite AUR `eddie-git`, and `.desktop` / `Info.plist`
  list all supported media formats.

## 0.3.1 (2026-11-24)

- On macOS, a newer Eddie appears as a shimmering **Update & Restart** button
  beside Settings. One click installs the verified update and reopens the
  project. Eddie waits for active work and asks before leaving unsaved edits.
  With Reduce Motion on, the button stays still.

## 0.3.0 (2026-11-24)

### Added

- Any video on any canvas. Settings → Format offers Original (the first
  video's shape, the default), 16:9, 9:16, 1:1, 4:5, 4:3 and 21:9; footage
  of another shape fits inside with bars instead of being refused.
- A Transform card in Details for video clips: scale, position, rotation,
  crop, horizontal and vertical flip, Fit, Fill and Reset. Drag the picture
  on the monitor to move it; it snaps to the centre.
- A blurred background: the picture, enlarged and blurred, fills the canvas
  around it instead of black.
- Scripts: `setFormat`, `setTransform` and `setBackground`; `state()` adds
  `canvas`, `formats` and each clip's `transform` and `background`.
  `inspect()` reports a picture moved off the canvas.
- A Colour card in Details for video clips: brightness, contrast,
  saturation, exposure, temperature and tint, plus nine filters (Vivid,
  Dramatic, Warm, Cool, Fade, Vintage, Sepia, Mono, Noir) with a strength,
  picked from tiles that show each filter on the clip's own frame. The
  monitor shows the grade as export renders it. Scripts use
  `setColor`, and `state()` gives each clip's `color`.
- Clip speed from 0.25× to 4× in Details (Timing → Speed), with the sound
  kept at its pitch in preview and export. A clip keeps its source range,
  so its length follows the speed; slowing stops where the next clip on the
  lane starts. Scripts use `setSpeed`, and `state()` gives each clip's
  `speed`.
- An Export dialog: resolution (Auto, 480p, 720p, 1080p, 2K, 4K), frame
  rate (24, 25, 30, 50, 60) and quality (Lower, Recommended, Higher). It
  remembers the last choice. Titles keep their size and place on the
  frame at any resolution. `eddie export` takes `--resolution`, `--fps`
  and `--quality`.
- Export the sound alone, as MP3, WAV, AAC or FLAC, or a silent looping
  GIF at 240p to 640p and 15 fps: File in the Export dialog picks Video,
  Audio or GIF. `eddie export` makes what the output's extension names
  (`.mp3`, `.wav`, `.m4a`, `.flac`, `.gif`), and a name without a known
  extension gets the dialog's, where it used to fail.
- Settings → Proxies: the preview plays and scrubs a light copy of
  footage wider than 960 pixels, made in the background, as CapCut's
  Proxy does; export still uses the original. Two lanes of 4K camera
  footage played smoothly at a seventh of the processor time.
- Settings → Hardware encode: video exports encode on an NVIDIA GPU
  (NVENC) when there is one, with files 8 to 29% larger at the same
  quality, and the CPU encodes otherwise. A 3-minute 1080p export took
  43 s instead of 63 s. `eddie export` says which `encoder` it used.
- Photos (PNG, JPEG, WebP, HEIC and GIF) as clips. One added whole lasts
  3 seconds, or the length set in Settings → Photos; trim either edge to
  any length. A phone photo shows upright from its orientation, an
  iPhone's HEIC included, and photos take the same transform, background
  and colour as video. `state()` marks photo
  assets and clips `photo`. Import's file list shows `IMG_0001.HEIC` and
  other upper-case names on Linux too. A GIF of one frame is a photo; an
  animated GIF plays as a video clip, and a transparent one shows the
  lanes under it.
- Edit tools: Copy, Cut and Paste (Ctrl+C, Ctrl+X, Ctrl+V, Cmd on a Mac;
  a paste lands at the playhead), Duplicate (Ctrl+D), Ripple delete
  (Shift+Delete), which closes the gap on every lane, and Freeze frame
  (F), which holds the picture at the playhead for 3 seconds. They are in
  the Edit menu, a new right-click menu on clips and the timeline toolbar.
  Scripts use `rippleDelete`, `duplicateClip` and `freezeFrame`.
- A Text card in Details for titles: size, text colour, a box behind the
  text with its colour and opacity, an outline with its colour and
  thickness, and position, each over the title's style, from colour
  swatches or a typed `#RRGGBB`. Drag a title on the monitor to move it.
  Scripts use `setText`, `state()` gives each title's `text`, and
  `inspect()` reports a title moved off the canvas.
- Transitions: a Transition card in Details for a video clip that follows
  another on its lane, with Mix, Dip to black, Dip to white, and Wipe and
  Slide left, right, up and down, from 0.1 to 5 seconds (0.5 by default).
  A transition is centred on the cut and moves no clip; the monitor plays
  it as export renders it, and the timeline marks it on the cut. Scripts
  use `setTransition`, `state()` gives each clip's `transition`, and
  `inspect()` reports one that plays shorter than set or runs past a
  file's pictures. The sound crossfades under it at equal power, in
  preview and export.
- Picture-in-picture and overlays. Video lanes stack: the top lane draws
  over the ones under it, and a picture made smaller, a clip below full
  opacity or a PNG with transparency shows the lanes beneath, in preview,
  export and transitions. Right-click a file in the bin and pick Add as
  overlay to put it at the playhead on a lane above the video there.
  Drag on the monitor to move the top picture under the pointer.
  `eddie sheet` draws each picture moved, scaled and turned as export
  does, over the lanes it does not hide, and each cell lists them as
  `under`.
- Keyframes for position, scale, rotation, opacity and volume. In
  Details, the diamond beside each adds a key at the playhead or takes one
  away; once a value has keys, changing it there, or dragging the picture
  on the monitor, sets a key at the playhead. Values run in a straight
  line from key to key, the same in preview and export, and keys stay on
  their moment of the footage through trims, splits and speed changes.
  Previous key and Next key move the playhead between them, and the
  timeline marks them on the clip. Scripts use `setKeyframe`,
  `removeKeyframe` and `clearKeyframes`, and `state()` gives each clip's
  `keyframes`.
- Easing between keyframes: Details' Ease list, under the key buttons,
  makes the run from the key before the playhead to the next one start
  slowly (Ease in), slow down into the next key (Ease out), both, or move
  at one speed (Linear, the default). Preview and export follow the same
  curve; scripts pass the ease to `setKeyframe`.
- Keyframes for colour: the diamond beside Brightness, Contrast,
  Saturation, Exposure, Temperature, Tint and a filter's Strength in the
  Colour card keys it at the playhead, so a grade can change over a clip,
  the same in the monitor and in export. A freeze frame keeps the grade
  at its point. Scripts key them with `setKeyframe`.
- Keyframes for text: a title's size, position and opacity key from the
  diamonds in its Text card and beside Opacity, or by dragging it on the
  monitor once its position has keys, so text can slide, grow and fade
  in, the same in the monitor, export and `eddie sheet`. Scripts key a
  title's `x`, `y`, `scale` (its size) and `opacity` with `setKeyframe`.
- Blend modes for a picture over other lanes: Darken, Multiply, Colour
  burn, Linear burn, Lighten, Screen, Colour dodge, Add, Overlay, Soft
  light, Hard light, Difference and Exclusion, picked under Opacity in
  Details. The monitor, export and `eddie sheet` mix the same colours.
  Scripts use `setBlend`, `state()` gives each clip's `blend`, and
  `inspect()` reports a blended picture with nothing under it.
- Voiceover recording: the microphone on the timeline toolbar (or R)
  opens a panel with the input's level. Record counts down 3 seconds,
  then records from the playhead while the timeline plays, silent unless
  Hear the timeline is on. R, Space or Esc stops. The take is saved as a
  WAV in a "<project> voiceovers" folder beside the project and lands on
  a free audio lane in step with the picture. The Mac app asks for
  microphone access the first time.
- Markers: M puts a flag on the ruler at the playhead, Alt+M (Option+M
  on a Mac) one in the next of eight colours, and Shift+M and Alt+Shift+M
  jump to the next and previous marker (also in the View menu). Drag a
  flag to move it; the magnet snaps it to clips, the playhead and other
  markers, and clips to it. Double-click or right-click a flag, or press
  M on one, to give it a note, recolour it or delete it. Markers keep
  their time when clips move, and Clear timeline keeps them. Scripts use
  `markers()`, `addMarker`, `setMarker`, `removeMarker` and
  `clearMarkers`, `state()` lists `markers`, and times accept `marker:3`.
- Reduce noise: a Details switch for a clip's sound that brings down
  steady background noise such as hiss, hum and fans, in preview and
  export. Eddie measures the noise from the file's quiet parts the first
  time, so no setting is needed. Scripts use `setReduceNoise`, and
  `state()` gives each clip's `reduceNoise`.
- Chroma key: a Details card for video clips that clears a green or blue
  screen, or any colour picked by clicking it on the monitor, so the lanes
  under it show through. Strength, Softness and Spill (which takes the
  screen's colour cast off hair and skin) adjust it, and the monitor shows
  the key as export renders it. Scripts use `setChroma`, `state()` gives
  each clip's `chroma`, and `inspect()` reports a keyed picture with
  nothing under it.
- Masks: a Details card for video clips that keeps the picture inside a
  split line, a filmstrip band, a circle, a rectangle, a heart or a star
  and clears the rest, so the lanes under it show through. Move, size,
  turn, feather and invert the shape; it moves, turns and flips with the
  picture, and a blurred background stays whole around it. Scripts use
  `setMask`, `state()` gives each clip's `mask`, and `inspect()` reports a
  mask that keeps none of its picture.
- Shapes and stickers: a Graphics page in the media dock with seven
  shapes (rectangle, circle, triangle, star, heart, arrow and speech
  bubble) and 53 emoji stickers (Microsoft's Fluent Emoji, MIT). A press
  puts one at the playhead over the video; a drag puts it on a lane. A
  Shape card in Details picks a shape's kind, fill and outline colours,
  outline thickness, round corners and proportions. Like a photo, a shape
  or sticker takes Transform, keyframes, blend modes, masks and
  transitions. Scripts use `addShape`, `addSticker`, `setShape` and
  `stickers()`, and `state()` gives each clip's `graphic`.
- Reverse: plays a video or audio clip backwards, with its linked sound,
  from the timeline toolbar, the Edit menu or the clip's right-click
  menu. Eddie writes the reversed part, with a second more at each end
  to trim into, in the background; the status bar shows how far it has
  got, and pressing Reverse again stops it. Pressing it on a reversed
  clip plays it forwards again. Scripts use `setReverse`, and `state()`
  gives each clip's `remade`.
- Stabilize: a Details list for video clips that steadies a shaking
  camera at Minimal crop, Recommended or Most stable, each smoothing more
  and cropping more. Eddie writes the steadied part in the background, as
  for Reverse, and a clip can be both stabilized and reversed. Scripts
  use `setStabilize`.
- Quit on Linux: File → Quit or Ctrl+Q, which asks to save
  unsaved changes first, as closing the window does. Only the window's
  close button left Eddie before.
- Apply to all in a caption's Text card gives every caption its style,
  size, colours, box, outline and place at once; lower thirds keep theirs.
- Fonts for titles: Inter, Lora, Playfair Display, Oswald, Bebas Neue,
  Caveat, Pacifico and Roboto Mono, with Bold and Italic where the font
  has them, picked in the Text card from a list that shows each one.
  Eddie carries them, so a title looks the same in preview, export and
  contact sheets on any computer. Scripts use `setText`'s `font`, `bold`
  and `italic`.
- Titles of several lines: Shift+Enter in a title's text starts a new
  line, and pasted line breaks stay. The last line sits where a one-line
  title does and the lines above grow upward. Left, Centre and Right in
  the Text card line them up and put the text at the left margin, the
  middle or the right margin; scripts use `setText`'s `align`.
- A shadow under a title's letters and outline: its colour, opacity,
  distance, angle and blur in the Text card, drawn alike on the monitor,
  in export and on contact sheets. A shadow falls past the title's box
  instead of being cut off at its edge. Scripts use `setText`'s
  `shadowColor`, `shadowOpacity`, `shadowDistance`, `shadowAngle` and
  `shadowBlur`.

### Changed

- The magnet's key is N, as in CapCut; M adds a marker.
- Exported titles are drawn in Inter, as the monitor shows them, not the
  system's sans font, and a title's box is one line tall whatever letters
  it holds: "mom" and "Hello" get boxes of the same height.
- A clip below full opacity, or a picture smaller than the canvas, shows
  the video lanes under it instead of black. A clip on a lane under a
  full-canvas, opaque picture is still covered.
- Projects saved as Landscape or Portrait now render at exactly 16:9 or
  9:16. They took the shape of their largest video of that orientation
  before.
- Dragging a Shape slider redraws the shape on the monitor at once: the
  monitor shows a drawing of its own size while the pointer is held, and
  the full drawing is made when it is let go.
- PNG photos, shapes and stickers reach the monitor about 50 ms sooner.
- Stabilize takes about half as long on 4K footage.
- Importing screen recordings and other video with keyframes far apart
  is up to four times faster: the submission's 21 files went from 34 s
  to 13 s, and the window holds less memory afterwards.
- Photos, shapes and stickers import in less than half the time and open
  on the monitor faster: FFmpeg decoded a PNG or WebP twice each time it
  was opened, and a photo's thumbnail decoded a JPEG twice.
- The window opens about 40 ms sooner on Linux: the GPU starts up while
  the window and the editor do, not after them.

### Fixed

- An outlined title on the monitor no longer shows a stray word in the
  outline's colour under its lines; export was never affected.
- `setText` with `null` for `size`, `x` or `y` puts back the default
  instead of failing with "numbers must be finite".
- Splitting a moved, cropped or graded clip, or removing silence from one,
  kept that look only on the first piece; every piece keeps it now.
- The Keyboard shortcuts window scrolls when the Eddie window is too short
  to show the whole list.
- A title below full opacity now fades its box and outline in export and
  contact sheets too, as the monitor showed it; they stayed solid before.
- Export now fills the corners around a turned picture with
  transparency; it left them unpainted, so they could show leftover
  pixels.
- Mirrored photos, such as a phone's selfies (EXIF orientations 2, 4, 5
  and 7, or a HEIC's mirror), showed mirrored back on the monitor, in
  thumbnails and in contact sheets, and a mirrored HEIC with tiles also
  exported that way. They show as the phone saved them now.

## 0.2.1 (2026-11-20)

### Fixed

- Eddie builds again on Arch Linux, which moved to FFmpeg 9.1: the AUR
  package stopped in `hwcontext_cuda.h` while generating FFmpeg's
  bindings. Nothing else changed.

## 0.2.0 (2026-11-13)

Eddie no longer has an AI inside. It is an editor that any agent drives
from outside, through a command line and a sandboxed script API, while you
keep editing by hand in the window.

### Added

- The `eddie` command line: `new`, `import`, `state`, `inspect`, `run`,
  `transcribe`, `curate`, `export`, `help` and `guide`. Each command prints
  one JSON object. `run` applies a script as one edit that rolls back
  completely when any part fails.
- `eddie sheet`, `strip` and `frames`: pictures of the edit and its sources,
  for agents that cannot watch video.
- Live editing: while a project is open in the window or in `eddie serve`,
  commands go to that editor over a private Unix socket. `undo`, `redo`,
  `save`, `stop` and `events` talk to it.
- `docs/agents.md`, the guide for agents, also printed by `eddie guide`.
- Local transcription with whisper.cpp, the default, needing no key. Meta
  Voice Transcribe and OpenAI-compatible endpoints are optional providers.
- GPU transcription with `--features vulkan` or `--features cuda`. A model
  goes on the GPU only when it fits the free memory.
- Settings → Speech model lists the installed local models.
- One writer per project: commands started together take turns instead of
  losing each other's edits.
- Music ducks under speech on a raised-cosine curve, the same in preview
  and export.
- `eddie --version`.
- macOS on Apple Silicon: Eddie builds and runs there. Shortcuts use Cmd,
  the menu bar is the window's titlebar, hardware decode uses VideoToolbox
  and local transcription uses Metal.
- `packaging/macos/bundle.sh` builds `Eddie.app`, which opens from Finder
  with its own icon. Double-clicking a `.eddie` project opens it in Eddie,
  and media opened with Eddie is imported. FFmpeg is inside the app, built
  from source for it, so it needs nothing else installed and runs on
  macOS 11 or later. With `EDDIE_SIGN_IDENTITY` it is signed with a
  Developer ID, and `packaging/macos/notarize.sh` has Apple notarize it.
- `EDDIE_FFMPEG` names the `ffmpeg` command to use.
- Updates: the window looks for a newer Eddie at start and once a day, and
  the status bar says when one is out. On a Mac it installs the signed,
  notarized app in place and restarts into it; on Linux it points to the
  package manager. Settings → Updates chooses Releases, Previews (each
  `master` commit that passed CI) or Off.
- Download links that never change: each release and preview also carries
  `Eddie-macos-arm64.zip`, so `releases/latest/download/Eddie-macos-arm64.zip`
  is always the newest release.
- Eddie's website, https://burgesstg.github.io/eddie/ (`site/`, published
  to GitHub Pages), offers the newest Mac build.
- `eddie editors` lists every running editor and the project it has open.
  A window whose project was never saved works on an untitled project in
  Eddie's settings folder, so agents reach it too; it used to have no
  socket until the user saved.
- Pushing a version tag publishes the release: the Mac app on GitHub and
  both AUR packages (`.github/workflows/release.yml`).

### Changed

- Titles, video and sound have lanes of their own, shown in that order
  from the top, and a clip moves only between lanes of its kind. Scripts
  count lanes within a kind (`track`, `setClipLane`). Projects are saved
  as version 2; version 1 projects open with their lanes sorted by kind,
  keeping which video shows where two overlap.
- The window is drawn with [Rune](https://github.com/anomalyco/rune). egui
  is gone.
- The built-in chat and model reviewer are removed. Curation is local:
  scene detection, transcription and measured ranking.
- The editor is its own crate, `eddie-core`, with no UI toolkit.
- Settings moved from `openreel/` to `eddie/` under the config directory.
  The old folder is renamed on the first start.
- The packages build with Vulkan, so local transcription uses any GPU with
  a Vulkan driver and the CPU otherwise.
- Zoom fits timelines of any length; the ruler reads hours.

### Fixed

- Script arguments out of range are refused instead of clamped, and an
  async script fails whole instead of half applying.
- A script stuck inside one built-in call no longer hangs the editor.
- `sheet` and `strip` cannot overwrite the project or its media.
- A socket client can no longer exhaust the editor's memory.
- Titles are drawn as typed, including `:`, `%`, `\` and quotes.
- A full GPU no longer crashes transcription.
- A dry run no longer interrupts playback.
- The File menu is wide enough for its longest shortcut.
- Closing the window with unsaved edits keeps it open under "Save
  changes?" instead of hiding it and showing it again. On macOS, Cmd+Q and
  the Dock's Quit ask too instead of dropping the edits.
- With the magnet on, a clip let go next to its neighbour now meets it
  exactly instead of trading places with it. A clip dragged a little way
  into another stops against it; it takes the other's place only when it
  covers at least half of the shorter clip.

## 0.1.0 (2026-11-06)

The first release: the egui editor with the built-in curator.
