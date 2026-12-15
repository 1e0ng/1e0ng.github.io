+++
title = "How to record time in C++?"
slug = "how-to-record-time-in-c"
date = 2010-06-09T22:37:11Z

[taxonomies]
topics = ["C"]

[extra]
comments = true
tags = ["C++", "Time"]
wordpress_id = 218
+++

To record the time your program costs, you can use the function `clock()`, that is defined in `<ctime>`.
Here is an example showing how to use this function:

<!--more-->
```cpp,name=How To Record Time
#include <iostream>
#include <ctime>
using namespace std;
int main() {
	clock_t t1, t2;
	t1 = clock();
	int i, s = 0;
	for (i = 0; i < 100000000; i++)
	    s += i;
	t2 = clock();
	printf("%fn", (double)(t2 - t1) / CLOCKS_PER_SEC);
	return 0;
}

```
