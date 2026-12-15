+++
title = "How To Set Proxy For apt-get"
slug = "how-to-set-proxy-for-apt-get"
date = 2011-04-28T11:15:46Z

[taxonomies]
topics = ["Linux"]

[extra]
comments = true
wordpress_id = 595
+++

Before running apt-get command, run the following command:

<!--more-->

``` bash
$export http_proxy=http://<username>:<password>@<host>:<port>
```

The  and  are username and password corresponding to your proxy account. The  is the address of your proxy (either domain name or IP address). The  is the port of your proxy service, for example, 80 or 8080.

You may use this command if you don't need a username and a password to access your proxy:

```bash,linenos
$export http_proxy=http://<host>:<port>
```

You can use apt-get now.
