# Third-party notices

Djie Cast itself is released under the [MIT License](LICENSE). The apps bundle the
following third-party software, each under its own license.

## macOS app

| Component | License | Where the license text ships |
|---|---|---|
| [scrcpy](https://github.com/Genymobile/scrcpy) and adb (Android platform-tools) | Apache License 2.0 | `Contents/Resources/scrcpy/LICENSE` |
| [libtailscale](https://github.com/tailscale/libtailscale) | BSD 3-Clause | `Contents/Resources/tailscale-LICENSE` |
| [libimobiledevice](https://libimobiledevice.org) and its libraries, bundled unmodified | LGPL-2.1 | `Contents/Resources/licenses/` |
| [ideviceinstaller](https://github.com/libimobiledevice/ideviceinstaller), bundled unmodified | GPL-2.0 | `Contents/Resources/licenses/` |

Source code for libimobiledevice and ideviceinstaller is available at
https://github.com/libimobiledevice.

## Windows app

| Component | License | Where the license text ships |
|---|---|---|
| [scrcpy](https://github.com/Genymobile/scrcpy) for Windows, including adb, FFmpeg, SDL and libusb as shipped in the official scrcpy release | Apache License 2.0 (scrcpy, adb); LGPL-2.1+ (FFmpeg, libusb); zlib (SDL) | `scrcpy\LICENSE.txt` in the install folder |
| [Tauri](https://tauri.app) and its Rust dependencies | MIT / Apache-2.0 | compiled into `Djie Cast.exe` |
