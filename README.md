# Wakker

Keeps your laptop awake, or rather prevents it from going to sleep.

To run it, either build it yourself:
```shell
cargo run
```

Or install it as a desktop application on ubuntu:

```shell
./install-wakker-ubuntu.sh
```

and run it as an application (also as `wakker` from the CLI)

Don't like it? Uninstall with the uninstall script.

## About

This is a hobby project to learn Rust. Additionally, I had been running into laptop-sleeping issues while vibecoding 
unrelated things, and got annoyed remembering how to stop my laptop from falling asleep.

Uses [egui](https://docs.rs/egui/latest/egui/) for the GUI, and [keepawake](https://docs.rs/keepawake/latest/keepawake/) 
to keep your device awake.

## Credits

The pixel art (app icons and the `sleepless.gif` animation) was generated with [PixelLab](https://pixellab.ai/). 

## License

MIT, see [LICENSE](LICENSE).
