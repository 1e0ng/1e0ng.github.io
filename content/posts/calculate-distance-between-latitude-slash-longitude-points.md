+++
title = "Calculate distance between Latitude/Longitude points"
slug = "calculate-distance-between-latitude-slash-longitude-points"
date = 2015-08-20T01:44:20Z

[taxonomies]
topics = ["Math"]

[extra]
comments = true
+++


This page presents a variety of calculations for latitude/longitude points, with the formula and code fragments for implementing them.

All these formula are for calculations on the basis of a spherical earth (ignoring ellipsoidal effects) – which is accurate enough for most purposes [In fact, the earth is very slightly ellipsoidal; using a spherical model gives errors typically up to 0.3%].

### Distance

This uses the [haversine formula](https://en.wikipedia.org/wiki/Haversine_formula) to calculate the great-circle distance between two points – that is, the shortest distance over the earth's surface – giving an "as-the-crow-flies" distance between the points (ignoring any hills they fly over, of course!).

Haversine formula: \\(haversin\{\\left\(\\dfrac\{d\}\{r\}\\right\)\} \= haversin\{\\left\(\\phi\_2\-\\phi\_1\\right\)\} \+ \\cos\{\\phi\_1\}\\cos\{\\phi\_2\}\\\,haversin\{\\left\(\\lambda\_2\-\\lambda\_1\\right\)\}\\)

where

<div>
\[haversin(\theta) = \sin^2\left(\dfrac{\theta}{2}\right) = \dfrac{1-\cos(\theta)}{2}\]
</div>

\\(d\\) is the distance between the two points (along a great circle of the sphere)

\\(r\\) is the radius of the sphere

\\(\\phi\_1\\), \\(\\phi\_2\\): latitude of point 1 and latitude of point 2

\\(\\lambda\_1\\), \\(\\lambda\_2\\): longitude of point 1 and longitude of point 2




