# &、*、None 速查表

## None = JS 的 null

```rust
let a: Option<i32> = Some(5);    // 有值
let b: Option<i32> = None;        // 没值
```

```javascript
let a = 5;            // Some(5)
let b = null;         // None
```

函数返回 `Option` 表示"可能有值，可能没有"：

```rust
fn find() -> Option<i32> {
    // 找到 → return Some(值)
    // 没找到 → return None
}
```

---

## & 和 * 啥时候加

### &（引用）— 什么时候加

**函数参数：想借用不想拿走 → 加 &**

```rust
// 要拿走所有权
fn take(p: Pet) {}          // 调用后 pet 没了
take(pet);

// 只想借用看看
fn look(p: &Pet) {}         // 调用后 pet 还在
look(&pet);

// 对比 JS：
// function look(p) {}       // JS 从来不会"拿走"，所以 rust 要 & 来借用
```

### 数组/切片参数：几乎永远加 &

```rust
fn find_big(arr: &[i32]) {}  // ✅ 标准写法
fn find_big(arr: [i32]) {}   // ❌ 极少这么写，数组很大复制不过来
```

调用时也要加 `&`：

```rust
let nums = [1, 2, 3];
find_big(&nums);   // ✅ 传引用
find_big(nums);    // ❌ 会转移所有权
```

---

### *（解引用）— 什么时候加

**从迭代器拿到的元素是引用，要比较/计算时加 \***

```rust
for num in arr.iter() {    // num 是 &i32
    // 打印：不用 *
    println!("{}", num);   // ✅ println 自动处理引用
    
    // 比较：要加 *
    if *num > 50 {         // ✅ *num 变成 i32 才能比
    if num > 50 {          // ❌ &i32 不能跟 i32 比
    
    // 赋值给变量：要加 *
    let x: i32 = *num;     // ✅
    let x: i32 = num;      // ❌ 类型不匹配
}
```

**例外：** `println!` 和 `format!` 会自动解引用，不需要 `*`。

---

## 一句话规则

| 场景 | 加啥 | 例子 |
|------|------|------|
| 函数只想看看数据 | 参数 `&`，调用 `&` | `fn f(x: &i32)` → `f(&v)` |
| 迭代器里拿到引用，要比较 | `*` | `if *item > 10` |
| 迭代器里拿到引用，要打印 | 不用加 | `println!("{}", item)` |
| 函数可能找不到东西 | 返回 `Option` | `Some(值)` / `None` |