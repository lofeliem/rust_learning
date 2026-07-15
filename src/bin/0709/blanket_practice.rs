use std::fmt::{self, Display};

// ==================== 题目1 ====================
// 让所有能打印的类型都能调 .wrap() → "[内容]"
// 提示：impl<T: fmt::Display> Wrapper for T { ... }

trait Wrapper {
    fn wrap(&self) -> String;
}
// TODO：blanket impl
impl<T: fmt::Display> Wrapper for T {
    fn wrap(&self) -> String {
        format!("{}", self)
    }
}

// ==================== 题目2 ====================
// supertrait + blanket impl + 泛型函数
// Product 已经实现了 Label 和 Display

trait Label {
    fn label(&self) -> &str;
}
// TODO：定义 supertrait LabeledValue: Label + Display
trait LabeledValue: Label + Display {}
// TODO：blanket impl LabeledValue
impl<T: Label + Display> LabeledValue for T {}
// TODO：泛型函数 print_labeled<T: LabeledValue>
fn print_labeled<T: LabeledValue>(item: &T) {
    println!("{}, {}", item.label(), item)
}

struct Product {
    name: String,
    price: f64,
}

impl Label for Product {
    fn label(&self) -> &str {
        "商品"
    }
}

impl fmt::Display for Product {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} - ¥{:.2}", self.name, self.price)
    }
}

// ==================== 题目3 ====================
// supertrait + blanket impl + 泛型函数
// Student 已经实现了 HasScore

trait HasScore {
    fn score(&self) -> f64;
}
// TODO：定义 supertrait Rankable: HasScore（带默认方法 rank_name）
// TODO：blanket impl Rankable
// TODO：泛型函数 find_best<T: HasScore>
trait Rankable: HasScore {
    fn rank_name(&self) -> String {
        format!("Score: {}", self.score())
    }
}
impl<T: HasScore> Rankable for T {}
fn find_best<T: HasScore>(students: &[T]) -> Option<&T> {
    let mut best_score = 0.0;
    let mut best_student = None;
    for student in students {
        if student.score() > best_score {
            best_score = student.score();
            best_student = Some(student);
        }
    }
    best_student
}
struct Student {
    name: String,
    score: f64,
}

impl HasScore for Student {
    fn score(&self) -> f64 {
        self.score
    }
}

// ==================== 测试 ====================
fn main() {
    // === 题目1 ===
    println!("===== 题目1 =====");
    println!("{}", 42_i32.wrap());
    println!("{}", "hello".wrap());
    // 期望：[42]  [hello]

    // === 题目2 ===
    println!("\n===== 题目2 =====");
    let p = Product { name: "苹果".to_string(), price: 5.5 };
    print_labeled(&p);
    // 期望：商品: 苹果 - ¥5.50

    // === 题目3 ===
    println!("\n===== 题目3 =====");
    let students = vec![
        Student { name: "张三".to_string(), score: 85.0 },
        Student { name: "李四".to_string(), score: 92.0 },
        Student { name: "王五".to_string(), score: 78.0 },
    ];
    if let Some(best) = find_best(&students) {
        println!("最高分: {} ({})", best.name, best.score);
    }
    // 期望：最高分: 李四 (92)
}
