<p align="center">
  <img src="https://raw.githubusercontent.com/tung1883/stegosaur/main/assets/stegosaur.png" width="170" alt="Stegosaur logo: a small green stegosaurus">
</p>

<h1 align="center">Stegosaur</h1>

<p align="center">Hide files inside images, audio and text. Protect them with a passphrase.</p>

---

<p align="center">
  <img src="https://raw.githubusercontent.com/tung1883/stegosaur/main/assets/desktop.png" width="720" alt="Stegosaur desktop app, Hide tab, with sample cover files">
</p>

---

## 1 Description

Stegosaur hides a secret file inside another file. The other file is the cover. Stegosaur encrypts the secret first. A person cannot see a difference in the cover.

Stegosaur has four programs:

| Program | Name | Use |
|---|---|---|
| Command line | `stegosaur` | Scripts and automation |
| Terminal app | `stegosaur-tui` | Menus in a terminal |
| Desktop app | `stegosaur-desktop` | Windows, with a picture preview |
| Library | `stegosaur` (Rust crate) | Your own programs |

All four programs use the same code. A file made by one program opens in the other programs.

### 1.1 Supported covers

| Type | Formats |
|---|---|
| Image | PNG, BMP, TIFF, WebP (lossless only), PPM, JPEG |
| Audio | WAV (16-bit), FLAC |
| Text | Generated English-like text |

> **NOTE:** Stegosaur does not accept lossy formats such as MP3 or HEIC. A lossy format changes the data and destroys the secret.

### 1.2 Features

- **One file, one passphrase.** Hide one file. Open it with one passphrase.
- **Hidden layout.** Hide two files with two passphrases. Each passphrase opens only its own file.
- **Split and join.** Split one secret into N shares. Hide each share in a different cover. Any K shares rebuild the secret. Fewer than K shares give no information.
- **Cover text.** Turn a secret into text that reads like a log file or other plain English-like text.
- **Bulk recovery.** Give Stegosaur a folder and a list of passphrases. Stegosaur finds and recovers all secrets.
- **Many files.** Hide each file in its own cover. If there are more files than covers, Stegosaur uses the covers again. It never changes the original cover.
- **Extra room.** If a cover is too small, Stegosaur puts the remaining data in an encrypted block at the end of the file. This works for PNG, BMP and WAV.
- **Original names.** Stegosaur keeps the name of the hidden file. A recovered file has its own name again.
- **Stop.** Push **Stop** in the desktop app to stop a job. No incomplete file stays.
- **Keyed file names.** Stegosaur gives each new file a usual name: a camera photo (`IMG_123456.png`) or a recording (`Voice 654321.wav`). On the command line, use `stegosaur tag-name`.
- **JPEG support.** Stegosaur changes the compressed coefficients of the JPEG. It keeps a progressive JPEG progressive.
- **Detectability check.** Stegosaur measures how easy it is to find your secret. The desktop app shows this before you save.

### 1.3 How it works

1. Stegosaur makes a key from your passphrase with scrypt.
2. Stegosaur encrypts the secret with ChaCha20-Poly1305.
3. Stegosaur adds Reed-Solomon error-correction bytes.
4. Stegosaur chooses the places to change from the key. The places look random.
5. Stegosaur changes the least significant bits of the cover with LSB matching (plus or minus 1).
6. For JPEG, Stegosaur uses a syndrome-trellis code. The code changes as few coefficients as possible, and selects those with the lowest cost.

An incorrect passphrase gives the same result as a file with no secret. This is intentional.

---

## 2 Installation

### 2.1 Requirements

- Rust 1.88 or later (get it from <https://rustup.rs>)
- For the desktop app on Windows: Microsoft WebView2

### 2.2 Build

1. Download the source code.
2. Go to the project folder.
3. Run the command for the program that you need.

```
cargo build --release                       # command line
cargo build --release -p stegosaur-tui      # terminal app
cargo build --release -p stegosaur-desktop  # desktop app
```

The programs are in `target/release/`.

---

## 3 Operation

### 3.1 Hide a file

1. Run this command:

   ```
   stegosaur embed photo.png out.png --data secret.pdf
   ```

2. When Stegosaur asks for the passphrase, type it.
3. If the cover is too small, add `--extra-room`. The output must be PNG, BMP or WAV.

   ```
   stegosaur embed small.png out.png --data big.mp4 --extra-room
   ```

### 3.2 Recover a file

```
stegosaur extract out.png --out recovered.pdf
```

`extract` also reads the extra block.

### 3.3 Hide two files with two passphrases

```
stegosaur hidden-embed photo.png out.png \
  --public-data first.pdf --public-pass "first phrase" \
  --hidden-data second.pdf --hidden-pass "second phrase"
stegosaur hidden-extract out.png --out result.pdf --pass "second phrase"
```

### 3.4 Split a secret

1. Split the secret across 3 covers. Any 2 covers recover it.

   ```
   stegosaur split --secret key.bin --k 2 --out-dir shares/ a.png b.png c.png
   ```

2. The share files keep the names of the covers. To recover, give any 2 of them to `join`.

   ```
   stegosaur join --out key.bin shares/a.png shares/c.png
   ```

### 3.5 Recover everything in a folder

1. Write each passphrase on its own line in `passphrases.txt`.
2. Run this command:

   ```
   stegosaur recover my-folder --pass-file passphrases.txt
   ```

3. Read the table. Find the recovered files in `my-folder/recovered/`.

Stegosaur does not overwrite files. The `--recursive` option includes subfolders. The `--names-only` option is faster. With this option, Stegosaur uses a passphrase only on files that have its tag in their name.

### 3.6 Check the detectability of a file

```
stegosaur analyze out.png
```

### 3.7 Use the desktop app

1. Start `stegosaur-desktop`.
2. Click a tab: **Hide**, **Reveal** or **Analyze**.
3. Add files with the buttons, or drag them to a list. In **Hide**, you can also type a message.
4. Type the passphrase. Set the options on the right side.
5. Click the button at the bottom. During a job, the button shows **Stop**.

Stegosaur chooses the layout from your files:

| Files | Covers | Result |
|---|---|---|
| 1 | 1 | One file in one cover. |
| 1 | 2 or more | The file is split across the covers. |
| 2 or more | 1 or more | Each file goes in its own cover. If necessary, Stegosaur uses a cover again. |

To sort a list, click a column heading. To reverse the order, click it again.

### 3.8 Use the terminal app

Start `stegosaur-tui` in the folder that contains your files. It has four screens. You can get to each file in the folder with one key.

<p align="center">
  <img src="assets/steg-tui.png" width="720" alt="Stegosaur terminal app, Hide tab, in a terminal window">
</p>

| Key | Function |
|---|---|
| `Tab` | Go to the next field. |
| Arrow keys | Change a value. |
| `1` to `4` | Go to a different screen. |
| `?` | Show the keys. |
| `Ctrl+Q` | Stop the program. |

---

## 4 Performance

Test computer: AMD Ryzen 5 5600H, release build. Payload: half of the capacity.

| Image size | Capacity | Hide | Recover | Detector scan |
|---|---|---|---|---|
| 1 MP | 343 KB | 112 ms | 93 ms | 31 ms |
| 4 MP | 1.4 MB | 308 ms | 244 ms | 136 ms |
| 8 MP | 2.7 MB | 582 ms | 447 ms | 235 ms |
| 24 MP | 8.2 MB | 2.1 s | 1.8 s | 721 ms |

- Key derivation (scrypt) takes about 53 ms for each file.
- The Hidden layout on an 8 MP image takes 171 ms to hide and 80 ms to recover.
- A 24 MP JPEG takes about 320 ms to read, 680 ms to hide, 300 ms to write and 260 ms to recover.
- Bulk recovery of 12 files with 5 passphrases takes 1.7 s.

To do the test again, run `cargo run --release --example bench`.

### 4.1 Compared with other Rust libraries

Same computer, `cargo bench`.

| Operation | Stegosaur | Other library |
|---|---|---|
| Reed-Solomon encode, one block (223 data, 32 parity) | 1.3 µs | `reed-solomon` 0.2: 7.5 µs |
| Reed-Solomon decode, 8 errors | 8.5 µs | `reed-solomon` 0.2: 53 µs |
| Secret sharing, split 16 KB (3 of 5) | 87 µs | `sharks`: 1.1 ms |
| Secret sharing, combine 16 KB | 20 µs | `sharks`: 654 µs |
| Hide 8 KB in a 512x512 image, fast test key | 1.3 ms | `steganography` 1.0.2: 1.5 ms, without encryption |
| Recover it | 0.71 ms | `steganography` 1.0.2: 0.65 ms, without encryption |

The last two rows do not compare the same work. Stegosaur encrypts the data and uses the key to select the places. The other library writes the data into the transparency channel. With the normal key settings, key derivation adds about 55 ms.

---

## 5 Comparison with other tools

| Tool | Covers | Encryption | Hidden second file | Split secrets | Detectability check |
|---|---|---|---|---|---|
| **Stegosaur** | PNG, BMP, TIFF, WebP, PPM, JPEG, WAV, FLAC, text | ChaCha20-Poly1305, scrypt | Yes | Yes | Yes |
| Steghide | JPEG, BMP, WAV, AU | Yes | No | No | No |
| OpenStego | PNG, BMP and others | Optional | No | No | No |
| OutGuess | JPEG, PNM | No | No | No | No |
| F5 | JPEG | Weak | No | No | No |
| zsteg, StegSolve | PNG, BMP | Not applicable | Not applicable | Not applicable | Detection only |

The data in this table comes from the public documentation of each tool. Before you use a tool, do a check of its current version.

Important differences:

- Steghide is old. The tool Stegseek can quickly find weak Steghide passphrases.
- Stegosaur uses a memory-hard key derivation. Thus an attacker can test only a small number of passphrases each second.
- For small payloads in JPEG files, Stegosaur uses a modern method that decreases distortion. At 10% of the capacity it changes about half as many coefficients as plain matching. The cost of the changes is about 50 times less.

---

## 6 Limits

> **CAUTION:** Do not think that a low score makes a file safe. Some detectors can find the secret.

- The built-in detectors are classical (chi-square, RS, SPA, and a calibrated-histogram test for JPEG). A modern machine-learning detector can find more secrets.
- The JPEG detector cannot find a payload that is less than approximately 20% of the capacity.
- No external person did an audit of Stegosaur. Do not use it for data if a failure can cause harm.
- Do not change the size or the format of a file that contains a secret, and do not save it again. Many chat and photo services compress images again. This destroys the secret.
- Keep the passphrase. No person can recover it.
- Extra room makes the new file larger. A tool that shows the parts of a file can find the extra block.
- An old version of Stegosaur shows the stored file name as part of the file.
- Use a cover that you did not publish. An attacker can compare your file with a public photo.
- Bulk recovery cannot find the difference between a file with no secret and a file with a missing passphrase.

---

## 7 Tests

Run `cargo test --workspace --release`.

## 8 License

Stegosaur has two licenses. You can select one of them:

- [MIT](LICENSE-MIT)
- [Apache-2.0](LICENSE-APACHE)
