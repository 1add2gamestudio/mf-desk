# ManfenDesk（满分AI远程控制）

ManfenDesk is a remote desktop application: it lets you view and control
another computer, transfer files and tunnel TCP connections over the
network, across Windows, macOS and Android.

It is a modified version of [RustDesk](https://github.com/rustdesk/rustdesk),
developed by 1add2 APP Studio (一加二工作室). It is **not** the RustDesk
project, and is not affiliated with or endorsed by it. See
[Relationship with RustDesk](#relationship-with-rustdesk) below.

> [!NOTE]
> Status: work in progress. There is no public download yet. The builds
> described below are unsigned internal test builds. The website
> https://desk.1add2.com is planned and has no content at the moment.

## Contents

- [What it does](#what-it-does)
- [Relationship with RustDesk](#relationship-with-rustdesk)
- [License and attribution](#license-and-attribution)
- [许可证与归属](#许可证与归属)
- [Building from source](#building-from-source)
- [Project structure](#project-structure)
- [Server component](#server-component)
- [Disclaimer](#disclaimer)

## What it does

ManfenDesk inherits the feature set of the RustDesk client. The following
is summarised from what the upstream repository itself documents (the
"File Structure" section of the upstream RustDesk README and the
screenshot captions in it, AGPL-3.0):

- Remote desktop control. The client talks to an ID/relay server and
  then waits for a direct (TCP hole punching) or a relayed connection
  (`src/rendezvous_mediator.rs`).
- File transfer (`libs/base`: file-system functions for file transfer;
  `libs/clipboard`: file copy and paste).
- TCP tunnelling.
- Desktop and mobile clients (Flutter, in `flutter/`), with a Rust core
  that provides the audio, clipboard, input and video services
  (`src/server`).

These are the capabilities of the code base. Which of them have been
verified in a ManfenDesk build is another matter: so far only build
metadata has been inspected, not the running features.

Differences from upstream in this repository:

- Product name, logo and package identifier: ManfenDesk,
  `com.oneaddtwo.manfendesk`, URL scheme `manfendesk://`.
- The default ID/relay servers are the ones operated by 1add2 APP Studio
  (`id-hk.desk.1add2.com`, `id-us.desk.1add2.com`,
  `id-uk.desk.1add2.com`, `id-kr.desk.1add2.com`), and the endpoint
  constants that pointed at rustdesk.com were replaced.
- The automatic heartbeat, system-info and device-info upload loop is
  disabled (see `start_hbbs_sync` in `src/hbbs_http/sync.rs`).
- The software update check fetches `https://desk.1add2.com/version.json`
  (a plain GET with no device fingerprint; see
  `libs/hbb_common/src/version_info.rs` and `docs/更新检查说明.md`).
- The `hbb_common` submodule is vendored into `libs/hbb_common` (there
  are no git submodules any more).
- The CI builds a smaller set of platforms (see below).

Platforms:

| Phase | Platform | Build target |
| --- | --- | --- |
| Phase 1 | Windows | x86_64: installer (MSI) and portable |
| Phase 1 | macOS | arm64: `.dmg` |
| Phase 1 | Android | arm64-v8a and armeabi-v7a: `.apk` |
| Phase 2 | Linux | deb (x86_64) |
| Phase 2 | iOS | not yet wired to produce an IPA |

Phase-1 builds that include all of the changes above have been produced by
CI and their metadata inspected; they have **not** yet been installed and
tested end to end. Phase-2 builds are kept in the workflow but are off by
default. No Linux or iOS packages are provided at present.

## Relationship with RustDesk

This repository is a fork of the RustDesk client repository at
https://github.com/rustdesk/rustdesk , based on upstream commit
`621cace69651f9b4ad4651bc053ab484d2d96ed2` (2026-12-01). The modifications
made by 1add2 APP Studio are copyright (c) 2026 1add2 APP Studio and are
released under the same license as upstream, AGPL-3.0.

What upstream says about its own licensing, as found at that commit: the
root `LICENCE` file is the standard GNU AGPL v3 text (this repository
keeps that file unchanged, under the same name), and upstream's Flatpak
metadata (`flatpak/com.rustdesk.RustDesk.metainfo.xml` in upstream; here
renamed to `flatpak/com.oneaddtwo.manfendesk.metainfo.xml`) declares
`AGPL-3.0-only`. The upstream source files carry no per-file license
headers. No "or later" grant appears in the upstream client repository,
which is why this project states the license as version 3.

The only upstream notice this repository does not carry verbatim is the
"legal copyright" string of the Windows executables and the macOS app
bundle, which upstream sets to "Copyright © 2026 Purslane Tech Pte. Ltd.
All rights reserved." and this project sets to "Copyright © 2026 1add2
APP Studio. Based on RustDesk (AGPL-3.0)." Both texts and the files
concerned are recorded in [NOTICE](NOTICE), section 1.

"RustDesk" and the RustDesk logo are trademarks of their respective
owners. Purslane Tech Pte. Ltd. is named in upstream's own files as the
operator of the RustDesk website. The AGPL does not grant trademark
rights, and this project claims none: ManfenDesk does not use the RustDesk
name or icon as its product name or icon.

Some upstream material is retained inside the repository where it is not
part of the shipped product (for example the translated upstream READMEs
under `docs/README-*.md`, which still describe RustDesk). See
[Project structure](#project-structure).

## License and attribution

ManfenDesk is a modified version of
[RustDesk](https://github.com/rustdesk/rustdesk), developed by
1add2 APP Studio. It is not affiliated with or endorsed by the RustDesk
project.

This program is licensed under the GNU Affero General Public License,
version 3. See [LICENCE](LICENCE) for the full text and [NOTICE](NOTICE)
for attribution and third-party components.

### Source code

The complete corresponding source code, including our modifications, is
available at https://github.com/1add2gamestudio/mf-desk . Every binary we
release is built from a tag or commit in that repository, and the release
notes name it, so that the complete corresponding source code of each
released version can be obtained from the same repository. If you receive
a binary from us, you are entitled to the source of that exact version.
If you modify this program and let others interact with it over a network,
the AGPL requires you to offer them the source of your modified version as
well.

### Trademarks

"RustDesk" and its logo are trademarks of their owners and are not
licensed under the AGPL. This project does not use them in its
distributed form.

## 许可证与归属

满分AI远程控制（客户端，ManfenDesk）由一加二工作室（1add2 APP Studio）基于
[RustDesk](https://github.com/rustdesk/rustdesk) 修改而来，与 RustDesk 项目
没有隶属或背书关系。

本程序按 GNU Affero 通用公共许可证第 3 版（AGPL-3.0）授权，全文见
[LICENCE](LICENCE)，归属与第三方组件见 [NOTICE](NOTICE)。

### 源码获取

包含我们全部修改的完整对应源码公开在
https://github.com/1add2gamestudio/mf-desk 。我们发布的每个安装包都由该仓库的
某个标签或提交构建，发布说明里写明对应的标签或提交，按它即可取得该版本的完整
对应源码。你从我们这里拿到二进制文件，就有权取得该版本对应的源码。如果你修改了
本程序并让他人通过网络使用，AGPL 要求你同样向他们提供修改后的源码。

### 商标

"RustDesk" 名称与图标属其权利人，不在 AGPL 授权范围内，本项目对外分发的版本
不使用它们。

## Building from source

The reference build is the GitHub Actions workflow in
`.github/workflows/flutter-build.yml`. It is the only build that has been
run for the phase-1 platforms; the notes below describe what it does, so
that a local build follows the same steps. Tool versions are pinned in the
workflow's `env:` block and are repeated here for convenience: if they
disagree, the workflow is right.

### Prerequisites

| Tool | Windows x64 | macOS arm64 | Android |
| --- | --- | --- | --- |
| Rust | 1.75 | 1.81 (`MAC_RUST_VERSION`) | 1.75 |
| Flutter | 3.24.5 | 3.44.9 (`FLUTTER_MACOS_ARM_VERSION`), plus the patches below | 3.24.5 |
| vcpkg | commit `9e593bb18ea69cc5095e012465dcd675a822ed0d` | same | same |
| vcpkg triplet | `x64-windows-static` | `arm64-osx` | `arm64-android` / `arm-neon-android` |
| Other | LLVM 15.0.6; Visual Studio with C++ workload (runner image `windows-2022`) | Xcode; `brew install llvm create-dmg pkg-config gnu-sed`; NASM 2.16.x (not 3.x) | NDK r28c; `cargo-ndk` 3.1.2; JDK 17; Ubuntu 24.04 packages listed in the workflow |

The repository has **no git submodules**, so a plain `git clone` is
enough:

```sh
git clone https://github.com/1add2gamestudio/mf-desk
cd mf-desk
```

Set `VCPKG_ROOT` to your vcpkg checkout, checked out at the commit above
(see `vcpkg.json`; the overlay ports in `res/vcpkg` and triplets in
`res/vcpkg-triplets` are used automatically).

### Step 1: generate the Flutter/Rust bridge (required)

The files `src/bridge_generated.rs`, `src/bridge_generated.io.rs`,
`flutter/lib/generated_bridge.dart`,
`flutter/lib/generated_bridge.freezed.dart` and
`flutter/macos/Runner/bridge_generated.h` are **not committed** (they are
in `.gitignore`). Without them nothing builds. The `generate-bridge` job
in `.github/workflows/bridge.yml` does this with:

```sh
cargo install cargo-expand --version 1.0.95 --locked
cargo install flutter_rust_bridge_codegen --version 1.80.1 --features "uuid" --locked
cd flutter && flutter pub get --enforce-lockfile && cd ..
~/.cargo/bin/flutter_rust_bridge_codegen \
  --rust-input ./src/flutter_ffi.rs \
  --dart-output ./flutter/lib/generated_bridge.dart \
  --c-output ./flutter/macos/Runner/bridge_generated.h
cp ./flutter/macos/Runner/bridge_generated.h ./flutter/ios/Runner/bridge_generated.h
```

The CI generates the bridge with Flutter 3.22.3, applying
`.github/patches/flutter_3.22_bridge_pubspec.lock.diff` first; the
macOS arm64 build uses a second bridge generated with Flutter 3.44.9. See
`bridge.yml` for the exact steps and for how the lock file is adapted for
each Flutter version.

### Step 2: patch Flutter and fetch packages

The committed sources are for Flutter 3.24.5. Each platform applies small
patches to the Flutter SDK before building; these are in `.github/patches/`
and must be applied to the Flutter installation on your machine:

- Windows x64 and Android (3.24.5): `flutter_3.24.4_dropdown_menu_enableFilter.diff`.
- macOS arm64 (3.44.9): run
  `bash .github/patches/apply_flutter_3.44_source_patches.sh` (needs GNU
  `sed`), and `flutter config --no-enable-swift-package-manager`.

Then in `flutter/`:

```sh
flutter pub get --enforce-lockfile
```

### Step 3: install the native libraries with vcpkg

The manifest is `vcpkg.json` at the repository root. Install for the
triplet of the target:

```sh
# Windows x64
$VCPKG_ROOT/vcpkg install --triplet x64-windows-static --x-install-root="$VCPKG_ROOT/installed"
# macOS arm64
$VCPKG_ROOT/vcpkg install --x-install-root="$VCPKG_ROOT/installed"
# Android (arm64-v8a or armeabi-v7a); needs ANDROID_NDK_HOME and VCPKG_ROOT
./flutter/build_android_deps.sh arm64-v8a
```

The native libraries involved are libvpx, libyuv, opus, aom, ffmpeg,
libjpeg-turbo and others listed in the manifest.

### Step 4: build

**Windows x64** (run from the repository root, in a shell that has
`VCPKG_ROOT` set; produced by the job `build-for-windows-flutter`):

```sh
python3 .\build.py --portable --flutter --skip-portable-pack --hwcodec --vram
```

The output is in `flutter/build/windows/x64/runner/Release/`. Building the
MSI additionally needs the helper DLL from
`rustdesk-org/RustDeskTempTopMostWindow` and the printer driver and
virtual-display driver packages; see the workflow for the exact sources
and the SHA-256 values they are checked against.

**macOS arm64** (job `build-for-macOS`; produced as an unsigned `.dmg`):

```sh
./build.py --flutter --hwcodec --unix-file-copy-paste --screencapturekit
```

The app is written to `flutter/build/macos/Build/Products/Release/ManfenDesk.app`.
The workflow lowers the deployment target to macOS 12.3 first (it edits
`build.py`, `flutter/macos/Podfile`, `Cargo.toml` and
`flutter/macos/Runner.xcodeproj/project.pbxproj`); apply the same edits if
you need that minimum version.

**Android** (job `build-rustdesk-android`; needs `ANDROID_NDK_HOME` and
`ANDROID_NDK_ROOT`):

```sh
rustup target add aarch64-linux-android
cargo install cargo-ndk --version 3.1.2 --locked
./flutter/ndk_arm64.sh            # or ./flutter/ndk_arm.sh for armeabi-v7a
mkdir -p ./flutter/android/app/src/main/jniLibs/arm64-v8a
cp ./target/aarch64-linux-android/release/liblibrustdesk.so \
   ./flutter/android/app/src/main/jniLibs/arm64-v8a/librustdesk.so
cp "$ANDROID_NDK_HOME"/toolchains/llvm/prebuilt/*/sysroot/usr/lib/aarch64-linux-android/lib++_shared.so \
   ./flutter/android/app/src/main/jniLibs/arm64-v8a/
cd flutter && flutter build apk --release --target-platform android-arm64 --split-per-abi
```

Signing is optional at every step: the workflow skips signing when its
secrets are not configured. An "unsigned" Android build is signed with the
debug key and is meant for internal testing only.

### Not covered here

- The Sciter-based UI (`src/ui`) is deprecated upstream and is not what
  phase 1 ships. The root `Dockerfile` and `entrypoint.sh` are inherited
  from upstream and describe that Sciter build; they have not been
  adapted or tested for ManfenDesk.
- Linux (deb) and iOS builds exist in the workflow behind the
  `build-linux` / `build-ios` manual inputs only. They are phase 2 and
  have not been validated.
- Local builds have not been exercised on every platform; the CI is the
  reference. If a step here and the workflow disagree, please follow the
  workflow and report the difference.

## Project structure

The layout is inherited from RustDesk. The description below is adapted
from the upstream RustDesk README (AGPL-3.0), with this project's changes
noted.

| Path | What it is |
| --- | --- |
| `libs/hbb_common` | Config, TCP/UDP wrappers and other utilities shared with the server. Upstream keeps this as a submodule of `rustdesk/hbb_common`; here it is vendored into the repository (see `docs/子模块并入说明.md`), with local changes to the default servers and product name. |
| `libs/base` | Protobuf, file-system functions for file transfer, keyboard and platform code used only by this app. |
| `libs/scrap` | Screen capture and video codecs. |
| `libs/enigo` | Platform-specific keyboard/mouse control. |
| `libs/clipboard` | File copy and paste for Windows, Linux and macOS. |
| `libs/portable` | Windows portable self-extractor. |
| `libs/remote_printer` | Remote printer setup (Windows). |
| `libs/virtual_display` | Virtual display driver setup (Windows). |
| `libs/libxdo-sys-stub` | Runtime-loading wrapper for libxdo (Linux). |
| `src/` | The Rust core: `src/server` (audio, clipboard, input and video services, network connections), `src/client.rs` (start a peer connection), `src/rendezvous_mediator.rs` (talks to the ID/relay server and waits for a direct or relayed connection), `src/platform` (platform-specific code). `src/ui` is the obsolete Sciter UI. |
| `src/lang/` | UI translations. |
| `flutter/` | Flutter code for desktop and mobile. |
| `res/` | Icons and their sources (`res/ICONS.md`), platform packaging (MSI, deb, rpm, flatpak, AppImage), vcpkg overlay ports. |
| `build.py` | Build script that drives cargo and flutter for each platform. |
| `vcpkg.json` | Manifest of the native libraries built with vcpkg. |
| `docs/` | Documents of this project (Chinese file names) and documents inherited from upstream (see below). |
| `.github/workflows/` | `flutter-build.yml` (the build), `bridge.yml` (bridge generation), `third-party-RustDeskTempTopMostWindow.yml` (helper DLL), plus two upstream workflows kept as they are (`clear-cache.yml`, `update-webpki-roots.yml`). |
| `LICENCE`, `NOTICE` | License text and attribution notice. |

Documents under `docs/` with uppercase ASCII names (`README-*.md`,
`CONTRIBUTING*.md`, `CODE_OF_CONDUCT*.md`, `SECURITY*.md`) are the
upstream RustDesk documents, kept unchanged. They describe RustDesk, its
community, its servers and its download channels, none of which apply to
ManfenDesk. Likewise `res/logo.svg`, `res/logo-header.svg`,
`res/design.svg`, `res/rustdesk-banner.svg` and
`res/rustdesk-server-pro-ar.svg` are upstream artwork that is not used by
the ManfenDesk build.

## Server component

ManfenDesk needs an ID/rendezvous server (`hbbs`) and a relay server
(`hbbr`). The matching server, a modified version of RustDesk Server under
AGPL-3.0, is at https://github.com/1add2gamestudio/mf-server . The client
is configured by default to use the servers operated by 1add2 APP Studio,
and can be pointed at a self-hosted server instead.

## Disclaimer

This software is licensed under the GNU Affero General Public License
version 3 and comes WITHOUT ANY WARRANTY; without even the implied
warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See
[LICENCE](LICENCE).

The software is provided for connecting to computers that you own or have
permission to access. The developers do not condone or support any
unethical or illegal use of this software. Misuse, such as unauthorized
access, control or invasion of privacy, is strictly against our
guidelines. The authors are not responsible for any misuse of the
application. (This paragraph is adapted from the misuse disclaimer in the
upstream RustDesk README, AGPL-3.0.)

No trademark search has been carried out for the names "ManfenDesk" and
"满分AI远程控制".
