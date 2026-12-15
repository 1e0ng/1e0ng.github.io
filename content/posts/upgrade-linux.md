+++
title = "Upgrade Linux"
slug = "upgrade-linux"
date = 2015-07-03T07:50:03Z

[taxonomies]
topics = ["Linux"]

[extra]
comments = true
+++

### Gentoo

```
emerge --sync
emerge --update --deep --with-bdeps=y --newuse world
revdep-rebuild -ip
```

Don't forget to read news:

```
eselect news list
```


### Debian

```
apt-get update
apt-get upgrade
apt-get dist-upgrade
```


### Red hat

```
yum update
```
