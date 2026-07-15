use std::fmt::Display;

// ============================================================
// 泛型 Trait（Generic Trait）
//
// trait 也可以带尖括号：
//   trait TraitName<T> {
//       fn method(&self) -> T;
//   }
//
// 实现时可以指定不同的 T：
//   impl TraitName<u32> for MyType { ... }
//   impl TraitName<String> for MyType { ... }
//
// 关键区别：
//   普通 trait → 一个类型只能实现一次
//   泛型 trait → 一个类型可以实现多次（每次 T 不同）
// ============================================================

// ───────────────── 练习1：基础 ─────────────────
// 定义泛型 trait Convert<T>，有一个方法 convert(&self) -> T
// 然后为 Score 实现两组转换：
//   Convert<f64>  → 返回 score 的 f64 值
//   Convert<String> → 返回 "score: {值}" 的格式
//
// 提示：
  trait Convert<T> {
      fn convert(&self) -> T;
  }
//   impl Convert<f64> for Score {
//       fn convert(&self) -> f64 { self.points as f64 }
//   }
//   impl Convert<String> for Score {
//       fn convert(&self) -> String { format!("score: {}", self.points) }
//   }

struct Score {
    points: u32,
}

// 你的代码写在这里
impl Convert<f64> for Score {
    fn convert(&self) -> f64 {
        self.points as f64
    }
}
impl Convert<String> for Score {
    fn convert(&self) -> String {
        format!("{}", self.points)
    }
}


// ───────────────── 练习2：泛型函数使用泛型 Trait ─────────────────
// 写一个函数，接收任何实现了 Convert<String> 的类型
// 调用 convert() 然后打印
//
// 提示：
//   fn print_score<T: Convert<String>>(item: &T) {
//       println!("{}", item.convert());
//   }

// 你的代码写在这里
fn print_score<T: Convert<String>>(item: &T) {
    println!("得分：{}", item.convert())
}


// ───────────────── 练习3：感受区别 ─────────────────
// 下面这个普通 trait（没有泛型参数）：
trait NonGenericScore {
    fn output(&self, format: &str) -> String;  // 通过参数控制输出
}
// 实现它只能写一次，所有逻辑塞在一个方法里
// 而 Convert<T> 可以按 T 拆成多个 impl，更干净
// 试试为 Score 实现 NonGenericScore

// 你的代码写在这里
impl NonGenericScore for Score {
    fn output(&self, format: &str) -> String {
        match format {
            "json" => return  format!("{{'score':{}}}", self.points),
            "plain" => return  format!("得分:{}", self.points),
            "xml" => return  format!("<score>{}</score>", self.points),
            _ => return String::from("错误")
        }
    }
}


// ============================================================
// 测试
// ============================================================
fn main() {
    let s = Score { points: 95 };

    // 练习1
    println!("===== 练习1 =====");
    let as_f64: f64 = s.convert();
    let as_string: String = s.convert();
    println!("f64: {}", as_f64);
    println!("String: {}", as_string);

    // 练习2
    println!("\n===== 练习2 =====");
    // 期望输出：score: 95
    print_score(&s);

    // 练习3
    println!("\n===== 练习3 =====");
    println!("{}", s.output("json"));     // 期望: {"score": 95}
    println!("{}", s.output("plain"));    // 期望: 得分: 95 分
    println!("{}", s.output("xml"));      // 期望: <score>95</score>
}
