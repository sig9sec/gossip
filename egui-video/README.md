# egui-video, a video playing library for [`egui`](https://github.com/emilk/egui)
[![crates.io](https://img.shields.io/crates/v/egui-video)](https://crates.io/crates/egui-video)
[![docs](https://docs.rs/egui-video/badge.svg)](https://docs.rs/egui-video/latest/egui_video/)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/n00kii/egui-video/blob/main/README.md)

https://github.com/n00kii/egui-video/assets/57325298/c618ff0a-9ad2-4cf0-b14a-dda65dc54b23

plays videos in egui from file path or from bytes

## dependancies:
 - requires ffmpeg 6 or 7. follow the build instructions [here](https://github.com/zmwangx/rust-ffmpeg/wiki/Notes-on-building)
 - requires sdl2. by default, a feature is enabled to automatically compile it for you, but you are free to disable it and follow [these instructions](https://github.com/Rust-SDL2/rust-sdl2#requirements)
## usage:
```rust
/* called once (top level initialization) */

{ // if using audio...
    let audio_device = egui_video::AudioDevice::new()?;
    
    // don't let audio_device drop out of memory! (or else you lose audio)

    add_audio_device_to_state_somewhere(audio_device);
}
```
```rust
/* called once (creating a player) */

let mut player = egui_video::Player::new(ctx, my_media_path)?;

{ // if using audio...
    player = player.with_audio(&mut my_state.audio_device)
}
```
```rust
/* called every frame (showing the player) */
player.ui(ui, player.size);
```
## contributions
are welcome :)

### current caveats
 - need to compile in `release` or `opt-level=3` otherwise limited playback performance

## Provenance

This is a copy of <https://github.com/n00kii/egui-video> as published on crates.io
as version 0.9.0. It lives in the gossip workspace because gossip needs it on the
current egui release and on current FFmpeg, and because the published release
depends on crates with security advisories.

Local changes relative to that release:

- Build against egui 0.38.
- Depend on `ffmpeg-the-third` 6, which supports FFmpeg 5.1 to 9.0. The subtitle
  API changed there, and `EAGAIN` is taken from `libc` because the bindings no
  longer export it.
- Depend on `ringbuf` 0.5.3 or newer (RUSTSEC-2026-0293).
- Replace the `timer` and `chrono` crates (both unmaintained) with a small
  thread-based repeater and `std::time`.
- Fix seeking. The seek passed an exclusive range to the bindings, which made the
  target exceed the allowed maximum. FFmpeg rejected the seek, so rewinding did
  nothing and the decoder, flushed right after, waited for a key frame that a
  short clip does not have again. Playback stopped at the first frame. The range
  is inclusive now.
