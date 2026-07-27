# 泛型与trait

## 简单概念

### 什么是泛型

> 泛型是个可以用来处理高度重复概念的工具，可以用来编写一份用于多种具体值的代码，可以用泛型来代替具体类型如`<i32>` `<String>`。

例如：

```rust
fn largest_i32(list: &[i32]) -> i32 {
    let mut largest = list[0];
    for &item in list.iter() {
        if item > largest {
            largest = item;
        }
    }
    largest
}
fn largest_char(list: &[char]) -> char {
    let mut largest = list[0];
    for &item in list.iter() {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
  let number_list = vec![34, 50, 25, 100, 65];
  let result = largest_i32(&number_list);
  println!("The largest number is {}", result);
  assert_eq!(result, 100);

  let char_list = vec!['y', 'm', 'a', 'q'];
  let result = largest_char(&char_list);
  println!("The largest char is {}", result);
  assert_eq!(result, 'y');
}

```
一个用来比较i32类型的数据，一个用来比较char类型数据的比较，但实际上代码基本没有什么不同，所以可以用泛型来消除这种重复

```rust
fn largest<T: PartialOrd> (list: &[T]) -> T {
//  ......
}
let number_list = vec![34, 50, 25, 100, 65];
let result = largest(&number_list);
println!("The largest number is {}", result);

let char_list = vec!['y', 'm', 'a', 'q'];
let result = largest(&char_list);
println!("The largest char is {}", result);
```

### 什么是trait

trait就类似class，但是也有区别，其目的是为了让不同类型能够实现同样的行为

```rust
trait Speak {
    fn speak(&self) -> String;  // 约定：有这个方法
}
struct Dog;
struct Cat;
impl Speak for Dog {
    fn speak(&self) -> String { "汪汪".to_string() }
}
impl Speak for Cat {
    fn speak(&self) -> String { "喵喵".to_string() }
}
fn make_sound<T: Speak>(animal: &T) {
    println!("{}", animal.speak());
}
```

#### 限制调用者的身份
泛型的问题是，约束的较少，T可以是任何类型，但是不是任何类型都具备特定类型的方法
例如
```rust
fn print_length<T>(value: &T) {
    println!("{}", value.len());
    //                 ^^^^^^^^
    // 编译器：T 是什么类型？不知道。
    // 万一是 i32 呢？i32 没有 .len()
    // 万一是 bool 呢？bool 也没有
    // 所以——拒绝编译 ❌
}
```
trait的能力之一就是限制调用者的身份，必须是满足某能力(trait)才可以调用

#### 让不同类型的数据做同样的事情
```rust
// 没有 trait，我要写两个函数
fn dog_speak(d: &Dog) { println!("汪汪") }
fn cat_speak(c: &Cat) { println!("喵喵") }
// 如果猫狗还有别的共同能力，或者新的类型实际上也具备speak，将来的代码维护起来会繁琐

// 有了 trait，一个函数搞定
trait Speak {
  fn speak();
}
impl Speak for Dog {
  fn speak() -> String {
    format!("汪汪")
  }
}
impl Speak for Cat {
  fn speak() -> String {
    format!("喵喵")
  }
}
// 如果定义一个bird 具备同样能力情况下，代码较为清晰，而makesound也不需要更改
fn make_sound<T: Speak>(t: &T) {
    println!("{}", t.speak())
}
```

#### 在别人的类型上增加能力
```rust
trait Hello {
  fn hello(&self) -> String;
}
impl Hello for String {
  fn hello(&self) -> String {
    format!("hello-{}", self)
  }
}
"张三".to_string().hello();  // ✅ "你好，张三"
```
在String能力上增加一个hello的能力（当前范围内），后续string都可以调用

#### 给我的类型增加rust的自带的生态

例如：给我的类型增加Display
```rust
struct Point {x: i32, y i32}

impl fmt::Display for Point {
  fn Display(&self, f: &mut fmt::Formatter) -> fmt::Result {
    write(f, "point-{{x:{}, y:{}}}", self.x, self.y)
  }
}
```
这样就给point增加了print(point)

### 约束trait

#### T: Trait

```rust
fn make_sound<T: Speak>(t: T)   // ← 标准写法
```

#### impl Trait
```rust
// 啰嗦版
fn make_sound<T: Speak>(t: &T) { ... }
// 简写版
fn make_sound(t: &impl Speak) { ... }
//               ↑ 参数里直接写 impl Trait，省掉 <T>
```

#### where

```rust
// 痛点：多个泛型 + 多个约束，挤在一起
fn foo<T: Display + Clone, U: PartialOrd + Debug + Copy>(a: T, b: &[U]) -> T { ... }

// where 解决：把约束下沉，签名清爽了
fn foo<T, U>(a: T, b: &[U]) -> T
where
    T: Display + Clone,
    U: PartialOrd + Debug + Copy,
{ ... }
```
#### impl<T: Trait> Struct<T>
给这个泛型结构体不同的类型赋予不同的能力
```rust
struct Wrapper<T>(T);

// 不管 T 是什么，都有 new 方法
impl<T> Wrapper<T> {
    fn new(val: T) -> Self { Wrapper(val) }
}

// 只有 T 实现了 Display，才有 print 方法
impl<T: Display> Wrapper<T> {
    fn print(&self) { println!("{}", self.0); }
}

// 只有 T 实现了 Debug，才有 debug_print 方法
impl<T: Debug> Wrapper<T> {
    fn debug_print(&self) { println!("{:?}", self.0); }
}
```

### supertrait

**用来解决什么问题：** 当 trait A 要求"凡是想实现我的类型，必须先具备某个能力"

```rust
trait Animal {
    fn name(&self) -> &str;
}

trait Pet: Animal {          // ← supertrait：想实现 Pet，必须先实现 Animal
    fn play(&self);
}

struct Dog {
    name: String,
}

impl Animal for Dog {         // ✅ 先实现 Animal
    fn name(&self) -> &str { &self.name }
}

impl Pet for Dog {             // ✅ 才能实现 Pet
    fn play(&self) { println!("{} 在玩球", self.name()); }
}

// 如果不实现 Animal 就想 impl Pet for Dog → ❌ 编译报错
```

**supertrait ≠ 继承：**

|                  | class 继承  | supertrait |
|------------------|------------|-------------
| 能拿父类的数据？    | ✅ 有字段   | ❌ 没有字段 |
| 能拿父类的方法实现？ | ✅ 继承     | ❌ 必须自己实现 |
| 目的              | 复用代码     | **设置门槛** |

supertrait 不是"继承功能"，是"继承要求"——我要求你先满足某条件，才给你后面的能力。

### 关联类型

**用来解决什么问题：** 当你写一个 trait 时，里面有个类型是"每个实现者自己定死的，不需要调用者来选择"

先看没有关联类型的时候，你会怎么做：

```rust
// 假设你要设计一个"身份系统"，每个类型都有一个 ID
//
// Student 的学号是 String
// Employee 的工号是 u32

// 没有关联类型 → 只能用泛型 trait
trait Identity<T> {
    fn id(&self) -> T;
}

struct Student {
    student_id: String,
}

impl Identity<String> for Student {
    fn id(&self) -> String { self.student_id.clone() }
}

struct Employee {
    employee_id: u32,
}

impl Identity<u32> for Employee {
    fn id(&self) -> u32 { self.employee_id }
}
```

问题：一个 Student 只能有一种 ID 类型（String），但泛型 trait 允许你写多个：
```rust
// 语法上完全合法，但逻辑上不合理
impl Identity<u32> for Student { ... }  // ❓学生有 u32 学号？
impl Identity<f64> for Student { ... }  // ❓学生有 f64 学号？
impl Identity<String> for Student { ... }
```

关联类型解决：把"一个类型只对应一个 ID 类型"这个规则写进 trait 的定义里
```rust
trait Identity {
    type IdType;                    // ← 关联类型：实现者自己定，但只能定一次
    fn id(&self) -> Self::IdType;
}

struct Student { student_id: String }
struct Employee { employee_id: u32 }

impl Identity for Student {
    type IdType = String;           // ← 定死了，Student 的 ID 永远 String
    
    fn id(&self) -> String {
        self.student_id.clone()
    }
}

impl Identity for Employee {
    type IdType = u32;              // ← 定死了，Employee 的 ID 永远 u32
    
    fn id(&self) -> u32 {
        self.employee_id
    }
}

// 不能再给 Student 实现另一个 Identity → ❌ 编译报错
```
关联类型就是在 trait 层面告诉你：对某个类型来说，这个类型是唯一的。

## 生命周期与引用有效性

> 生命周期可以与编译器沟通，具体返回引用是来自哪个生命周期

### 悬垂引用

> 生命周期的主要目的是防止悬垂引用。 悬垂引用会导致程序引用与其预期引用数据不同的数据

什么是悬垂引用？👇

```rust
fn problem<'a>() -> &'a str {
    let s = String::from("hello");
    &s // ！！s会在problem调用后销毁，而这里又返回一个已经销毁了的引用！！
}
/**
 * error[E0515]: cannot return reference to local variable `s`
   --> src/lib.rs:3:5
  |
3 |   &s
  |   ^^ returns a reference to data owned by the current function
 * */
```

为了告诉编译器当前返回的引用是跟入参同一个生命周期的，加上'a生命周期语法与编译器沟通

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
```

例如：

```rust
fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
```

编译器报错

```
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:33
  |
1 | fn longest(x: &str, y: &str) -> &str {
  |                                 ^ expected lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the
signature does not say whether it is borrowed from `x` or `y`
```

Rust 并不知道将要返回的引用是指向 x 或 y

加上即可，告诉编译器这个返回属于哪个生命周期的引用：

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
```

### 'a生命周期底层检查逻辑

```rust
fn main() {
    let s1 = String::from("long");    // ①
    let result;                        // ②
    {
        let s2 = String::from("short"); // ③
        result = longest(&s1, &s2);     // ④
    }                                    // ⑤ s2 死
    println!("{}", result);              // ⑥
}

```

编译器里有**两层东西**：

- 借用检查器（Borrow Checker）：内置的静态分析引擎，永远在跑
- 'a 标注语法：借用检查器看不懂时才需要你写的"说明书"

**借用检查器的三步检查流程：**

**第一步：画寿命区间**
扫描作用域，给每个变量标上"从哪到哪活着"

```rust
let s1 = ...;  // s1 ────────┐
let result;    // result─┐   │
{              //        │   │
let s2 = ...;  // s2 ──┐ │   │
result = ...;  //      │ │   │
}              // s2 ──┘ │← s2 死
println!(...); //        │   │
               // s1 ────┘───┘ ← s1 死（main 结束）
```

**第二步：到调用处，签合同**
编译器在编译**调用方**的代码时，**只看函数签名，不看函数体**：

> fn longest<'a>(x: &'a str, y: &'a str) -> &'a str ← 函数签名
> {

    if x.len() > y.len() { x } else { y }             ← 函数体

}

```rust
// main.rs — 调用方
fn main() {
    let result = longest(s1.as_str(), s2.as_str());
    // 编译器编译这行时，只看到了这个签名：
    //   fn longest<'a>(x: &'a str, y: &'a str) -> &'a str
    // 没有去读 longest 的函数体
}
```

因为函数体可能来自另一个 crate（你没有源码），编译器不能依赖看函数体来判断。
加了 'a 就是给编译器提供"合同条款"，让它不用看函数体也能检查。
不加 'a，多个输入引用 + 一个输出引用时，编译器不知道输出借了哪个输入的命。

根据函数签名 `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str` 翻译成合同：

```
x 借了 s1 的命 → &s1 至少活 'a 这么久
y 借了 s2 的命 → &s2 至少活 'a 这么久
result 是输出  → result 最多活 'a 这么久

'a ≤ min(s1寿命, s2寿命) = s2的寿命
result 只能活到 s2 死
```

**第三步：到使用处，查违约**

```
使用点（println!）在 s2 死之后 → 超出 'a 期限 → ❌ 悬垂引用
```

### 为什么必须标 'a？

**如果函数不返回引用，编译器就不会管：**

```rust
fn longer(x: &str, y: &str) -> usize {  // 返回 usize，不是引用
    // 不需要生命周期标注，因为返回值没有"借用"谁的生命
}
```
