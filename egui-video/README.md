# egui-video, a video playing library for [`egui`](https://github.com/emilk/egui)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/n00kii/egui-video/blob/main/README.md)

plays videos in egui from file path or from bytes using ffmpeg library as the decoder backend

This project was forked from https://github.com/n00kii/egui-video which appeared abandoned.

This is not a performant implementation of video playback, as it renders each frame to an `egui::ColorImage`, and all
video decoding is done on the CPU. However it does provide a simple way to add video playback to an egui application.

## usage:
```rust
/* called once (top level initialization) */

{ // if using audio...
    let audio_sys = sdl2::init()?.audio()?;
    let audio_device = egui_video::init_audio_device(&audio_sys)?;

    // don't let audio_device drop out of memory! (or else you lose audio)

    add_audio_device_to_state_somewhere(audio_device);
}
```
```rust
/* called once (creating a player) */

let mut player = Player::new(ctx, my_media_path)?;

{ // if using audio...
    player = player.with_audio(&mut my_state.audio_device)
}
```
```rust
/* called every frame (showing the player) */
player.ui(ui, [player.width as f32, player.height as f32]);
```
### current caveats
 - need to compile in `release` or `opt-level=3` otherwise limited playback performance
 - ~~bad (playback, seeking) performance with large resolution streams~~
 - ~~seeking can be slow (is there better way of dropping packets?)~~
 - ~~depending on the specific stream, seeking can fail and mess up playback/seekbar (something to do with dts?)~~
 - ~~no audio playback~~

## About this copy

This is a copy of <https://github.com/n00kii/egui-video> as pinned by gossip at
revision `a6f335c` of the `mikedilger` fork. It lives in the gossip workspace
because that snapshot makes compiling SDL from bundled sources mandatory, and
those sources do not build on current systems.

Local changes relative to that revision:

- Use the SDL2 installed on the system, as the install instructions of gossip
  describe, instead of compiling the sources bundled in the `sdl2` crate.
- Drop the example, which brought its own workspace.
- Depend on `ffmpeg-the-third` 6, which supports FFmpeg 5.1 to 9.0, instead of
  the `ffmpeg-next` fork pinned by that revision. That fork still includes a header
  that FFmpeg 8 removed, so it cannot generate its bindings against current FFmpeg.
  The video scaler is built for each frame instead of being kept in the streamer,
  because the new binding does not let it move between threads.
- Depend on `ringbuf` 0.5.3 or newer (RUSTSEC-2026-0293).
- Replace the `timer` and `chrono` crates (both unmaintained) with a small
  thread-based repeater and `std::time`.
