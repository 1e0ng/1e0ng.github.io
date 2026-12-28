+++
title = "Why fseventsd Ate 26 GB of My Mac"
slug = "why-fseventsd-ate-26-gb-of-my-mac"
date = 2026-12-28T02:46:00Z

[taxonomies]
topics = ["Mac OS"]

[extra]
comments = true
+++

This morning I had to restart my Mac mini because one of Apple's own programs, `fseventsd`, had grown to 26 GB. The Mac has 16. The cause is in Apple's code: a counter that runs out, after which the program never frees memory again. This is how it works, how we found it, and how to tell whether your Mac has it too. <!--more-->

## What I saw

`fseventsd` is the part of macOS that tells programs which files have changed. Finder, Xcode and git all listen to it. It normally needs about 5 MB.

My Mac mini builds my apps all day, and it had been running for 18 days:

| When | fseventsd |
|---|---|
| 27 December, 11:57 | 8 GB |
| 28 December, 02:42 | 23.5 GB |
| 28 December, 06:41 | 25.7 GB |

It grew by about 0.3 GB an hour while nothing was building, and by up to 1.8 GB an hour while something was. It never gave anything back. Shortly before five in the morning there were more than 30 GB in swap, and everything was slow. At 08:18 we restarted the Mac.

## Three wrong guesses

The obvious suspect was a program that listens but never picks up its events, so that they pile up. Finder had had two connections open for days. But both were just waiting, with nothing to do.

The next one was the iOS simulator, because the log was full of short bursts: about 130,000 lines in two minutes, 21 times in one night. But the last burst was at 02:36, and the memory kept growing long after it.

The third was a listener that wants its events within a millisecond, which would keep `fseventsd` spinning. We measured that one. Out of 5,583 times that its main loop woke up, 5,564 were for new file changes. Only 19 were for a timer.

So it wasn't any of the programs that listen. It was `fseventsd` itself.

## The counter

When something changes, `fseventsd` puts an event into a hash table. Once every listener has it, the event can go. A clean-up pass takes care of that. It runs after each batch of changes, and looks at 512 buckets of the table at a time. A 32-bit counter remembers how far it has come.

This is what it does, from the machine code of macOS 27.3.1. The names are mine:

```c
void clean_up(struct table *t) {
    lock();
    if (t->cursor <= 0xfffffdff) {
        uint32_t end = t->cursor + 512;
        do {
            free_finished_events(t->buckets[t->cursor & t->mask]);
            t->cursor++;
        } while (t->cursor < end);
    }
    unlock();
}
```

The counter never goes back to the start of the table. It only goes up, and `& t->mask` turns it into a bucket. That's fine, until it gets close to 4,294,967,295, the most that 32 bits can hold. The `if` is probably there so that `cursor + 512` can't overflow. But nothing in there sets the counter back. So after about 8.39 million passes, the condition is false, and it stays false. The clean-up still gets called after every batch. It takes the lock, does nothing, and lets go.

From then on, every event stays in memory for good.

I didn't find this first. Somebody on [Apple's developer forum](https://developer.apple.com/forums/thread/849819) had already described the counter in an older version, as a hypothesis. We looked for it in the version that my Mac runs, and it's still there.

## Why it takes days or weeks

8.39 million passes isn't much. Beside an Xcode build, we counted 354 passes a second, and 2,288 in the busiest seconds. At 354, the counter would run out in less than seven hours. My Mac had lasted 18 days. So something had to be missing.

It's the size of the table. When three quarters of the buckets are in use, `fseventsd` makes a new table, twice as big, and starts to count from zero. So the first time the counter runs out, the events pile up only until the table is full enough to grow. Then the clean-up works again, and nobody notices.

But the table starts with 4,096 buckets and may not grow beyond 262,144. That's six times. After that, there's no new table and no new start:

- 7 runs of 8.39 million passes, about 58.7 million in all.
- With 29 passes a second, which is my Mac in a quiet moment, that takes 23 days.
- With 354 a second, it takes two days.

That's the most it can last. If the table has already grown for another reason, it's less.

It also explains why the busiest Macs get it first, and why it looks so random.

## What I haven't proven

I haven't seen the counter at its end. System Integrity Protection keeps the memory of `fseventsd` closed, even to root. And the process that had grown was from macOS 27.0, while the code that we read is from 27.3.1, which I got with an update an hour after the restart.

What we have is the code, the speed, and an old process that behaved just like that: 18 days old, never freeing anything, and spending its time comparing strings, which is what a hash table does when its chains only get longer. We now log the speed and the memory of the new process every five minutes. If I'm right, it will stay at about 5 MB until the counter runs out, and then start to grow.

Others have reported the same pattern, on versions from macOS 15.7 to 27.2. I know of no version with a fix.

## If your Mac has it

Look at the memory of `fseventsd` in Activity Monitor (choose View > All Processes), or in the terminal:

```
top -l 1 -stats pid,command,mem | grep fseventsd
```

A few MB is healthy. Hundreds of MB that don't go down again mean that the counter has probably run out. Waiting doesn't help, and neither does closing programs. Only a new process starts from zero.

Restarting the Mac gives you one.

You can also get one without it: `sudo killall fseventsd`, and macOS starts it again at once. (`launchctl kickstart` is refused by System Integrity Protection.) I tried the same signal on my Mac, on macOS 27.3.1, while the process was still healthy. A new one was there after about 0.2 seconds, with 3.5 MB.

The catch is the programs that were already listening. Finder and git's file watcher carried on by themselves. Three open sessions of a command-line tool hadn't come back a minute later, so a program like that may miss changes until you start it again.

The fix itself would be tiny. The counter only has to wrap around instead of stopping, because `& t->mask` takes care of the rest anyway. But that one is Apple's to make.
