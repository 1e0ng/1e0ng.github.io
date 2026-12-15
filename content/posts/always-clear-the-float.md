+++
title = 'Always "Clear" The "Float"'
slug = "always-clear-the-float"
date = 2012-07-17T16:15:34Z

[taxonomies]
topics = ["Frontend", "CSS"]

[extra]
comments = true
wordpress_id = 974
+++

Unless you really want to use Block Formatting Context, it's usually a good idea to clear the float.

<!--more-->

Look at the following html code:


```html,linenos
<ul class="list">
    <li>
        One
    </li>
    <li>
        Two
    </li>
</ul>
```

And the corresponding css code:

```css,linenos
ul.list{
    background-color:#369;
}
ul.list li{
    float:left;
}
```


The background-color style of the ul.list won't work at all.
Because the height of ul.list is 0.
Just add a "clear" div will fix this tricky.
Here is the right html code:

```html,linenos
<ul class="list">
    <li>
        One
    </li>
    <li>
        Two
    </li>
    <div class="clear">
    </div>
</ul>
```


And add the following code to the css file:

```css,linenos
.clear{
    clear:both;
}
```
