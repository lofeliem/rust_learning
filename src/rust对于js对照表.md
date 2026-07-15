# Rust ↔ JS 对照表

> Rust 很多概念在 JS 里其实都有，只是写法不一样。这里帮你一个一个对上。

---

## 1. 变量声明：`let` ≈ JS 的 `let` / `const`

### JS
```js
let x = 5;        // 可变
const y = 10;     // 不可变（常量）
let name = "张三";
```

### Rust
```rust
let x = 5;        // 默认不可变（相当于 JS 的 const）
let mut y = 10;   // mut = 可变（相当于 JS 的 let）
let name = "张三";
```

**关键区别**：

| JS | Rust |
|----|------|
| `let x = 5` → 可变 | `let x = 5` → **不可变**（不能改） |
| `const y = 5` → 不可变 | `let mut y = 5` → 可变 |
| 默认可变 | 默认不可变，要加 `mut` 才能改 |

### Rust 示例
```rust
let x = 5;
// x = 6;  // ❌ 编译报错！x 默认不可变

let mut y = 5;
y = 6;        // ✅ 加了 mut，可以改
```

**翻译成 JS 思维**：Rust 的 `let` 相当于 JS 的 `const`，Rust 的 `let mut` 相当于 JS 的 `let`。

---

## 2. 类型标注 ≈ JS 的 TypeScript

### JS / TS
```ts
let name: string = "张三";
let age: number = 25;
```

### Rust
```rust
let name: &str = "张三";    // &str = 字符串
let age: i32 = 25;          // i32 = 32位整数
```

**常见的 Rust 类型**：

| Rust 类型 | 相当于 JS | 说明 |
|-----------|----------|------|
| `i32` | `number`（整数） | 32位整数，最常用 |
| `f64` | `number`（小数） | 64位浮点数，默认小数类型 |
| `bool` | `boolean` | `true` / `false` |
| `char` | — | 单个字符，如 `'A'` |
| `String` | `string` | 可变字符串，能增删改 |
| `&str` | `string`（只读） | 字符串字面量，如 `"hi"` |

```rust
let a: i32 = 100;        // 整数
let b: f64 = 3.14;       // 小数
let c: bool = true;      // 布尔
let d: char = 'A';       // 单个字符（注意是单引号）
let e: String = String::from("hello");  // 字符串
let f: &str = "hello";                 // 字符串字面量
```

---

## 3. 函数 ≈ JS 的函数

### JS
```js
function add(a, b) {
    return a + b;
}

// 箭头函数
const add = (a, b) => a + b;
```

### Rust
```rust
fn add(a: i32, b: i32) -> i32 {  // -> 后面是返回值类型
    a + b                         // 没有分号 = return a + b
}

// 也可以显式写 return
fn add(a: i32, b: i32) -> i32 {
    return a + b;
}
```

**关键区别**：

| JS | Rust |
|----|------|
| `function add(a, b)` | `fn add(a: i32, b: i32) -> i32` |
| 参数不用写类型 | **参数必须写类型** |
| `return a + b;` | `a + b`（不加分号=返回）或 `return a + b;` |
| `()` 表示函数 | `fn` 声明函数 |

---

## 4. 结构体 `struct` ≈ JS 的 `对象` / 类

### JS
```js
// 普通对象
let user = {
    name: "张三",
    age: 25,
};

console.log(user.name);   // "张三"

// 类
class User {
    constructor(name, age) {
        this.name = name;
        this.age = age;
    }
}
let u = new User("张三", 25);
```

### Rust
```rust
// 定义结构体（相当于 JS 定义"长什么样"）
struct User {
    name: String,
    age: i32,
}

// 创建结构体实例（相当于 JS 的 new）
let user = User {
    name: String::from("张三"),
    age: 25,
};

// 访问字段
println!("{}", user.name);  // "张三"
```

### 结构体加方法（≈ JS 的 class 方法）

### JS
```js
class User {
    constructor(name, age) {
        this.name = name;
        this.age = age;
    }
    sayHi() {
        console.log(`你好，我是${this.name}`);
    }
}
let u = new User("张三", 25);
u.sayHi();
```

### Rust
```rust
struct User {
    name: String,
    age: i32,
}

// impl = implementation（实现），给结构体加方法
impl User {
    fn say_hi(&self) {                     // &self ≈ JS 的 this
        println!("你好，我是{}", self.name);
    }
}

let user = User {
    name: String::from("张三"),
    age: 25,
};
user.say_hi();  // "你好，我是张三"
```

**对照表**：

| Rust | JS |
|------|----|
| `struct User { ... }` | `class User { ... }` 或普通对象 |
| `user.name` | `user.name` |
| `impl User { fn ... }` | 类里面的方法 |
| `&self` | `this` |
| `user.say_hi()` | `user.sayHi()` |

---

## 5. 枚举 `enum` ≈ JS 的常量或联合类型

### JS
```js
// JS 模拟枚举
const Color = {
    Red: "red",
    Green: "green",
    Blue: "blue",
};

let c = Color.Red;
```

### Rust
```rust
enum Color {
    Red,
    Green,
    Blue,
}

let c = Color::Red;  // 注意是 :: 不是 .
```

### 枚举带数据（Rust 独有，JS 没有）

```rust
// 每个枚举值可以"携带"不同的数据
enum Message {
    Quit,                              // 没有数据
    Move { x: i32, y: i32 },           // 带一个结构体
    Write(String),                     // 带一个字符串
    ChangeColor(i32, i32, i32),        // 带三个数字
}

let msg1 = Message::Write(String::from("你好"));
let msg2 = Message::Move { x: 10, y: 20 };

// 用 match 取出不同枚举里的数据
match &msg1 {
    Message::Write(text) => println!("{}", text),
    Message::Move { x, y } => println!("移动到 {}, {}", x, y),
    Message::Quit => println!("退出"),
    Message::ChangeColor(r, g, b) => println!("颜色: {}, {}, {}", r, g, b),
}
```

**JS 没有对应功能**，最接近的是 TypeScript 的联合类型 + 对象：

```ts
// TS 勉强类似
type Message =
    | { type: "Quit" }
    | { type: "Move"; x: number; y: number }
    | { type: "Write"; text: string };

let msg: Message = { type: "Write", text: "你好" };
```

---

## 6. 循环：Rust 的所有 for 写法

> Rust 没有 JS 的 `for (let i = 0; i < n; i++)` 这种 C 风格循环。
> Rust 的 for 只能遍历"可迭代的东西"——数组、范围、迭代器等。

---

### 6.1 基本 for 遍历

#### JS
```js
let arr = ["甲", "乙", "丙"];
for (let item of arr) {
    console.log(item);  // 甲, 乙, 丙
}
```

#### Rust
```rust
let arr = ["甲", "乙", "丙"];

for item in arr {
    //   ↑    ↑
    // 变量  遍历的东西
    println!("{}", item);  // 甲, 乙, 丙
}
```

**注意**：这样遍历会把数组的**所有权**拿走进循环里，循环完后数组就不能用了。

---

### 6.2 遍历引用（推荐，不拿走所有权）

#### JS
```js
let arr = ["甲", "乙", "丙"];
for (let item of arr) {
    console.log(item);
}
console.log(arr);  // arr 还在
```

#### Rust（加 `.iter()`）
```rust
let arr = ["甲", "乙", "丙"];

for item in arr.iter() {
    //   ↑    ↑
    //  item 类型是 &字符串（引用），不是字符串本身
    println!("{}", item);  // 甲, 乙, 丙
}

println!("{:?}", arr);  // ✅ arr 还在，因为只是借出去
```

**初学者经验**：**遍历数组时无脑加 `.iter()`**，这样数组还能继续用。

---

### 6.3 带索引遍历：`.enumerate()`

#### JS
```js
let arr = ["甲", "乙", "丙"];

arr.forEach((item, i) => {
    console.log(i, item);  // 0 甲, 1 乙, 2 丙
});
```

#### Rust
```rust
let arr = ["甲", "乙", "丙"];

for (i, item) in arr.iter().enumerate() {
    //   ↑      ↑             ↑
    // (索引, 值)  对迭代器加编号
    println!("{} {}", i, item);  // 0 甲, 1 乙, 2 丙
}
```

**拆开看 `.enumerate()` 做了什么**：
```rust
// 不加 .enumerate()——只有值，没有索引
for item in arr.iter() {
    println!("{}", item);  // 只有值
}

// 加 .enumerate()——变成 (索引, 值) 对
for (i, item) in arr.iter().enumerate() {
    println!("{}: {}", i, item);  // 0: 甲, 1: 乙, 2: 丙
}
```

**本质**：把 `"甲"`, `"乙"`, `"丙"` 变成 `(0, "甲")`, `(1, "乙")`, `(2, "丙")` 这样的元组对。

---

### 6.4 数字范围循环（代替 JS 的 `for (let i = 0; i < n; i++)`）

#### JS
```js
for (let i = 0; i < 5; i++) {
    console.log(i);  // 0, 1, 2, 3, 4
}
```

#### Rust
```rust
// 0..5 表示：从 0 到 4（不包含 5）
for i in 0..5 {
    //   ↑
    //  i 就是数字：0, 1, 2, 3, 4
    println!("{}", i);
}

// 如果需要包含 5（0 到 5），用 ..=5
for i in 0..=5 {
    println!("{}", i);  // 0, 1, 2, 3, 4, 5
}
```

**对照表**：

| JS | Rust |
|----|------|
| `for (let i = 0; i < 5; i++)` | `for i in 0..5` |
| `i < n`（不含 n） | `0..n`（不含 n） |
| `i <= n`（含 n） | `0..=n`（含 n） |
| `i++` | 自动 +1，不用写 |
| `i += 2` 或 `i = i + 2` | `.step_by(2)`：`(0..10).step_by(2)` |

```rust
// 按步长 2 遍历
for i in (0..10).step_by(2) {
    println!("{}", i);  // 0, 2, 4, 6, 8
}
```

---

### 6.5 用索引访问数组元素（如果你非要这么写）

#### JS
```js
let arr = ["甲", "乙", "丙"];
for (let i = 0; i < arr.length; i++) {
    console.log(i, arr[i]);
}
```

#### Rust
```rust
let arr = ["甲", "乙", "丙"];

// 不推荐这样写，但如果你习惯了 JS 的写法：
for i in 0..arr.len() {
    println!("{} {}", i, arr[i]);
}

// 👍 推荐这样写（更 Rust 风格）：
for (i, item) in arr.iter().enumerate() {
    println!("{} {}", i, item);
}
```

---

### 6.6 遍历字符串的每个字符

#### JS
```js
let s = "你好吗";
for (let ch of s) {
    console.log(ch);  // 你, 好, 吗
}
```

#### Rust
```rust
let s = "你好吗";

// .chars() 把字符串变成字符迭代器
for ch in s.chars() {
    println!("{}", ch);  // 你, 好, 吗
}
```

---

### 6.7 所有写法速查表

| 你想做的事 | JS | Rust |
|-----------|----|------|
| 遍历数组（只读） | `for (let item of arr)` | `for item in arr.iter()` |
| 遍历数组（带索引） | `arr.forEach((item, i) => ...)` | `for (i, item) in arr.iter().enumerate()` |
| 数字循环 0..n | `for (let i = 0; i < n; i++)` | `for i in 0..n` |
| 数字循环 0..=n | `for (let i = 0; i <= n; i++)` | `for i in 0..=n` |
| 步长循环 | `for (let i = 0; i < n; i += 2)` | `for i in (0..n).step_by(2)` |
| 用索引取数组值 | `arr[i]` | `arr[i]` |
| 遍历字符串字符 | `for (let ch of str)` | `for ch in str.chars()` |
| 跳出循环 | `break` | `break` |
| 跳到下一次循环 | `continue` | `continue` |
| 带标签跳出多层 | 没有（只能用函数 return） | `'outer: for ... { for ... { break 'outer } }` |

**初学者口诀**：
- **遍历元素** → `for item in arr.iter()`
- **想要索引** → `.enumerate()` 加上，`for (i, item)` 接住
- **数字循环** → `for i in 0..n`
- **拿不准** → 写 `for item in 东西.iter()` 一般不会错

---

## 7. 双层循环里返回 `[a, b]` ≈ JS 的 `return [a, b]`

### 场景

从一个二维数组（或两个数组的遍历）中找到第一对符合条件的数据，直接返回。

### JS

```js
let arr1 = [1, 2, 3];
let arr2 = ['a', 'b', 'c'];

for (let i = 0; i < arr1.length; i++) {
    for (let j = 0; j < arr2.length; j++) {
        if (arr1[i] === 2 && arr2[j] === 'b') {
            console.log(i, j);     // 打印索引
            // 返回 [a, b]——在函数里直接 return
        }
    }
}
```

### Rust 方式1：带标签的 `break` + 返回值

```rust
let arr1 = [1, 2, 3];
let arr2 = ['a', 'b', 'c'];

let result: Option<(usize, usize)> = 'outer: loop {
    //   ↑ 标签名随便起       ↑ 带返回值的 loop
    for (i, a) in arr1.iter().enumerate() {
        for (j, b) in arr2.iter().enumerate() {
            if *a == 2 && *b == 'b' {
                break 'outer Some((i, j));
                //    ↑        ↑
                //  跳出外层   返回一个 Option
            }
        }
    }
    break None;  // 全部遍历完没找到，返回 None
};

if let Some((i, j)) = result {
    println!("找到了: {}, {}", i, j);
}
```

**关键点**：

| 概念 | 说明 |
|------|------|
| `'outer: loop { ... }` | 给外层循环取个名字叫 `'outer` |
| `break 'outer 值` | 直接跳出外层循环并返回一个值 |
| `Option<(usize, usize)>` | 返回值类型——可能是 `Some(找到的)` 或 `None`（没找到） |
| `*a` 的 `*` | 因为 `a` 是引用，需要解引用才能比较值 |

### Rust 方式2：用迭代器 + `.find()`（更 Rust 风格）

```rust
let arr1 = [1, 2, 3];
let arr2 = ['a', 'b', 'c'];

let result: Option<(usize, usize)> = arr1
    .iter()
    .enumerate()
    .flat_map(|(i, a)| {
        // 对 arr1 的每个元素，生成 arr2 中所有 (索引, 值) 组合
        std::iter::repeat(i).zip(arr2.iter().enumerate())
    })
    .find(|(_, (_, b))| **b == 'b' /* 加条件 */)
    .map(|(i, (j, _))| (i, j));

// 这样写太复杂了，不推荐新手用
```

**新手推荐用方式1（`'outer loop + break`）**，更容易理解。

### 更常用的简化版：只在一层循环里返回

```rust
// 场景：在一个数组里找到第一个符合条件的元素
let arr = [(1, 'a'), (2, 'b'), (3, 'c')];

// 用 find——直接返回第一个匹配的引用
let found: Option<&(i32, char)> = arr.iter().find(|(x, _)| *x == 2);

if let Some((i, c)) = found {
    println!("找到了: {}, {}", i, c);  // 2, 'b'
}
```

### 对照表

| JS | Rust |
|----|------|
| `for ... for ... if(条件) { return [a, b] }` | `'outer: loop { for ... for ... if(条件) { break 'outer Some((a, b)) } }` |
| `return [a, b]`（在函数里） | `break 'outer 值`（带标签跳出） |
| 没找到 → 继续执行后面的代码 | 没找到 → `break None` |
| 找到的结果是数组 `[a, b]` | 找到的结果是 `Option<(a, b)>`，用 `if let Some(...)` 拆开 |

**初学者口诀**：**双层循环想提前返回 → 外层加 `'outer: loop`，用 `break 'outer Some(...)` 杀出来。**

---

## 8. 引用 `&` ≈ JS 的"只读传参"

### JS
```js
function printName(name) {
    console.log(name);  // 只是看看，不改变原值
}

let s = "张三";
printName(s);          // 传进去，原来的 s 还在
```

### Rust
```rust
fn print_name(name: &String) {   // & 表示"借用"
    println!("{}", name);
}

let s = String::from("张三");
print_name(&s);                 // &s = 把引用传进去
println!("{}", s);              // ✅ s 还在，因为只是"借"出去
```

### 如果不加 `&` 会怎样？

```rust
fn take_name(name: String) {    // 没有 &，所有权被拿走
    println!("{}", name);
}  // 这里 name 被销毁

let s = String::from("张三");
take_name(s);                   // s 被"移"进函数里了
// println!("{}", s);           // ❌ 编译报错！s 已经没了
```

**对照表**：

| Rust | JS |
|------|----|
| `&name` | `name`（直接传） |
| `fn foo(x: &String)` | `function foo(x) { ... }` |
| 不加 `&` → 所有权转移 | 没有这个概念 |
| 加 `&` → 借用，原变量还能用 | JS 一直都能用 |

**初学者经验**：**拿不准的时候，函数参数和传参都加 `&`**，一般不会错。

```rust
// 入门阶段无脑用 & 的模板
fn print(x: &String) {         // 参数加 &
    println!("{}", x);
}

let s = String::from("hello");
print(&s);                      // 传参也加 &
println!("{}", s);              // ✅ 还能用
```

---

## 9. `Option` ≈ JS 里的 `变量可能为 null`

### JS
```js
let name = "张三";   // 有值
let name = null;     // 没值
```

### Rust
```rust
let name: Option<String> = Some(String::from("张三"));  // 有值
let name: Option<String> = None;                        // 没值
```

**翻译**：Rust 把"有值"和"没值"做成了两个不同的东西（`Some` 和 `None`），而不是像 JS 那样用一个 `null` 搞定。

---

## 10. 存值：`Some(...)` / `None` ≈ JS 直接赋值

### JS
```js
// 把值存进去，不需要额外包装
let name = "张三";
let name = null;
```

### Rust
```rust
// 有值要用 Some 包一下 —— 相当于"装进盒子里再存"
let name: Option<String> = Some(String::from("张三"));

// 没值直接 None
let name: Option<String> = None;
```

**记住**：`let` 声明的时候，`=` 右边是个值，直接写 `Some(...)` 或 `None`。

---

## 11. 取值：`match` / `if let` ≈ JS 的 `if (x !== null)`

### JS
```js
if (name !== null) {
    console.log(name);  // 直接用
}
```

### Rust — `if let`（推荐，简洁）
```rust
if let Some(v) = &name {
    println!("{}", v);  // v 就是里面的值
}
```

### Rust — `match`（类似 JS 的 switch）
```rust
match &name {
    Some(v) => println!("{}", v),
    None => {},  // 空值，什么都不做
}
```

**翻译**：

| JS | Rust |
|----|------|
| `if (name !== null)` | `if let Some(v) = &name` |
| `console.log(name)` | `println!("{}", v)` |

---

## 12. 把 Option 串起来 —— 完整对比

### JS
```js
let name = "张三";       // 存值

if (name !== null) {    // 取值
    console.log(name);
}
```

### Rust
```rust
let name: Option<String> = Some(String::from("张三"));  // 存值（用 Some 包一下）

if let Some(v) = &name {                                // 取值（拆开 Some）
    println!("{}", v);
}
```

---

## 13. 常见错误速查

| 你想写的（JS 思维） | Rust 正确写法 | 解释 |
|---------------------|--------------|------|
| `let x = 5` → 之后改 `x = 6` | `let mut x = 5` → `x = 6` | Rust 默认不可变，要加 `mut` |
| `function add(a, b) { return a + b; }` | `fn add(a: i32, b: i32) -> i32 { a + b }` | 要写类型，不加分号=返回 |
| `let name = "张三"` | `let name: Option<String> = Some(String::from("张三"))` | Rust 要显式声明"可能有空" |
| `if (name != null) { ... }` | `if let Some(v) = &name { ... }` | 用 `if let` 拆包 |
| `console.log(name)` | `println!("{}", v)` | 拆出来后的 `v` 才等于 JS 的 `name` |
| `user.name`（对象） | `user.name`（结构体） | 一样 |
| `class User { sayHi() { ... } }` | `impl User { fn say_hi(&self) { ... } }` | `&self` ≈ `this` |
| `Color.Red`（常量） | `Color::Red`（枚举） | Rust 用 `::` 不是 `.` |
| `fn foo(x) { ... } foo(s)` | `fn foo(x: &String) { ... } foo(&s)` | 加 `&` 借出，不加 `&` 交出 |
| `match x { ... }` 末尾忘加分号 | 记得加 `;` | match 是表达式，末尾要 `;` |

---

## 14. 一句话记住

| 场景 | JS | Rust |
|------|----|------|
| **声明变量** | `let x = 5` | `let x = 5`（不可变）/ `let mut x = 5`（可变） |
| **定义函数** | `function add(a, b) { ... }` | `fn add(a: i32, b: i32) -> i32 { ... }` |
| **定义结构体** | `class User { ... }` | `struct User { ... }` |
| **结构体方法** | `sayHi() { ... }` 里面用 `this` | `fn say_hi(&self) { ... }` 里面用 `self` |
| **枚举** | 没直接对应，用常量模拟 | `enum Color { Red, Green }` |
| **引用（借用）** | 直接传 | 加 `&`：`fn foo(x: &String)` |
| **存值（可能为空）** | `name = "张三"` | `let name = Some("张三")` |
| **判空取值** | `if (name !== null)` | `if let Some(v) = &name` |
| **用值** | `console.log(name)` | `println!("{}", v)` |

> Rust 就是比 JS 多了一个**"所有权"**的概念，让你必须想清楚：
> 1. 变量默认不可变（防意外修改）
> 2. 类型必须写清楚（防类型错误）
> 3. 可能为空的值必须"拆盒"（防空指针崩溃）
> 4. 传参要决定是"借出去"（`&`）还是"给出去"（没有 `&`）
>
> 刚开始觉得烦，但 Rust 编译器会在你**运行之前**就把所有潜在 bug 告诉你。