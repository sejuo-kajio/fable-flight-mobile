# Fable Flight Mobile — build corrigé Mali (Sejuo-Kajio)

Base : sources **v1.0.14** du fork [maxi000q/fable-flight-mobile](https://github.com/maxi000q/fable-flight-mobile) (MIT), lui-même portage natif Android du simulateur open source [FableFlightTeam/FableFlight](https://github.com/FableFlightTeam/FableFlight) (MIT). Merci aux deux projets.

Correctifs de ce build (v1.0.19, d'après le `last_run.log` réel de la v1.0.18 sur Lenovo TB336FU / Mali-G57 MC2) :
- **Le menu s'affiche sans compiler le shader avion** : en v1.0.18 le démarrage allait jusqu'à 24 pipelines, puis le processus mourait en silence sur la compilation du module `obj` (~240 Ko de WGSL d'un bloc : common + plane + deck 747 + pit F/A-18). Aucune erreur, aucun retry possible. Le démarrage ne compile plus aucune pipeline avion.
- **Module avion scindé et élagué** : base (tous avions sauf 747/Hornet, ~124 Ko), deck 747 (~194 Ko) et pit F/A-18 (~169 Ko) sont des modules séparés, chacun élagué des fonctions mortes et d'un `common.wgsl` réduit aux fonctions d'éclairage utilisées ; glass (~64 Ko) et shadow (~16 Ko) sont leurs propres modules. Chaque pipeline se compile paresseusement, une par frame de vol, seulement pour l'avion piloté.
- **Marqueur de compilation persistant** : avant chaque compilation avion, un marqueur nomme la pipeline ; si le driver tue le processus, le run suivant démarre avec cette pipeline coupée (repli base pour deck/pit) et le dit dans le log, au lieu de mourir au même endroit.

Correctifs du build précédent (v1.0.18, d'après le `last_run.log` réel de la v1.0.17) :
- **Panic `Mismatched pop_error_scope` corrigé** : les deux guards d'erreur de démarrage étaient tenus dans un tuple, droppé dans le mauvais ordre dès qu'un bloc sortait en erreur (le device lost à la pipeline `obj`) — le panic masquait la vraie erreur. Ils vivent maintenant dans une struct qui pop en ordre inverse, y compris en unwind.
- **Device lost = arrêt immédiat et nommé** : plus de « pipeline up » loggée après une perte de device, plus aucune création sur un device mort (fail-fast avant chaque pipeline), et une erreur de validation ne marque plus le device comme perdu.
- **Effets coupés = zéro pipeline créée** : nuages/ombres de nuages/ao/taa/logo/fx/fluid éteints clonent deux pipelines dummy uniques au lieu de créer ~31 pipelines noop dans le burst de démarrage. Un seul module noop partagé.
- **Retry réellement plus petit** : chaque tentative descend d'un tier (échelle, shadow map, matériaux, masque photo), et une perte à `obj` coupe ses variantes (shadow/solid/glass) aux tentatives suivantes et aux runs suivants (blacklist).
- **Échec visible** : frame rouge sombre présentée si le démarrage échoue, cause exacte dans `last_run.log` (flushé à chaque ligne, miroir `Android/media/com.sejuokajio.fableflight/last_run.log`).

Correctifs du build précédent (v1.0.17) :
- **Cause du crash v1.0.15/v1.0.16 trouvée et corrigée** : le module shader « noop » des effets coupés ne définissait pas l'entry point `vs_full` que 9 pipelines plein écran demandaient même effet éteint. Sur le profil Mali réduit, ces 9 pipelines étaient invalides, les 4 tentatives de démarrage échouaient en validation, et l'app sortait sur écran noir. `src/shaders/noop.wgsl` définit maintenant `vs`, `vs_full`, `fs`, `cs`, avec un test qui verrouille la liste. Les modules des effets éteints (nuages/ao/taa/particules/fluid) ne sont plus assemblés ni compilés au démarrage.
- Démarrage **non bloquant** : le thread d'événements Android n'attend plus la fin de l'initialisation (cause de l'écran noir + « ne répond plus » sur Lenovo Dimensity 6300 / Mali-G57).
- **Profil Mali réduit d'emblée** (nuages/fx/ao/taa/logo coupés au démarrage, échelle de rendu 0.30, allocations réduites, mémoire théorique ~109 Mio avant première frame).
- Package propre `com.sejuokajio.fableflight`, signature propre générée en CI (jamais la clé publique du fork amont). Conséquence : les mises à jour peuvent exiger une désinstallation tant qu'une clé stable n'est pas stockée en secret.
- **Assets** : les fichiers binaires (modèles, audio, polices, icône, 78 Mo) ne sont pas committés ici. Le CI les récupère depuis les sources publiques v1.0.14 du fork amont, épinglées par sha256 (`.github/fetch-assets.sh`), et les embarque tels quels. Pour un build local, lance d'abord `bash .github/fetch-assets.sh`.
- Journal de démarrage conservé : `Android/data/com.sejuokajio.fableflight/files/last_run.log`.

Le reste du README ci-dessous est celui du fork amont v1.0.14.

---

<div align="center">

# Fable Flight Mobile

### FableFlight for Android — full touch controls, tuned for phones and tablets

An open-world flight simulator built in pure Rust, now flying on Android. Explore the skies with real-world weather, live air traffic, and an immersive open-world flying experience — with your thumbs.

*A mobile port of [Rolandjg/fableflight](https://github.com/Rolandjg/fableflight), kept in sync with the desktop game.*

<br>

[![Rust](https://img.shields.io/badge/Rust-CE422B?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Android](https://img.shields.io/badge/Android-3DDC84?style=for-the-badge&logo=android&logoColor=white)](https://developer.android.com)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg?style=for-the-badge)](LICENSE)

</div>

## What this fork adds

**Full mobile controls** — a complete touch flight deck, drawn over the 3D view:

- A **virtual stick** that grows wherever your left thumb lands (pitch and roll), with a generous grab zone so it is always in reach
- A **rudder slider** along the bottom right, with a centre notch so it springs back to neutral
- A **throttle lever** on the left edge — set the power outright, like a real quadrant
- **Action buttons** under the right thumb: gear, flaps up/down, camera, flight panel, parking brake, pause
- **Brake and starter tabs** (hold to apply), for short-field landings and cold starts
- **Look anywhere**: a second finger on the upper screen turns the view; a **pinch zooms** the camera (or the cockpit zoom)
- Every finger is tracked separately (true multi-touch), so you can fly the stick and work the throttle at the same time
- The globe and all menus work by touch: drag to spin the planet, tap to pick a spot, double-tap to start

**Mobile optimizations** — built to run well on a phone:

- A lighter default graphics profile (Low preset, 0.8 render scale, vsync on) until you raise it in Settings
- Fullscreen immersive gameplay; landscape orientation follows the sensor
- The flight-sim's tile streaming, audio and networking all run on device — nothing is cut

**Everything else is the desktop game**: the whole world, the aircraft (Cessna 172, Boeing 747, Concorde, F-22, F/A-18, SR-71, Starship…), live traffic, real weather, fuel and failures, damage — untouched.

## Install

Grab `FableFlightMobile.apk` from the [Releases](../../releases) page and sideload it (allow "install from unknown sources" if asked). Requires Android 8.0+ (API 26) on a 64-bit (arm64-v8a) phone.

## Building from source

You need the Rust toolchain and an Android NDK:

```sh
# once: add the Android target
rustup target add aarch64-linux-android

# build the Rust library (set your NDK path; API 26+)
export ANDROID_NDK_HOME=$HOME/Android/Sdk/ndk/<version>
cargo build --release --lib --target aarch64-linux-android

# assemble and sign the APK (aapt2 + apksigner from the build-tools)
cp target/aarch64-linux-android/release/libfablegame.so android-apk/jniLibs/arm64-v8a/
cd android-apk && ./build-apk.sh
```

The `android-apk/` folder in this fork holds the manifest, the icon and the packaging script; the game itself is the same code as the desktop build (`cargo run --release` still works).

## Touch layout

```
┌──────────────────────────────────────┐
│  (drag: look around)      [II] pause │
│                          [CAM] camera│
│ THR                        [MENU]    │
│ ┬┬                          [F+]     │
│ ││   stick grows where      [F-]     │
│ ││   the thumb lands        [GEAR]   │
│ ┴┴        ◉                 [PARK]   │
│      rudder ◀●▶    [BRAKE][START]    │
└──────────────────────────────────────┘
```

# Compiling (desktop)

* Install rust
```
cargo build --release
```

running
```
cargo run --release
```

# Language

The interface is in English or French. It follows the system language, can be changed in Settings (start screen or pause menu), and is remembered. For one run: `cargo run --release -- --lang fr`.

# Credits

- The original [FableFlight](https://github.com/Rolandjg/fableflight) by Rolandjg — an open-world flight sim in pure Rust, MIT licensed
- Mobile port: touch controls, Android packaging and performance tuning

# License

MIT — same as the original. See [LICENSE](LICENSE).
