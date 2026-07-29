## ok() vs Ok()

1. .ok turns Result into Option
2. Ok is one type of Enum Result

ok()是为了拆解 Result
Ok 是制造一个 Result

> 相似的还有 Err 和 .err()：

let r: Result<i32, &str> = Err("错");
let o: Option<&str> = r.err();  // Some("错")

let r: Result<i32, &str> = Ok(42);
let o: Option<&str> = r.err();  // None

## map map_err
组合子
将容器内的值做变换
Option - Result - iterator
something.map_err().map(...)

## .ok()

> Result -> Option
```rust
Ok(42).ok()     // Some(42)
Err("坏了").ok() // None（"坏了"被丢掉了）
```

## .ok_or() / .ok_or_else()

> Option -> Result

```rust
Some(42).ok_or("错了")   // Ok(42)
None.ok_or("错了")        // Err("错了")

None.ok_or_else(|| format!("出错了"))  // Err("出错了")
// 闭包只在 None 时执行，Ok 时不会执行

```

## ?
> 成功久拆开给我，失败就提前return

```rust
let n = "42".parse::<i32>()?;
// Ok(42)  →  n = 42  （拆开，继续往下走）
// Err(e)  →  return Err(e)  （整个函数结束）

```
