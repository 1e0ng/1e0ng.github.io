+++
title = "Configuring Gentoo with English interface and SCIM"
slug = "gentoo-with-english-interface-and-scim"
date = 2011-02-21T10:55:30Z

[taxonomies]
topics = ["Linux"]

[extra]
comments = true
tags = ["Chinese", "English", "Gentoo", "Input Method", "SCIM"]
post_format = ["Gallery"]
wordpress_id = 259
+++

To install SCIM, follow the following steps:

<!--more-->

```
1. #emerge arphicfonts
2. #emerge scim scim-pinyin
3. $nano ~/.xinitc
```



Add these lines to the .xinitc file:

```bash,linenos
export XMODIFIERS=@im=SCIM
export GTK_IM_MODULE=scim
export QT_IM_MODULE=scim
/usr/bin/scim -d
```

As a result, the .xinitc file may look like this:

```bash,linenos
export XDG_MENU_PREFIX=gnome-
export XMODIFIERS=@im=SCIM
export GTK_IM_MODULE=scim
export QT_IM_MODULE=scim
/usr/bin/scim -d
exec gnome-session
```

If your SCIM can start up, but it can't switch to pinyin engine, you can add a line to the .xinitc file:

```bash,linenos
export XDG_MENU_PREFIX=gnome-
export LC_CTYPE=zh_CN.UTF-8
export XMODIFIERS=@im=SCIM
export GTK_IM_MODULE=scim
export QT_IM_MODULE=scim
/usr/bin/scim -d
exec gnome-session
```

After these have been done, you need to restart gnome to make it work.
