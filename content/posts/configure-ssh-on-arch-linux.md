+++
title = "Configure SSH on Arch Linux"
slug = "configure-ssh-on-arch-linux"
date = 2011-06-29T10:36:06Z

[taxonomies]
topics = ["Linux"]

[extra]
comments = true
tags = ["Arch", "Connection", "SSH"]
wordpress_id = 668
+++

Just record this for possible uses.

<!--more-->
Install sshd:

```bash,linenos
$sudo pacman -Syu openssh
```

Start sshd:

```bash,linenos
$sudo rc.d start sshd
```

and add "sshd" to your DAEMONS array in /etc/rc.conf

```
$sudo emacs /etc/rc.conf
----------------------------------
DAEMONS = (... sshd)
```

Everything should be OK, but if you met the following errors:

```
"connection refused"
```

or

```
"Server unexpectedly closed network connection"
```

Check if you start sshd successfully:

```bash,linenos
$sudo rc.d list | grep sshd
```

You should see:

```
[STARTED][AUTO] sshd
```

otherwise, you didn't start sshd successfully, and you may need to

```
$sudo rc.d start sshd
```

and check if some errors appear and try to solve them.
If you started sshd successfully, but still can't use sshd service, try to restart sshd:

```bash,linenos
$sudo rc.d restart sshd
```

If you have configured deny-host list, you should add sshd to the exception list:

```
$sudo emacs /etc/hosts.allow
-------------------
sshd: all
```
