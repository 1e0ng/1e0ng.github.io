+++
title = "VC6.0 has a stack overflow"
slug = "vc6-0-has-a-stack-overflow"
date = 2009-02-20T19:18:28Z

[taxonomies]
topics = ["Windows"]

[extra]
comments = true
tags = ["Stack Overflow", "VC6"]
wordpress_id = 240
+++

When VC6.0 breaks down due to a stack overflow, sometimes you can adjust the stack allocations to get around this problem.

Project->Settings->Link->Category->Output

Write the bytes you need in Stack allocations->Reserve.
