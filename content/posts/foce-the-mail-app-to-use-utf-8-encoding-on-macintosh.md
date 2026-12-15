+++
title = "Force the Mail.app to use UTF-8 encoding on Macintosh"
slug = "foce-the-mail-app-to-use-utf-8-encoding-on-macintosh"
date = 2011-02-17T10:20:03Z

[taxonomies]
topics = ["Mac OS"]

[extra]
comments = true
tags = ["Encoding", "Macintosh", "Mail", "UTF-8"]
post_format = ["Gallery"]
wordpress_id = 145
+++

Open a terminal, and run the following command:

```bash,linenos
defaults write com.apple.mail NSPreferredMailCharset "UTF-8"
```
