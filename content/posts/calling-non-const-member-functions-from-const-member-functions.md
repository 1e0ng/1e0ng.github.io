+++
title = "Calling Non-const Member Functions from Const Member Functions"
slug = "calling-non-const-member-functions-from-const-member-functions"
date = 2011-05-03T12:12:19Z

[taxonomies]
topics = ["C"]

[extra]
comments = true
wordpress_id = 641
+++

Compare the following two segments of codes. Which do you think is better?

<!--more-->

```cpp,linenos
class Array{
private:
       int a[100];
public:
       Array(){}
       int & at(int index){
           return a[index];
       }
       const int & at(int index) const  {
             return const_cast<Array*>(this)->at(index);
       }
};
```

```cpp,linenos
class Array{
private:
       int a[100];
public:
       Array(){}
       const int & at(int index)const {
             return a[index];
       }
       int & at(int index){
           return const_cast<int&>(
                  const_cast<const Array *>(this)->at(index));
       }
};
```
