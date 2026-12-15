+++
title = "Get The Absolute Path Of The Current Script"
slug = "get-the-path-of-the-script-in-python"
date = 2011-03-08T17:33:39Z

[taxonomies]
topics = ["Python"]

[extra]
comments = true
tags = ["Path", "Python", "Script"]
wordpress_id = 453
+++

There are a lot of methods to get the path of a script in Python, but the following method always works, even if you use py2exe or PyInstaller to compile the script to binary executable file.

<!--more-->

```python,linenos
import sys, os

print 'sys.argv[0] =', sys.argv[0]            
pathname = os.path.dirname(sys.argv[0])        
print 'path =', pathname
print 'full path =', os.path.abspath(pathname)
```

Note there is a big difference between the path of the script and the current path, ie the "." path in Windows and POSIX systems.
When you run the script from other folder, such like this:

```bash,linenos
$python bin/myscript.py
```

Then the current folder is /home/leon/, while the path of the script is /home/leon/bin.
