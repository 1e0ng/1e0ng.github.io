+++
title = "Patch Supermicro X10 BMC Firmware to Fix the HTML5 iKVM Console"
slug = "patch-supermicro-x10-bmc-firmware-to-fix-the-html5-ikvm-console"
date = 2026-12-16T01:30:00Z

[taxonomies]
topics = ["Server"]

[extra]
comments = true
+++

Remember my home server, the Super Micro SYS-7048GR-TR (X10DRG-Q board)? Last time I was [fighting with its fans and the IPMI web portal](/posts/tune-supmermicro-board-fun-speed-with-ipmitool/). This time it was the iKVM console. I finally got annoyed enough to patch the BMC firmware myself. It worked so well that I open-sourced the tool: [x10-ikvm-fix](https://github.com/1e0ng/x10-ikvm-fix). <!--more-->

**Update, 24 December 2026:** don't flash with a version of the tool before 0.2.2. A later flash of mine crashed the BMC in the middle of the update, and the one in this post ran the same risk. [Why it died, and how I got it back](/posts/bring-a-dead-supermicro-x10-bmc-back-without-an-spi-programmer/).

## Two things that drove me crazy

I type Dvorak, both on my Mac and on the Windows Server running on that box. The HTML5 iKVM console in the BMC's web portal (Remote Control > iKVM/HTML5) garbled everything I typed. It wasn't random, it was consistently wrong, and it took me a while to see why.

The console is an old fork of noVNC 0.5. When I press a key, it looks at the *character* my browser produced and sends the US keyboard key that would type that character. My Mac's Dvorak layout has already turned the key into a character, and then Windows' Dvorak layout turns that "US key" into a character again. So my layout gets applied twice. On Dvorak, the key where QWERTY has S types "o". The console sends "o" as the O key, and Windows' Dvorak turns the O key into "r". Now try typing a password like that.

The second thing: the picture never fit. The console page wraps the screen in Bootstrap's fixed 1170 px `container`, plus a `jumbotron` with 60 px of padding on each side. My server runs at 1920 px wide, so the picture started somewhere in the middle of the browser window, with a blank band on the left, and its right side was cut off. Every time Windows changed resolution, at login for example, the scale I had picked jumped back to 100 %.

These boards are old, and I didn't feel like waiting for Supermicro.

## What I did

I did this together with Claude Code.

Supermicro's firmware for these boards comes as `REDFISH_X10_390_20200717_unsigned.zip`, ATEN's BMC firmware version 3.90. The `.bin` inside is a 32 MiB copy of the BMC's SPI flash, and its layout is simple once you see it:

- At `0x1fc0000` there is a text index with one `[img]: start length crc32 name` line per image, each with zlib's CRC-32. The BMC's own updater checks these.
- The partition table is compiled into the kernel, so we gunzipped the kernel's uImage and read it from there.
- The whole web interface lives in a cramfs at `0x1700000`, mounted at `/web`.
- Right after that cramfs sits ATEN's footer, with the firmware version and the first four hex digits of each filesystem's CRC-32 and length.

The trick that made me trust the rebuild: the tool rewrites the cramfs in the same order and copies every unchanged file's compressed blocks byte for byte. So repacking with no change gives back exactly the same 33,554,432 bytes. Only once that was true did we change anything, and only four files:

1. `keyboard.js` gets a table from each key's physical position (`KeyboardEvent.code`) to the keysym of the US key in that position, unshifted. The BMC's own keymap turns that keysym into the key's USB HID usage. The tool checks all 106 keys against the keymap inside the image, so every key arrives at the server as itself.
2. `input.js` sends those keys by position on keydown and keyup, swallows the keypress, and lets everything go when the window loses focus. Shift, Ctrl, Alt and the Windows key go as keys of their own. macOS needs two special cases: Caps Lock reports when it toggles instead of when it's pressed, and a key pressed together with Command never gets a keyup.
3. `display.js` keeps the scale I picked when the resolution changes.
4. The console page, `man_ikvm_html5_bootstrap.www`, loses the `container` and the `jumbotron`.

After that, the CRC-32s get fixed up: the cramfs's own, the footer and the index entry. Then the tool compares the new image with the original, byte range by byte range, and proves nothing changed outside the web partition and its index entry. If you ever want the old behaviour back for a moment, run `localStorage.setItem('kbd_positional', 'off')` in the browser console and reload.

## Trying it before flashing

I didn't want to flash a BMC just to find out whether a keyboard table was right. So before flashing anything, the tool runs a small proxy in front of the real BMC. The proxy forwards everything to the BMC. When the browser asks for one of those four files, it serves the patched version instead, but only if the BMC's own copy is exactly 3.90's. I opened the proxy in Safari, signed in as usual, started the console, and typed in Dvorak. It just worked, and the picture sat at the left edge where it belongs. Nothing was flashed at that point.

A small bonus finding: the BMC sends one of its HTTP headers folded onto the line before it, an obsolete format that browsers still accept. The proxy takes it the way RFC 9112 allows.

## Flashing it

The flash does exactly what the web UI's Maintenance > Firmware Update does. It takes the update lock, uploads the image, checks the version, and starts the flash with Preserve Configuration, Preserve SDR and Preserve SSL all kept. Then it follows the progress and waits for the BMC to restart. Mine came back after about six minutes. The tool then checked that the BMC ran 3.90, that my login still worked, that the patched page and scripts were served, and that the SSL certificate was the same as before. I checked the console by hand again too, and it has been running fine since.

## Open-sourcing it without Supermicro's code

Supermicro's and ATEN's files are theirs, so the repo doesn't contain any of them. It only has unified diffs: my lines, plus one line of context per change to say where it goes. You download the firmware from Supermicro yourself. The tool applies the diffs only to files whose SHA-256 matches 3.90's, and accepts the result only if its SHA-256 is the expected one. There's even a test that scans the whole repo against the vendor's web filesystem, to make sure nothing longer than one line of theirs ever sneaks in.

## How to use it

Exactly one firmware file is supported: [REDFISH_X10_390_20200717_unsigned.zip](https://www.supermicro.com/Bios/softfiles/12115/REDFISH_X10_390_20200717_unsigned.zip), SHA-256 `a825b7f54fceb272e3b708d3d9670d75dc7b378090780030339030c9349d48a7`. Supermicro's site may refuse command-line downloads, so use a browser. Supermicro lists this BMC firmware for many X10 boards with the AST2400 BMC; check that it's listed for yours. I've only tested it on my X10DRG-Q.

```
cargo install --git https://github.com/1e0ng/x10-ikvm-fix --locked

# check the zip, then build the patched image
x10-ikvm-fix check REDFISH_X10_390_20200717_unsigned.zip
x10-ikvm-fix build REDFISH_X10_390_20200717_unsigned.zip --out out

# the BMC's self-signed certificate: read it, compare with your browser, then pin it
x10-ikvm-fix cert --bmc https://192.0.2.10

# try the patched console at http://127.0.0.1:8080/, nothing flashed
x10-ikvm-fix preview --firmware REDFISH_X10_390_20200717_unsigned.zip --bmc https://192.0.2.10 --cert-sha256 <sha256>

# a dry run first, then the real thing
x10-ikvm-fix flash --image out/REDFISH_X10_390_20200717_ikvm-fix.bin --bmc https://192.0.2.10 --user ADMIN --cert-sha256 <sha256>
x10-ikvm-fix flash --image out/REDFISH_X10_390_20200717_ikvm-fix.bin --bmc https://192.0.2.10 --user ADMIN --cert-sha256 <sha256> --write
```

The image that version 0.4.0 builds should have the SHA-256 `e085ef7caa5d60267e8d06535292c295508b55f289b77a4bb2cc661157f94c8e`; for a later version, look in the [README](https://github.com/1e0ng/x10-ikvm-fix#use). Since 0.4.0, the firmware also has a new web server that speaks TLS 1.3 and nothing older. If you still need TLS 1.2, the README says how to stay with 0.3.0.

The tool won't send your BMC password anywhere until the certificate is either trusted by your system or pinned. The preview proxy only listens on 127.0.0.1 unless you tell it otherwise.

## Risks, and the way back

Flashing a BMC can brick it, so do it at your own risk; the tool comes with no warranty. Supermicro's own guide warns that once the BMC goes into update mode, the server may reboot even if you cancel, so pick a time when that's OK. If something goes wrong:

1. If the BMC doesn't come back, wait a few more minutes, then pull the server's power and plug it back in.
2. If the web UI comes back but misbehaves, flash Supermicro's original `REDFISH_X10_390_20200717_unsigned.bin` the same way.
3. If the web UI doesn't come back at all, run Supermicro's AwUpdate (Windows) or AlUpdate (Linux) from the same zip on the server itself, through the KCS interface. [Pull the power first](/posts/bring-a-dead-supermicro-x10-bmc-back-without-an-spi-programmer/).
4. The last resort is an SPI programmer on the BMC's flash chip.

Now I can finally type my password into the console on the first try.
