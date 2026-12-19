# Slør

![Slør](screenshot.avif)

A lightweight, high-fidelity audio player for Linux, designed to be
simple and direct. Slør means "veil" in Faroese.

Made for listening by folders: open an album folder and play.
No giant library, no accounts, no noise.

## Features

- Folder-based browsing, one album per folder
- Album cover with a colored shadow made from the cover itself
- Real file information: format, bit depth, sample rate, and
  LOSSLESS or LOSSY, exactly as the file is
- Embedded lyrics when the file has them, nothing invented
- Remembers your last folder, volume, Shuffle and Repeat
- Fast folder opening with a local cache (fjall)
- FLAC, MP3, M4A/AAC, OGG, WAV and more

## Install

Download slor_1.0.0_amd64.deb from
[Releases](https://github.com/SSOROZCO/Slor/releases) and install it:

    sudo apt install ./slor_1.0.0_amd64.deb

## Build from source

You need Rust, Qt 6 and the QML modules:

    sudo apt install qt6-base-dev qt6-declarative-dev qml6-module-qtquick qml6-module-qtquick-controls qml6-module-qtquick-dialogs qml6-module-qtquick-effects qml6-module-qtquick-layouts qml6-module-qtquick-window qt6-svg-plugins libasound2-dev
    git clone https://github.com/SSOROZCO/Slor.git
    cd Slor
    QMAKE=$(command -v qmake6) cargo run --release

## Credits

Playback engine based on
[slix-player](https://github.com/cetra3/slix-player) by cetra3.

Technologies: [Rust](https://www.rust-lang.org) ·
[Qt 6 / QML](https://www.qt.io) ·
[rodio](https://github.com/RustAudio/rodio) ·
[Symphonia](https://github.com/pdeljanov/Symphonia) ·
[fjall](https://github.com/fjall-rs/fjall)

Maintained by [Sergio Sebastián Orozco](https://github.com/SSOROZCO).

## License

[AGPL-3.0](LICENSE.md)
