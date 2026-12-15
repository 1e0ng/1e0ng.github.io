+++
title = 'How to use "pair" in STL?'
slug = "how-to-use-pair-in-stl"
date = 2010-08-29T08:47:52Z

[taxonomies]
topics = ["CPP"]

[extra]
comments = true
tags = ["Pair", "STL"]
wordpress_id = 226
+++

In Python, we have tuple, and in Java, we have Map, but in C++, the language itself doesn't contain anything equivalent. Nevertheless, we can use STL - the Standard Template Library - to construct the data structure.

Of course, we can construct this by ourselves, and it's not complex, but as we will see, with "pair" we can make it easier and simpler.

This is an example:

<!--more-->
```cpp,name=How To Use Pair In C++
 #include <utility>

 pair<int,int> p;
 p.first=1;
 p.second=2;
 p=make_pair(3,4);
```
