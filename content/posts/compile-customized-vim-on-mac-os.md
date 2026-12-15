+++
title = "Compile Customized Vim on Mac OS"
slug = "compile-customized-vim-on-mac-os"
date = 2015-06-23T10:11:23Z

[taxonomies]
topics = ["Tools"]

[extra]
comments = true
+++

For Mac OS developers, it's essential to build your own arsenal.
For most Linux utilities missed on Mac OS, just use `homebrew` to install.
There is one exception I make: Vim.

There is an integrated Vim on Mac OS, and also several brew versions of Vim for choose.
However, sometimes you find you have to compile Vim by source code,
for getting the latest version of Vim, for customizing some configuration, for using some special features, or something else.

<!--more-->
After struggling with issues several times, I decide to write the process down.

First download the source code via `hg`

```bash,linenos
git clone https://github.com/vim/vim.git

cd vim
git fetch
git merge
```

Then configure, make and install.

```bash,linenos
make distclean
make clean
./configure --enable-rubyinterp --enable-python3interp  --enable-luainterp --with-lua-prefix=/usr/local --without-x --with-compiledby="Leon"
make
sudo make install
```

Done.
