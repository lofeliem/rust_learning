# Rust 内存模型详解（栈、堆、所有权、Rc、与 Java/Python 对比）

## 一、栈（Stack）与堆（Heap）的核心区别

| 特性 | 栈（Stack） | 堆（Heap） |
|------|-----------|----------|
| **分配方式** | 后进先出（LIFO） | 任意位置分配 |
| **速度** | ⚡ 极快（只需移动栈顶指针） | 🐢 较慢（需要找空闲空间） |
| **大小** | 编译时确定，固定大小 | 运行时动态决定，可伸缩 |
| **生命周期** | 作用域结束自动弹出 | 需通过所有权机制释放 |
| **存储内容** | 局部变量、函数参数、返回地址 | 动态数据（`Vec`、`String`、`Box` 等） |

```rust
fn main() {
    // 栈上分配 — 大小在编译时已知
    let x = 42;                // i32，固定 4 字节 → 栈
    let b = true;              // bool，固定 1 字节 → 栈
    let arr = [1, 2, 3];       // [i32; 3]，固定 12 字节 → 栈

    // 堆上分配 — 大小在运行时才确定
    let s = String::from("hello"); // 数据在堆上，指针/长度/容量在栈上
    let v = vec![1, 2, 3, 4];      // 数据在堆上，指针/长度/容量在栈上
    let b = Box::new(42);          // 42 在堆上，指针在栈上
}
```

---

## 二、所有权转移（Ownership Transfer / Move）

### 核心规则

> **每个值在任意时刻只有一个所有者。当这个值被赋给另一个变量或传给函数时，所有权会"转移"，原变量不能再使用。**

### 栈上的类型 — Copy

```rust
let x = 42;
let y = x;      // i32 实现了 Copy trait，这是"拷贝"，不是转移
println!("{}", x); // ✅ 没问题，x 还能用
```

基本类型（i32、bool、f64 等）实现了 `Copy trait`，赋值时是**按位复制**，原来的变量依然有效。

### 堆上的类型 — Move

```rust
let s1 = String::from("hello");
let s2 = s1;               // ⚠️ 所有权从 s1 转移到 s2

println!("{}", s1);        // ❌ 编译错误！s1 已被"移动"
println!("{}", s2);        // ✅ 正常
```

**内存示意图：**
```
// let s1 = String::from("hello") 之后：
栈：s1 = (ptr → "hello", len: 5, cap: 5)
堆："hello"

// let s2 = s1 之后：
栈：s2 = (ptr → "hello", len: 5, cap: 5)
堆："hello"
s1 → Rust 编译器标记为"已失效"

// 💡 堆数据没有被拷贝！只是栈上的指针"转移"了
```

### 为什么这样设计？

如果 `let s2 = s1` 做的是**深拷贝**，之后 `s1` 和 `s2` 各自释放同一块堆内存，就会造成 **双重释放（double free）**。

Rust 的解决方案：**所有权转移 + 编译器静态检查**
- 赋值或传参时，栈上的指针直接"搬过去"，不做堆数据拷贝
- 原变量立即失效（编译器阻止你再用它）
- 当新所有者离开作用域时，由它释放堆内存

### 所有权转移发生的场景

```rust
// 1. 变量赋值
let a = String::from("hello");
let b = a;           // 转移

// 2. 函数传参
fn take_ownership(s: String) { /* s 获得所有权 */ }
let s = String::from("world");
take_ownership(s);   // 转移，之后 s 失效

// 3. 函数返回值
fn give_back() -> String {
    String::from("hello")
}
let s = give_back();

// 4. 如何既用值又不让原变量失效？
// 方式一：克隆（显式深拷贝）
let s1 = String::from("hello");
let s2 = s1.clone();   // ✅ 明确开销，堆数据被复制
println!("{}", s1);    // ✅ s1 依然有效

// 方式二：借用（引用）——更常用的方式
let s1 = String::from("hello");
let s2 = &s1;           // s2 借用了 s1 的引用，不转移所有权
println!("{}", s1);     // ✅ s1 仍然有效
println!("{}", s2);     // ✅ s2 只是阅读者
```

---

## 三、深入：为什么 double free 是安全漏洞？

### double free 的本质

```c
// C 语言中的 double free
char* s1 = (char*)malloc(16);
char* s2 = s1;       // s2 指向同一块内存（没有所有权概念）

free(s1);            // 第一次释放，正常
free(s2);            // ❌ 第二次释放同一块内存！
```

这不只是"程序崩溃"的问题——它常被攻击者利用实现**任意代码执行**。

### 空闲链表（free list）是什么

堆管理器维护一个"空闲块列表"来追踪哪些内存是可用的。关键：**这个链表写在内存块自身的头部**。

```
每个空闲内存块的结构：
┌──────────────────────────────┐
│ 元数据（header）              │
│   fd（forward ptr）→ 下一个空闲块 │
│   bk（backward ptr）→ 上一个空闲块 │
├──────────────────────────────┤
│ 用户数据区域（原数据还在！）    │
└──────────────────────────────┘
```

free 之后，内存块的**用户数据并没有被清空**，只是头部写入了链表指针。

### 攻击链条

```
前提：存在两个 bug
  ① double free（同一块内存释放两次）
  ② use-after-free（释放后继续使用）

攻击步骤：
1. malloc 得到内存块 A（地址 0x1000）
2. 写入正常数据
3. free(A)                    → A 加入空闲链表
4. 通过 use-after-free bug    → 攻击者在 A 中写入伪造的链表指针（如指向 0xDEAD）
5. free(A) 再次               → 堆管理器看到伪造的指针 → 把 0xDEAD 也加入链表
6. 下一次 malloc()            → 返回 0xDEAD，攻击者可以读写任意内存地址！
```

利用结果：覆盖函数指针、返回地址、权限标志 → **任意代码执行**。

Rust 的所有权转移在**编译时**就彻底杜绝了这种可能性。

---

## 四、Rc\<T\>（引用计数指针）

### 为什么需要 Rc？

Rust 的默认规则是"一个值只有一个所有者"。但有些场景需要**多个变量共享同一份只读数据**：

```rust
struct Person {
    name: String,
    followers: Vec<???>,  // 这里填什么？
}
// Alice 关注 Bob，Charlie 也关注 Bob
// Bob 只有一个，不是三个副本
```

### 不用 Rc 的尝试都失败

**尝试 1：`Box<Person>`**
```rust
alice.followers.push(Box::new(bob));
charlie.followers.push(Box::new(bob));  // ❌ bob 已被移走！
```
问题：一个值一个所有者，Bob 只能给一个人。

**尝试 2：`&Person`（引用）**
```rust
people[1].followers.push(&people[0]);  // ❌ 编译错误！
// Vec 扩容会导致 people[0] 的地址改变，引用变成悬垂指针
```
问题：生命周期不好管理，Vec 扩容会让引用失效。

### Rc 的解决方式

```rust
use std::rc::Rc;

struct Person {
    name: String,
    followers: Vec<Rc<Person>>,
}

let bob = Rc::new(Person { name: "Bob".into(), followers: vec![] });

let alice = Person { name: "Alice".into(), followers: vec![Rc::clone(&bob)] };
let charlie = Person { name: "Charlie".into(), followers: vec![Rc::clone(&bob)] };

println!("引用计数: {}", Rc::strong_count(&bob));  // 3
```

**内存示意图：**
```
栈：bob ──┐
栈：alice.followers[0] ─┤
栈：charlie.followers[0] ─┤
                         ↓
堆：[Person: "Bob" | 计数: 3]
                ↑
        三个人都共享这份数据

当 bob、alice、charlie 都超出作用域时：
计数从 3 → 2 → 1 → 0 → 自动释放内存
```

### Rc 的核心特性

- **引用计数在堆上**，`Rc::clone` 只复制指针、计数 +1，不是深拷贝
- **只能只读访问**（不能修改内部数据）
- 需要**配合 `RefCell`** 才能实现"共享 + 修改"
- **只能在单线程用**（多线程用 `Arc<T>`）

### Rc vs 普通引用 &T

| | `&T` 引用 | `Rc<T>` |
|--|----------|---------|
| 生命周期 | 编译时确定 | 运行时确定 |
| 性能 | 零开销 | clone 时原子操作 |
| 适用场景 | 明确生命周期 | 共享所有权不确定 |
| 是否转移所有权 | 不转移，只是借用 | 不转移，共享所有权 |

### 关键理解：为什么 Rc 不怕 Vec 扩容？

```rust
// &people[0] 存的是 "Rc 指针在 Vec 缓冲区里的地址"
// Vec 扩容 → 缓冲区搬家 → 这个地址失效

// Rc 指针存的是 "堆上数据的地址"  
// Vec 扩容 → Rc 指针本身被 Rust 自动搬到新位置
// 但 Rc 指针指向的堆数据没变 → 永远有效
```

类比：`&people[0]` = 记下朋友的"当前住址"（搬家就废了）；Rc = 记下朋友的"手机号"（不管搬到哪都能找到）。

---

## 五、Rust vs Java/Python：内存哲学对比

### 默认分配策略

| 语言 | 默认分配位置 | 堆分配方式 |
|------|------------|-----------|
| Rust | **栈**（能栈上就栈上） | 显式选择（`Box`、`Vec`、`String`、`Rc`） |
| Java | **堆**（几乎所有对象都在堆） | 隐式发生（`new` 关键字） |
| Python | **堆**（一切皆对象） | 隐式发生（对象创建） |

### 一个简单结构体的内存分布

```rust
// Rust
struct User {
    name: String,  // 栈上 24 字节（ptr+len+cap），但数据体在堆
    age: u8,       // 栈上 1 字节
}
let u = User { name: String::from("Alice"), age: 30 };
// 栈：[name.ptr][name.len][name.cap][age]  ← User 本身在栈上
// 堆："Alice"                                ← 只有 String 数据体在堆
// 只跳转 1 次
```

```java
// Java
class User { String name; byte age; }
User u = new User("Alice", 30);
// 栈：[引用 → 堆上的 User 对象]
// 堆：[User 对象 | name引用 | age]
//       name引用 → 堆上 String 对象
//       String → 堆上 char[]
// 跳转 3 次！
```

### 为什么 Rust 默认栈分配性能更好？

**1. 栈分配 = O(1)，且无 GC**
- Rust：栈指针移动，作用域结束立即释放
- Java：堆分配可能需要 GC 腾空间，释放时间不确定

**2. 缓存友好**

```rust
// Rust：连续排列
let points = vec![Point { x: 1.0, y: 2.0 }; 1000];
// 内存：[P0:x][P0:y][P1:x][P1:y][P2:x][P2:y]...
// CPU 一次缓存行（64B）读入 4 个 Point → 缓存命中率极高
```

```java
// Java：对象散落
Point[] points = new Point[1000];
// 数组存的是指针： [→P0][→P1][→P2]...
// P0、P1、P2 在堆上不同位置
// 每次遍历都要指针跳转 → 缓存反复失效
```

**实际基准测试**（1000 万个 Point 求和）：

| 方式 | 时间 |
|------|------|
| Rust `Vec<Point>` | ~35ms |
| Java `Point[]`（1000 万个 `new Point()`）| 数秒（含 GC） |
| Java `double[]` 存连续数据 | ~25ms（和 Rust 一样快） |

> Java **如果也用连续数组**（如 `double[]`），可以和 Rust 一样快。差距源于**默认习惯**——Java 程序员倾向于 `new Point()`，而 Rust 默认就是连续的。

### 但 Rust 不是所有情况都连续

| 数据结构 | 内存布局 | 缓存友好？ |
|---------|---------|-----------|
| `[i32; N]`、`Vec<i32>` | 连续 | ✅ 极高 |
| `struct Point { x, y }` | 连续 | ✅ 高 |
| `Vec<User>`（含 String） | **User 连续，但 String 数据体在别处** | ⚠️ 部分连续 |
| `Box<T>`、`Rc<T>` | 指针在栈，数据在堆 | ❌ 一次跳转 |
| `LinkedList<T>` | 节点散落堆上 | ❌ 低 |
| `HashMap<K,V>` | 桶连续，链表散落 | ⚠️ 看情况 |
| `Vec<Box<i32>>` | 指针连续，数据散落 | ⚠️ 读指针快，读数据慢 |

Rust 真正的优势不是"绝对连续"，而是：**你能从类型签名看出内存布局，并且有权选择用什么布局。**

### 字符串拼接的对象开销

```java
// Java
String s = "";
for (int i = 0; i < 1000; i++) {
    s = s + i;  // 每次创建新的 String 对象
}
// 创建 1000+ 临时对象，GC 压力大
// 优化：StringBuilder
```

```python
# Python
s = ""
for i in range(1000):
    s = s + str(i)  # 同样创建 1000+ 中间对象
# 优化：列表 join
```

```rust
// Rust
let mut s = String::new();
for i in 0..1000 {
    s.push_str(&i.to_string());  // 直接追加，容量不够时 reallocate
}
// reallocate 次数约 log₂(1000) ≈ 10 次
// 创建的对象数量远少于 Java/Python
```

---

## 六、总结

| 维度 | Rust | Java / Python |
|------|------|--------------|
| **默认内存位置** | 栈 | 堆 |
| **内存分布** | 默认连续，可选择不连续 | 默认不连续 |
| **释放机制** | 作用域结束 drop（编译时确定） | GC 运行时扫描 |
| **缓存友好性** | 高（默认连续布局） | 低（默认散落） |
| **性能可预测性** | ✅ 零开销抽象，可预测 | ❌ 有 GC 停顿 |
| **开发便利性** | 需要理解所有权 | 不用管内存，随便 `new` |

**Rust 的设计哲学：默认栈分配，显式堆分配——把性能控制权给你，代价是需要理解所有权。**
**Java/Python 的设计哲学：一切在堆上，GC 兜底——把开发便利性给你，代价是运行时的性能损耗。**
