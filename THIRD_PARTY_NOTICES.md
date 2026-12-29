# Third-party notices

SkillBinder depends on third-party Rust packages under their respective licenses. `Cargo.lock` identifies the exact graph. Imported skills and their payloads retain their source licenses.

## Native UI dependencies

- Rune (`rune`, `rune-kit`, and the crates of its workspace they build on) is licensed under MIT, Copyright (c) 2026 Anomaly. Its source is available at `https://github.com/anomalyco/rune`, revision `9e87603527d565b30e40df355434b6962cc09cf6`, whose `THIRD_PARTY_NOTICES.md` and crate manifests record what it incorporates. The application contains, under the terms in [Texts of Rune's licenses](#texts-of-runes-licenses):
  - The fallback fonts Inter (SIL OFL 1.1, Copyright (c) 2016 The Inter Project Authors) and IBM Plex Mono (SIL OFL 1.1, Copyright © 2017 IBM Corp. with Reserved Font Name "Plex").
  - Path stroking derived from Skia and `tiny-skia-path` (BSD-3-Clause, Copyright (c) 2006, 2008 The Android Open Source Project, Copyright (c) 2011, 2014 Google Inc., and Copyright (c) 2020 Yevhenii Reizner).
  - Cursor images from Chromium, on Windows and Linux (BSD-3-Clause, Copyright 2015 The Chromium Authors).
  - Syntax highlighting translated from `@pierre/highlights` 0.7.0 (Apache-2.0, `https://www.apache.org/licenses/LICENSE-2.0`).
  - Tables derived from the Unicode Character Database 17.0.0 (Unicode-3.0, `https://www.unicode.org/license.txt`, Copyright © 1991-2025 Unicode, Inc.).
  - Windows declarations derived from `windows-sys` 0.61.2 and `windows-link` 0.2.1 (MIT, Copyright (c) Microsoft Corporation).
- Hugeicons artwork is extracted from `@hugeicons/core-free-icons` version `4.3.5`. The complete MIT notice is in `assets/hugeicons/LICENSE.md`. `inventory.json` records the exact package modules, artwork hashes, and variants; `preset-glyphs.json` does the same for the glyphs only preset icons use.
- Agent logos under `assets/agent-logos/` are copied byte-for-byte from `@lobehub/icons-static-svg` version `1.95.1` (MIT, Copyright (c) 2023 LobeHub; the package ships no license file, so `LICENSE-lobe-icons.md` is taken from `lobehub/lobe-icons` at `05a9b8c41e4735a4a2b6d2f1e43574bd8ec6c8cb`) and from `simple-icons` version `16.35.0` (CC0-1.0, with its trademark disclaimer in `DISCLAIMER-simple-icons.md`). The fx logo is fx's own brand artwork from `fx-logos.zip`, which states no license. `inventory.json` records each logo's agent, source file, and hash. The licenses cover the drawings only. Each logo is a trademark of its owner and is used only to identify that owner's agent; SkillBinder is not affiliated with or endorsed by them.

  MIT License

  Copyright (c) 2023 LobeHub

  Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

  The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

  THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

The historical font license records under `fixtures/contracts/font-licenses` document baseline research. No font binaries from the previous application are bundled.

## Menu bar and system tray

The menu bar or system tray icon and its menu are drawn by Rune's tray (ADR 0047), which also decodes the icon's artwork. The artwork under `assets/tray/` is SkillBinder's own rune, the template glyph in `docs/design/brand/source/icons.js`.

## Command line

The `skillbinder` command and the app talk over a local socket or named pipe through `interprocess` 2.4.4 (0BSD OR Apache-2.0), with `recvmsg` and `doctest-file` (0BSD) and, on Windows, `widestring` (MIT OR Apache-2.0) (ADR 0022). The command reads its arguments with `clap` 4.6.7, `clap_builder`, and `clap_lex` (MIT OR Apache-2.0), and catches Ctrl-C with `ctrlc` 3.5.3 (MIT OR Apache-2.0), which uses `nix` 0.32.0 (MIT) on Unix, `dispatch2` (Zlib OR Apache-2.0 OR MIT) on macOS, and `windows-sys` (MIT OR Apache-2.0) on Windows. It resolves the folders a command names, such as `.`, with `dunce` 1.0.5 (CC0-1.0 OR MIT-0 OR Apache-2.0).

- `anstream`, `anstyle`, `anstyle-parse`, `anstyle-query`, `anstyle-wincon`, `colorchoice`, `is_terminal_polyfill`, `once_cell_polyfill`, and `utf8parse`: MIT OR Apache-2.0; `strsim`: MIT.

`skillbinder mcp` serves the command's actions over the Model Context Protocol with `rmcp` 3.11.0 and `rmcp-macros` (Apache-2.0), the official Rust SDK, whose source is available at `https://github.com/modelcontextprotocol/rust-sdk` (ADR 0025), and describes its tools with `schemars` 1.2.2 and `schemars_derive` (MIT), which the shared contracts also derive. Their other new dependencies, at the versions `Cargo.lock` pins: `darling`, `darling_core`, and `darling_macro`: MIT; `unicode-general-category`: Apache-2.0. The rest, such as `tokio`, `tokio-util`, `futures`, and `pastey`, the app already uses.

## HTTP client

The engine fetches Explore's catalog with `ureq` 3.5.2 (MIT OR Apache-2.0) over `rustls` 0.23.46 (Apache-2.0 OR ISC OR MIT), without OpenSSL (ADR 0014); `xtask`'s catalog job, which is never shipped, uses the same crate. Its source is available at `https://github.com/algesten/ureq`. Its other dependencies, at the versions `Cargo.lock` pins:

- `ureq-proto`, `http`, `httparse`, `base64`, `percent-encoding`, `rustls-pki-types`, `utf8-zero`, `once_cell`, `log`, `itoa`, `cfg-if`, `getrandom`, and `libc`: MIT OR Apache-2.0; `zeroize`: Apache-2.0 OR MIT; `bytes`: MIT.
- `ring` 0.17.14: Apache-2.0 AND ISC, its BoringSSL-derived code under the OpenSSL-style ISC terms its `LICENSE` file records; `rustls-webpki` and `untrusted`: ISC; `subtle`: BSD-3-Clause.
- `webpki-roots` 1.0.12: CDLA-Permissive-2.0. It embeds Mozilla's root certificate list, which the engine trusts for HTTPS.

## Update signing

The application checks the app update manifests' signatures with `minisign-verify` 0.3.0 (MIT), which has no dependencies (ADR 0018). `xtask`, which is never shipped, signs them with `minisign` 0.10.0 (MIT), which the engine's tests also use to sign fixture manifests. Their sources are available at `https://github.com/jedisct1/rust-minisign` and `https://github.com/jedisct1/rust-minisign-verify`. `minisign`'s other dependencies, at the versions `Cargo.lock` pins:

- `ct-codecs`: MIT; `scrypt`, `salsa20`, `pbkdf2`, `hmac`, `cipher`, `sha2`, and `getrandom`: MIT OR Apache-2.0.
- `rpassword` and `rtoolbox`: Apache-2.0.

On Windows, the application reads the system's build number for the log, and edits the user's PATH for the command line tool, with `winsafe` 0.0.29 (MIT), which has no dependencies. Its source is available at `https://github.com/rodrigocfd/winsafe`. The Windows setup program is built with Inno Setup 6.7.4, under the Inno Setup License, which allows distributing the setup programs it compiles; its source is available at `https://github.com/jrsoftware/issrc`.

The Linux AppImage starts through the AppImage type 2 runtime, release `20251108`, copied unmodified into every AppImage (MIT, Copyright (c) 2004-23 probonopd). The runtime statically links musl libc (MIT), libfuse (LGPL-2.1), squashfuse (BSD-2-Clause), libzstd (BSD-3-Clause), and zlib (zlib License), under the terms its `LICENSE` lists. Its source and build scripts, from which the runtime can be rebuilt and relinked, are available at `https://github.com/AppImage/type2-runtime/tree/20251108`. The AppImage is assembled with appimagetool 1.9.1 (MIT), which is not shipped; its source is available at `https://github.com/AppImage/appimagetool`.

## vercel-labs/skills registry snapshot

- Project: `vercel-labs/skills`
- Commit: `13e4063a1cf913f5606d57d42ab83a86f5001e04`
- License: MIT
- Files: `src/agents.ts`, `src/types.ts`
- Use: reviewed declarative registry data with pinned source hashes; upstream executable source is not bundled. The native gate verifies preserved bytes and generated documentation, not a fresh comparison against upstream.
- Copyright: Copyright (c) 2026 Vercel, Inc.

## Texts of Rune's licenses

MIT:

```text
Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

BSD-3-Clause, as Chromium words it; Skia's and `tiny-skia-path`'s differs only in the names:

```text
Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
   * Neither the name of Google LLC nor the names of its
contributors may be used to endorse or promote products derived from
this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

SIL Open Font License 1.1:

```text
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION AND CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
```
