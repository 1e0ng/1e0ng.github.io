+++
title = "Bring a Dead Supermicro X10 BMC Back Without an SPI Programmer"
slug = "bring-a-dead-supermicro-x10-bmc-back-without-an-spi-programmer"
date = 2026-12-24T03:20:00Z

[taxonomies]
topics = ["Server"]

[extra]
comments = true
+++

Last week I [patched my server's BMC firmware](/posts/patch-supermicro-x10-bmc-firmware-to-fix-the-html5-ikvm-console/) so that its remote console types right. This week I flashed a newer version of that patch, to make the console work on my phone, and the BMC died halfway through the update. No web page, no ping, no IPMI. This is why it died, how I got it back with two power cords and a small program, and what to do if yours dies the same way. <!--more-->

## What I saw

It was ten to four in the morning on 23 December. The upload went fine. The start of the flash never answered. A minute later the progress page wouldn't open, and a few seconds after that the BMC refused every connection. Then nothing, neither on the network nor to Windows' own IPMI driver.

The server itself didn't notice. A BMC is a small computer of its own: an ARM chip (an AST2400 on my X10DRG-Q) with its own Linux and its own 32 MB flash chip, running on standby power. The server is fine without it. You just can't reach the server any more when something else goes wrong.

So I touched nothing: no restart and no power cut until we knew what had happened. As last time, "we" is me and Claude Code.

## Why it died

Claude's first theory was the uptime. The BMC had been running for 8.6 days, so something had probably leaked memory. That didn't sound like a cause to me, and it wasn't one.

The BMC's processor had stopped, but its memory still had power, and the server can read that memory, and the BMC's flash chip, over the board's LPC bus. So everything from the last minutes was still there, down to the kernel's last words:

```
Kernel panic - not syncing: Attempted to kill init!
```

Put together, it went like this:

1. An update erases the system that the BMC is running from. Linux doesn't keep whole programs in memory. It keeps the parts in use and reads the rest from the flash chip when it needs them. During an update, that works only as long as nothing needed is missing from memory.
2. The BMC has 79 MB of memory. That night we were testing the phone console, and in an hour and a half we took 50 screenshots of the server through the BMC. Each one costs memory twice. The console's server held up to 17.6 MB to catch the picture, and the web server grew from 0.8 MB to 7.3 MB and never gave it back.
3. Then came the 32 MB upload. To make room, the kernel threw program code out of memory. That is harmless on a normal day, because the code can be read again.
4. The update began to erase the root filesystem, 64 KB every third of a second.
5. After a minute without an answer, my own tool opened a new HTTPS connection to look at the progress. For that, the web server needed a piece of TLS code that was no longer in memory. Its place in the flash chip was already erased. The web server died.
6. `init` woke up to deal with that, needed two pages of libc that were gone too, and died as well. When `init` dies, Linux stops.

By then, three quarters of the root filesystem were erased, and nothing of the new one was written. So the patch itself wasn't to blame: it never got onto the chip. And my flash the week before had run the same risk. It got through by luck.

To be sure, we made it happen again. QEMU can emulate a Supermicro BMC (`supermicrox11-bmc`), close enough to start from a copy of my chip. With enough memory, the update went through. With 10 to 12 MB less, it crashed every time, with the same last words.

## Fixing the cause

Two things are different now:

- [x10-ikvm-fix](https://github.com/1e0ng/x10-ikvm-fix) restarts the BMC before it flashes, since version 0.2.2. A BMC that has just started has all its code in memory, and room for the upload. In the emulator, that got through every shortage that had crashed it before.
- The updater inside the firmware is fixed at the root. Before it erases anything, it reads both filesystems into memory, 22.7 MB, and locks them there. If there isn't room for that, it refuses, erases nothing, and restarts the BMC. That took 1,232 bytes of Rust, in the unused space at the end of one of the firmware's libraries. It is in x10-ikvm-fix since version 0.3.0, once [it had flashed my own board](#the-first-real-update).

## Why does this need an SPI programmer?

For most of that day, Claude's answer to "how do I get it back?" was an SPI programmer: a small box with a clip that goes onto the flash chip. I don't have one. And I didn't get it. I can flash the BIOS from the server itself, so why does the BMC need a programmer?

It doesn't. We had looked at everything except the BMC's own boot loader. The update hadn't touched it, so it was still whole, and we read its code. Each time the BMC starts, the boot loader looks for the firmware's footer in the flash chip. If there is none, it doesn't start Linux. It prints "Enter firmware recovery mode ......" and waits for a new firmware, for as long as it takes. And the footer is the first thing an update erases. My BMC was in exactly the state that its boot loader is made for. It only had to be started again.

It waits at KCS, the interface that the server uses for small IPMI questions like "how hot is it?". So the firmware can come from the server itself. Supermicro's AwUpdate (Windows) and AlUpdate (Linux), in the same zip as the firmware, know how to send it. Judging by its code, AwUpdate also overwrites the boot loader, the one part that still worked, so we wrote our own small program. It sends the same messages through Windows' own IPMI driver, and leaves the boot loader alone.

We tried all of it in the emulator first, on a copy of my chip. The emulated BMC came back.

## The morning after

There is one catch. The boot loader runs only when the BMC starts, and the BMC runs on standby power, so restarting the server does nothing to it. Both power cords have to come out.

- **09:15** I shut the server down, pulled both power cords and put them back in.
- **09:35** Power button. I had read about boards that hang for up to 30 minutes without their BMC. Mine was in Windows three minutes later.
- **09:39** The boot loader was waiting. We began to send the firmware.
- **09:40** Windows restarted itself.
- **09:51** We went on from where it had stopped.
- **10:27** Everything was sent, and the boot loader began to write it.
- **10:38** The BMC was back.

Why does it take 37 minutes to send 24 MB? KCS takes one message at a time, with 93 bytes of firmware in each, and each takes a bit more than 8 ms. That makes 260,000 messages.

And yes, 40 seconds in, Windows restarted itself to finish an update. The boot loader had 213,807 bytes by then. It keeps what it has and goes on counting from there, but it has no command that says how much that is, and none to start over. Sending it all again from the beginning would have failed at the end. The count is in the BMC's memory, though, and the server can read that. So our program learned to read the count, compare those bytes with the image, and go on from byte 213,807.

The BMC came back with its settings, its login and its certificate, as if nothing had happened.

## The first real update

The boot loader had given the BMC the fixed updater, but the updater itself had only ever run in the emulator. So that afternoon we flashed the BMC once more, the normal way, over its web page. It restarted first, took the upload in a minute, and wrote the new firmware in 385 seconds. Eleven minutes after we began, it was back with everything it had before, and the server never noticed.

That's one update on one board. But it's the board that had died from it the day before.

## If yours dies the same way

This is for a Supermicro X10 board with an AST2400 BMC and ATEN's firmware 3.90, like mine. Other boards may work differently.

1. Wait ten minutes. After an update that went well, mine was away for six.
2. Install the server's pending updates, so that it doesn't restart in the middle like mine.
3. Shut the server down and pull all its power cords. Wait a minute, put them back in, and start the server.
4. On the server, as an administrator, run Supermicro's tool from [the firmware's zip](https://www.supermicro.com/Bios/softfiles/12115/REDFISH_X10_390_20200717_unsigned.zip): `AwUpdate.exe -f REDFISH_X10_390_20200717_unsigned.bin -i kcs -r y`. Then leave it alone until the BMC's web page is back. I haven't run this tool myself, only read it. It sends the messages that worked for me, it also overwrites the boot loader, and it may not notice by itself that it is done.
5. An SPI programmer is the last resort, not the first.

Better, don't get there. Before you update a BMC, restart it (Maintenance > Unit Reset), close its remote console, and stop whatever is monitoring it. The [README](https://github.com/1e0ng/x10-ikvm-fix#what-was-tested-and-how) has all the test runs, if you want the details.

I still don't have an SPI programmer.
