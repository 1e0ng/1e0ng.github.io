+++
title = "Replace all strings in a file"
slug = "replace-all-strings-in-a-file"
date = 2011-02-15T11:52:27Z

[taxonomies]
topics = ["Python"]

[extra]
comments = false
tags = ["File", "Python", "Replace", "String"]
post_format = ["Gallery"]
wordpress_id = 20
+++

Here is the script to replace all strings in a file.

<!--more-->
```python,name=Replace Strings In A File
#!/usr/bin/python
#Created by Leon
import os, glob, re
old = "oldfile"
new = "newfile"
fin1 = open(old)
fout = open(newfile, "w")
data = fin1.readlines()
for line in data:
    fout.write(line)
    m = re.search(r"some string", line)
    if m:
        print m.group(1)
        fout.write("some new strings")
fin1.close()
fout.close()
```


You can also use the sed command:


```bash,linenos
sed -i .bk 's/OLD_STRING/NEW_STRING/g' FILE_NAME
```

As on some system, sed is at a very old version, and some useful characters cannot be recognized. In this case, you can use Perl as an alternative:

```bash,linenos
perl -e '($_ = join "",<>) =~ s/OLD_STR/NEW_STR/g; print;' OLD_FILE > NEW_FILE
```
