use std::fmt::{Debug, Display};

// ==================== 练习1：多重约束 ====================
// 写一个泛型函数 max_of_two，接收两个值，返回较大的那个
// 同时要求 T: Display + PartialOrd
// 打印 "较大的值是: xxx"

// TODO: fn max_of_two
fn max_of_two<T: Display + PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}
// ==================== 练习2：where 语法 ====================
// 把 max_of_two 改成 where 语法重写一遍
// 功能完全一样，只是约束写在 where 子句里

// TODO: fn max_of_two_where
fn max_of_two_where<T>(a: T, b: T) -> T
where
    T: Display + PartialOrd,
{
    if a > b { a } else { b }
}
// ==================== 练习3：条件实现方法 ====================
// Wrapper<T> 根据 T 的不同 trait 提供不同的方法
// - 当 T: Display 时，有 print() 方法
// - 当 T: Debug 时，有 debug() 方法
struct Wrapper<T>(T);

// TODO: impl<T: Display> Wrapper<T> { fn print }
impl<T: Display> Wrapper<T> {
    fn print(&self) {
        println!("{}", self.0);
    }
}
// TODO: impl<T: Debug> Wrapper<T> { fn debug }
impl<T: Debug> Wrapper<T> {
    fn debug(&self) {
        println!("{:?}", self.0)
    }
}
// ==================== 练习4：综合（blanket impl + supertrait + where）====================
// Defined 是一个 supertrait，要求同时实现 Display + PartialOrd
// 然后用 blanket impl 让所有满足条件的类型自动实现 Defined
// 最后写一个泛型函数 best_of_three，用 where 语法写约束

// TODO: trait Defined: Display + PartialOrd {}
trait Defined: Display + PartialOrd {}
// TODO: blanket impl Defined for T where T: Display + PartialOrd
impl<T> Defined for T where T: Display + PartialOrd {}
// TODO: fn best_of_three<T>(a: T, b: T, c: T) -> T
//       其中 T 实现 Defined，返回最大值
fn best_of_three<T: Defined>(a: T, b: T, c: T) -> T {
    if a.gt(&b) {
        if a.gt(&c) {
            return a;
        } else {
            return c;
        }
    } else {
        if b.gt(&c) {
            return b;
        } else {
            return c;
        }
    }
}
// ==================== 测试 ====================
fn main() {
    // === 练习1 ===
    println!("===== 练习1 =====");
    let bigger = max_of_two(10, 20);
    println!("结果: {}", bigger);

    // === 练习2 ===
    println!("\n===== 练习2 =====");
    let bigger2 = max_of_two_where(3.5, 2.8);
    println!("结果: {}", bigger2);

    // === 练习3 ===
    println!("\n===== 练习3 =====");
    let w1 = Wrapper("hello");
    w1.print(); // 只有 Display 才有
    w1.debug(); // 只有 Debug 才有

    let w2 = Wrapper(42);
    w2.print();
    w2.debug();

    // === 练习4 ===
    println!("\n===== 练习4 =====");
    let best = best_of_three(100, 50, 75);
    println!("最大的: {}", best);
}
