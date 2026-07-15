use std::fmt::{Debug, Display};

// ============================================================
// 终局之战：比赛评分系统
// 三个概念（supertrait / blanket impl / 条件实现方法）
// 在同一个场景下自然使用，一个都别跑
// ============================================================

// ───────────────── 基础定义 ─────────────────
trait Score {
    fn score(&self) -> u32;
}

trait Name {
    fn name(&self) -> &str;
}

struct Singer {
    name: String,
    score: u32,
}

struct Dancer {
    name: String,
    score: u32,
}

impl Name for Singer {
    fn name(&self) -> &str {
        &self.name
    }
}

impl Name for Dancer {
    fn name(&self) -> &str {
        &self.name
    }
}

impl Score for Singer {
    fn score(&self) -> u32 {
        self.score
    }
}

impl Score for Dancer {
    fn score(&self) -> u32 {
        self.score
    }
}

// ============================================================
// 练习1：supertrait（门槛）
//
// Showcase 要求同时有 Score + Name 才能实现
// 每个类型的展示逻辑不同——各自写各自的：
//   Singer → "🎤 {name} 演唱: {score}分"
//   Dancer → "💃 {name} 舞蹈: {score}分"
//
// 提示：
//   trait Showcase: Score + Name { fn showcase(&self) -> String; }
//   分别写 impl Showcase for Singer 和 impl Showcase for Dancer
// ============================================================

// 你的代码写在这里
trait Showcase: Score + Name {
    fn showcase(&self) -> String;
}
impl Showcase for Singer {
    fn showcase(&self) -> String {
        format!("🎤 {} 演唱: {}分", self.name(), self.score())
    }
}
impl Showcase for Dancer {
    fn showcase(&self) -> String {
        format!("💃 {} 舞蹈: {}分", self.name(), self.score())
    }
}

// ============================================================
// 练习2：blanket impl（毯子）
//
// 所有有 Score 的类型，颁奖逻辑统一：
//   ≥95  → "🏆 金奖！"
//   ≥80  → "🥈 银奖！"
//   ≥60  → "🥉 铜奖！"
//   否则  → "💪 继续加油！"
//
// 提示：
//   trait Award { fn award(&self) -> String; }
//   impl<T: Score> Award for T { ... }
// ============================================================

// 你的代码写在这里
trait Award {
    fn award(&self) -> String;
}

impl<T: Score> Award for T {
    fn award(&self) -> String {
        if self.score() >= 95 {
            return format!("🏆 金奖！")
        } else if self.score() < 95 && self.score() >= 80 {
            return format!("🥈 银奖！")
        } else if self.score() < 80 && self.score() >= 60 {
            return format!("🥉 铜奖！")
        } else {
            return format!("💪 继续加油")
        }
    }
}
// ============================================================
// 练习3：条件实现方法
//
// Pack<T> 包裹一个值，根据 T 的 trait 提供不同方法：
//   当 T: Display → fn show(&self) 打印 "🎯 {值}"
//   当 T: Debug   → fn debug(&self) 打印 "🔍 {值:?}"
//
// 提示：
//   impl<T: Display> Pack<T> { fn show ... }
//   impl<T: Debug> Pack<T> { fn debug ... }
// ============================================================

struct Pack<T>(T);

// 你的代码写在这里
impl<T: Display> Pack<T> {
    fn show(&self) {
        println!("🎯 {}", self.0)
    }
}

impl<T: Debug> Pack<T> {
    fn debug(&self) {
        println!("🔍 {:?}", self.0)
    }
}


// ============================================================
// 测试
// ============================================================
fn main() {
    let singer = Singer {
        name: "林俊杰".to_string(),
        score: 95,
    };
    let dancer = Dancer {
        name: "杨丽萍".to_string(),
        score: 88,
    };

    // 练习1
    println!("===== 练习1：supertrait =====");
    println!("{}", singer.showcase());
    println!("{}", dancer.showcase());

    // 练习2
    println!("\n===== 练习2：blanket impl =====");
    println!("{}", singer.award());
    println!("{}", dancer.award());

    // 练习3
    println!("\n===== 练习3：条件实现方法 =====");
    let p1 = Pack(95u32);
    let p2 = Pack("金奖");
    p1.show();
    p1.debug();
    p2.show();
    p2.debug();
}
