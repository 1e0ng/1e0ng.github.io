+++
title = "Newton Iteration"
path = "portfolio/scientific-computation/newton-iteration"
date = 2008-05-14T16:07:34Z
include_in_feeds = false

[extra]
comments = true
+++

```matlab,linenos
%2008.5.14
clear;
syms y x z;
y=x^2-1;
z=x-y/diff(y);
t=10^6
for i=1:30
    i
    t=subs(z,x,t)
    if t==1
        break;
    end
end
```

```matlab,linenos
%2008.5.14
clear;
syms y x z;
y=(x-1)^4;
z=x-y/diff(y);
t=10
for i=1:50
    i
    t=subs(z,x,t)
    if t==1
        break;
    end
end
```
