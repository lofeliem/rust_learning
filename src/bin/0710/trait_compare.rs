use std::fmt::{Debug, Display};

// 练习：区分 supertrait / blanket impl / 条件实现方法
//
// 先看下面的结构体和 trait 定义，然后按题目要求写代码。
// ============================================================

trait Identity {
    fn id(&self) -> u32;
}

// trait Labeled {
//     fn label(&self) -> String;
// }

struct User {
    id: u32,
    name: String,
}

struct Product {
    id: u32,
    name: String,
}


impl Identity for User {
    fn id(&self) -> u32 {
        self.id
    }
}

impl Identity for Product {
    fn id(&self) -> u32 {
        self.id
    }
}

// ============================================================
// 练习1：supertrait（门槛）
//
// Labeled 要求用 id() 来生成 label，返回格式 "编号-{id}"
// 要求用 supertrait 确保：想实现 Labeled，必须先有 Identity
// 然后给 User 和 Product 分别实现 Labeled
//

// 提示：
//   定义 supertrait 时：`trait Labeled: Identity`（写在 trait 名后面）
//   User 的 label 返回 "编号-1"
//   Product 的 label 返回 "编号-100"
//   虽然它俩逻辑一样，但 supertrait 不负责自动实现，
//   各写各的 impl Labeled
// ============================================================

// 你的代码写在这里
trait Labeled: Identity {
    fn label(&self) -> String;
}

impl Labeled for User {
    fn label(&self) -> String {
        format!("编号-{}", self.id())
    }
}

impl Labeled for Product {
    fn label(&self) -> String {
        format!("编号-{}", self.id())
    }
}


// ============================================================
// 练习2：blanket impl（毯子）
//
// 新定义一个 trait Highlight，方法 highlight(&self) -> String
// 所有实现了 Identity 的类型，highlight 逻辑完全一样：
//   "⭐ 编号: {id} ⭐"
// 用 blanket impl 写一次，User 和 Product 自动获得
//
// 提示：
//   impl<T: Identity> Highlight for T { ... }
// ============================================================

// 你的代码写在这里
trait Highlight {
    fn highlight(&self) -> String;
}
impl<T: Identity> Highlight for T {
    fn highlight(&self) -> String {
        format!("⭐ 编号: {} ⭐", self.id())
    }
}


// ============================================================
// 练习3：条件实现方法
//
// Container<T> 是一个元组结构体（上面已定义）
// 要求：
//   当 T: Display 时，Container 有方法 show(&self) → 打印 "内容: {值}"
//   当 T: Debug 时，Container 有方法 dump(&self) → 打印 "{值:?}"
//
// 提示：
//   impl<T: Display> Container<T> { fn show ... }
//   impl<T: Debug> Container<T> { fn dump ... }
// ============================================================

// 你的代码写在这里
struct Container<T>(T);

impl<T: Display> Container<T> {
    fn show(&self) {
        println!("内容：{}", self.0)
    }
}

impl<T: Debug> Container<T> {
    fn dump(&self) {
        println!("值：{:?}", self.0)
    }
}


// ============================================================
// 测试
// ============================================================
fn main() {
    // === 练习1 ===
    let u = User {
        id: 1,
        name: "张三".to_string(),
    };
    let p = Product {
        id: 100,
        name: "手机".to_string(),
    };
    println!("练习1:");
    println!("  {}", u.label()); // 期望: 编号-1
    println!("  {}", p.label()); // 期望: 编号-100

    // === 练习2 ===
    println!("练习2:");
    println!("  {}", u.highlight()); // 期望: ⭐ 编号: 1 ⭐
    println!("  {}", p.highlight()); // 期望: ⭐ 编号: 100 ⭐

    // === 练习3 ===
    println!("练习3:");
    let c1 = Container("hello");
    let c2 = Container(42);
    c1.show(); // 期望: 内容: hello
    c1.dump(); // 期望: "hello"
    c2.show(); // 期望: 内容: 42
    c2.dump(); // 期望: 42
}
