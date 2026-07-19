## gba_minimal_example

A minimal example of a GBA program with no third-party crate dependencies.

### How to run
If you haven't already, install ARM Binutils. At minimum, you'll need the ARM GNU linker (arm-none-eabi-ld). You can obtain it from the [ARM website](https://developer.arm.com/tools-and-software/gnu-toolchain).

Then, if you have `mgba` in your path, you should be able to run the program by simply running `cargo run`. Otherwise, you can edit `.cargo/config.toml` to run in the emulator of your choice, or run `cargo build` and run the resulting binary as a `.elf` file in the emulator of your choice.

### How to build as a `.gba` file
Prerequisites:
- Install gbafix (perhaps through `cargo install gbafix`)
- Install ARM Binutils, including `arm-none-eabi-objcopy

```
cargo build --release
arm-none-eabi-objcopy -O binary target/thumbv4t-none-eabi/release/gba_minimal_example gba_minimal_example.gba
gbafix gba_minimal_example.gba
```

After this, you will have a `.gba` file that you can run on real hardware.
