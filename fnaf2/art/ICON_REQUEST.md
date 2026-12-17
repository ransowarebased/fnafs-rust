# Custom Icon Specification (`armored-bear-2`)

- **Reference extraction (local-only, gitignored)**:
  - `original-icon.ico` (`16, 32, 48, 256`) and `original-icon.png` (`256x256` RGBA) were extracted locally from the reference executable solely as a composition/framing reference and are excluded from version control via `.gitignore`.
- **Origin**: Original custom artwork generated via `image-generator` specifically for `fnaf2-rust` (no copyrighted assets or extracted game icons shipped or tracked).
- **Motif**: Crimson-armored ("carapaçudo") mechanical bear head with dark obsidian-and-crimson top hat, layered riveted crimson carapace plates, glowing amber circular eyes, faceted steel nose, exposed endoskeleton teeth, and bold red `"2"` in the lower-right corner.
- **Outputs in `art/`**:
  - `armored-bear-2.png`: `1024x1024` RGBA master PNG.
  - `armored-bear-2.ico`: Multi-resolution Windows icon (`16, 24, 32, 48, 64, 128, 256`) encoded as standard 32-bpp `BITMAPINFOHEADER` (`biSize=40, biPlanes=1, biBitCount=32, biCompression=0`) bottom-up BGRA XOR + 1-bpp AND masks (no PNG-compressed entries).
  - `armored-bear-2-16.rgba`, `armored-bear-2-32.rgba`, `armored-bear-2-64.rgba`: Raw RGBA byte buffers (`1024`, `4096`, `16384` bytes) embedded via `Conf::icon`.
