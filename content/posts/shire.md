+++
title = "Shire - A Framework Based On Tornado Web & MongoDB"
slug = "shire"
date = 2013-12-26T05:57:14Z

[taxonomies]
topics = ["Python", "Web"]

[extra]
comments = true
+++

Merry Christmas!

Today, I open sourced a project named `shire` via [Github](https://github.com/leonsim/shire).


`shire`  is a web framework based on Tornado and MongoDB.

<!--more-->

Why choose Tornado Web and MongoDB?

As this [slide share](http://www.slideshare.net/ikailan/rapid-web-development-using-tornado-web-and-mongodb) shows,
for joy and freedom.

`shire` also arms with bootstrap and jinja2, so it's powerful.
But it is small and flexible enough to do any customization based on it.

`shire` is designed for developers to quickly implement a website and prevent from
wasting time on undertaking considerable basic jobs like configing db,
adding bootstrap, user administration, signin, sign out, uploading resources etc.

Tinker it as you like!

Don't forget to submit a pull request!

## Getting Started

Make sure you have successfully installed `MongoDB` and `Python 2.7`

(To prepare a production environment, you may also need `nginx`, `supervisord`.)

```
pip install -r pip-req.txt
python start.py
```

Open <http://127.0.0.1:8004>

Go hacking!
