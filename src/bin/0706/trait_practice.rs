// ============================================================
//  Trait + 泛型 入门练习
//  就练一件事：定义 trait → 实现 trait → 泛型函数使用 trait
//  反复练 3 遍，形成肌肉记忆
// ============================================================

// ==================== 第1题：Describe ====================
// 套路三步：
//   ① trait Describe { fn describe(&self) -> String; }
//   ② impl Describe for 某个类型 { ... }
//   ③ fn xxx<T: Describe>(x: &T) { x.describe(); }

trait Describe {
    fn describe(&self) -> String;
}

struct Cat { name: String }

impl Describe for Cat {
    fn describe(&self) -> String {
        format!("一只叫 {} 的猫 🐱", self.name)
    }
}

struct Dog { name: String }

// TODO 1-1：给 Dog 实现 Describe，模仿 Cat 的写法

impl Describe for Dog {
    fn describe(&self) -> String {
        format!("一只叫 {} 的狗 🐱", self.name)
    }
}

// TODO 1-2：写泛型函数 print_describe
// 提示：<T: Describe>(x: &T) → 函数体里调 x.describe()
fn print_describe<T: Describe>(x: &T) {
    x.describe();
}


// ==================== 第2题：Sound ====================
// 换一个 trait 名字，重复一模一样的套路

trait Sound {
    fn make_sound(&self) -> String;
}


// TODO 2-1：给 Cat 实现 Sound → "喵喵"
impl Sound for Cat {
    fn make_sound(&self) -> String {
        format!("喵喵")
    }
}
// TODO 2-2：给 Dog 实现 Sound → "汪汪"
impl Sound for Dog {
    fn make_sound(&self) -> String {
        format!("汪汪")
    }
}


// TODO 2-3：写泛型函数 print_sound
// <T: Sound>(x: &T) → 打印 make_sound()
fn print_sound<T: Sound>(animal: &T) {
    println!("{}", animal.make_sound());
}


// ==================== 第3题：泛型结构体 ====================
// 套路：struct 名<T: 某个Trait> { 字段: T }
// 然后 impl<T: 某个Trait> 结构体名<T> { ... }

// 一个简单的包装器，包装任何实现了 Describe 的东西
struct Wrapper<T: Describe> {
    inner: T,
}

// TODO 3-1：给 Wrapper<T> 实现 new 方法
// fn new(value: T) -> Self { Wrapper { inner: value } }

// TODO 3-2：给 Wrapper<T> 实现 show 方法
// fn show(&self) { 打印 self.inner.describe() }
impl<T: Describe> Wrapper<T> {
    fn new(value: T) -> Self {
        Wrapper { inner: value }
    }
    fn show(&self) {
        println!("{}", self.inner.describe());
    }
}


// ==================== main ====================
fn main() {
    let cat = Cat { name: String::from("小橘") };
    let dog = Dog { name: String::from("旺财") };

    // 第1题
    println!("===== 第1题 =====");
    // TODO: 取消注释测试
    println!("{}", dog.describe());
    print_describe(&cat);
    print_describe(&dog);

    // 第2题
    println!("\n===== 第2题 =====");
    // TODO: 取消注释测试
    print_sound(&cat);
    print_sound(&dog);

    // 第3题
    println!("\n===== 第3题 =====");
    let mut wrapper = Wrapper::new(cat);
    wrapper.show();
    // TODO: 创建 Wrapper，测试 new 和 show
}
