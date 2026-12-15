+++
title = "Remove SVN info from a folder"
slug = "remove-svn-info-from-a-folder"
date = 2011-02-17T10:09:02Z

[taxonomies]
topics = ["Script"]

[extra]
comments = true
tags = ["Info", "Python", "Remove", "SVN"]
wordpress_id = 143
+++

```bash,linenos
find . -name .svn -exec rm -rf {} ;
```
