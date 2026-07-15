好，我把所有 for 遍历方式列成一张表，你存下来以后对照着用。

---

## 完整对照表（以 `Vec<String>` 为例）

```rust
let v = vec![String::from("a"), String::from("b")];
```

| 写法 | 循环内 x 的类型 | 能改元素吗？ | 遍历后原 v 还能用吗？ |
|------|:--------------:|:----------:|:-------------------:|
| `for x in v` | `String` | ✅ | ❌ 被消耗 |
| `for x in &v` | `&String` | ❌ | ✅ |
| `for x in &mut v` | `&mut String` | ✅ | ✅ |
| `for x in v.iter()` | `&String` | ❌ | ✅ |
| `for x in v.iter_mut()` | `&mut String` | ✅ | ✅ |
| `for x in v.into_iter()` | `String` | ✅ | ❌ 被消耗 |
| `for &x in &v` | `String`（复制/解构） | ❌ | ✅ |
| `for &x in v.iter()` | `String`（复制/解构） | ❌ | ✅ |
| `for (i, x) in v.iter().enumerate()` | `(usize, &String)` | ❌ | ✅ |
| `for x in &v`（带 `*`） | `&String`，需要 `*x` 取值 | ❌ | ✅ |

---

## 规律只有两条

**规律 1：先看右边 → 决定所有权和能否修改**

| 右边写法 | 行为 |
|----------|------|
| `in v` / `into_iter()` | **拿走所有权**，原变量失效，可以修改 |
| `in &v` / `iter()` | **只读借用**，不能改，原变量还能用 |
| `in &mut v` / `iter_mut()` | **可变借用**，可以改，原变量还能用 |

**规律 2：再看左边 → 决定要不要写 `*`**

| 左边写法 | 效果 |
|----------|------|
| `for x in ...` | x 是引用，要 `*x` 取值 |
| `for &x in ...` | 自动解构，x 直接是值，不用 `*` |
| `for (i, x) in ...` | 同时拿索引和值 |

---

## 记住这 4 种就够了

| 场景 | 写这个 |
|------|--------|
| 只看不改 | `for x in &v` |
| 只看不改+索引 | `for (i, x) in v.iter().enumerate()` |
| 要修改元素 | `for x in &mut v` |
| 不再需要原数据 | `for x in v` |

其他写法都是这 4 种的变体，本质一样。