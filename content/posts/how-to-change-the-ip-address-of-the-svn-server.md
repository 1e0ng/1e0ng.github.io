+++
title = "How to change the IP address of the SVN server in checked-out project?"
slug = "how-to-change-the-ip-address-of-the-svn-server"
date = 2011-02-15T09:16:38Z

[taxonomies]
topics = ["Skills"]

[extra]
comments = true
tags = ["Change", "Check Out", "IP", "SVN"]
wordpress_id = 17
+++

```bash,linenos
find . -name entries | xargs perl -pi -e 's/OLD_IP/NEW_IP/'
```
