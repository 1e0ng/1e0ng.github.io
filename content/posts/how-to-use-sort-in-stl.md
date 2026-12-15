+++
title = "How to use STL Sort?"
slug = "how-to-use-sort-in-stl"
date = 2010-09-05T08:40:16Z

[taxonomies]
topics = ["C"]

[extra]
comments = true
tags = ["Sort", "STL"]
wordpress_id = 230
+++

By now, the fastest comparison sorting algorithm is \\(Ο\(N\\log N\)\\). The `sort()` function in STL is implemented with an optimized quicksort, which is always \\(O\(N\\log N\)\\).

Here is an example:

<!--more-->

```cpp,name=How To Use STL Sort
#include <algorithm>
using namespace std;
#define N 20
int a[N];
bool cmp(int x, int y){
    return x < y;
}
int main() {
    sort(a, a + N, cmp);
    return 0;
}
```
