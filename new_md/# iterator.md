# Iterator

> rust如果想for 循环一个数据（Data）时，必须是
> 1. 让Data变成迭代器(Iterator)
> 2. 反复从迭代器中拿下一个(next())


## 具体for循环流程

1. 先找当前数据类型有没有into_iter()
2. 有的就可以循环，调用next()

```
for x in data
         ⬇️
step 1: 调data.into_iter()
                  ⬇️
step 2: 获得一个 iterator
                  ⬇️
step 3: 反复调 iterator.next()
                  ⬇️
          Some(x) -> loop
          None  -> break
```

into_iter()返回的一定是满足 trait Iterator的数据类型（可调用next()）

**情况1**: 如果是自己写的 IntoIterator 肯定会指向 IntoIter, 肯定是先保证当前指向的intoiterator是满足trait iterator的

**情况2**: 如果是没有重新定义intoiterator，那需要遍历的类型数据本身肯定也是实现了iterator，默认调用的是标准库的intoiterator

## 什么时候需要额外的迭代器struct辅助

当数据结构类似容器这样，就需要

