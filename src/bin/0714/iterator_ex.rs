// Iterator 练习
//
// Iterator trait 定义：
//   trait Iterator {
//       type Item;
//       fn next(&mut self) -> Option<Self::Item>;
//   }
//
// 核心概念：
//   - for 循环本质就是反复调 .next() 直到返回 None
//   - 你学过的所有集合（Vec、HashMap 等）都实现了 Iterator
//   - 你也可以给自己的类型实现 Iterator
//
// ============================================================
// 练习1：理解 for 循环的本质
//
// 下面这段代码不用改，看懂就行。
// for 循环的本质是：把集合变成迭代器，然后反复调 next()
// ============================================================

fn exercise1() {
    let nums = vec![1, 2, 3];

    // 写法 A：for 循环（语法糖）
    for n in &nums {
        print!("{} ", n);
    }

    // 写法 B：手动调 next（等价的）
    let mut iter = nums.iter();  // .iter() 返回一个迭代器
    assert_eq!(iter.next(), Some(&1));
    assert_eq!(iter.next(), Some(&2));
    assert_eq!(iter.next(), Some(&3));
    assert_eq!(iter.next(), None);    // 没了
}


// ============================================================
// 练习2：实现 Iterator 给自己写的类型
//
// 场景：你有一个柜台（Counter），从 1 数到 max
//
// 要求：
//   1. 为 Counter 实现 Iterator
//   2. 每次 next() 返回当前值，然后 +1
//   3. 超过 max 后返回 None
//
// 运行后应该输出：
//   1 2 3 4 5
// ============================================================

struct Counter {
    current: u32,
    max: u32,
}

impl Counter {
    fn new(max: u32) -> Self {
        Counter { current: 1, max }
    }
}

// TODO: 为 Counter 实现 Iterator
// 提示：type Item = u32;
//       每次 next() 判断 current 是否超过 max

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current <= self.max {
            let result = Some(self.current);
            self.current += 1;
            result
        } else {
            None
        }
    }
}

fn exercise2() {
    let mut counter = Counter::new(5);
    // 手动调 next
    assert_eq!(counter.next(), Some(1));
    assert_eq!(counter.next(), Some(2));
    // 也可以用 for 循环
    let counter = Counter::new(5);
    for n in counter {
        print!("{} ", n);
    }
    // 应该输出：1 2 3 4 5
}


// ============================================================
// 练习3：实现一个更复杂的迭代器
//
// 场景：有一个书架（BookShelf），里面放了多本书
// 实现一个迭代器，让 for 循环能遍历书架上的书
//
// 要求：
//   1. BookShelf 持有一个 Vec<Book>
//   2. 实现 Iterator 遍历书架里的书
//   3. 每本书打印时显示书名
//
// 提示：直接用 Vec 的迭代器不是更简单吗？
//       这里要让你亲自写一个"包装"迭代器
// ============================================================

#[derive(Debug)]
struct Book {
    title: String,
}

struct BookShelf {
    books: Vec<Book>,
}

impl BookShelf {
    fn new() -> Self {
        BookShelf { books: Vec::new() }
    }

    fn add_book(&mut self, book: Book) {
        self.books.push(book);
    }
}

// 自己实现：BookShelf 的迭代器
//
// 提示：你需要一个"辅助结构"来记录遍历的位置
// 因为 Iterator 是在 BookShelf 本身上实现的
// 还是单独写一个 BookShelfIter？

// ============================================================
// 思考题（不需要写代码）
//
// 1. Vec<T> 有 .iter() 和 .into_iter()，区别是什么？
// 2. for n in counter 和 for n in &counter 有什么区别？
//    如果 Counter 要实现这两种，需要怎么做？
// ============================================================

fn main() {
    println!("===== 练习1：理解 for 本质 =====");
    exercise1();

    println!("\n===== 练习2：实现 Counter 迭代器 =====");
    exercise2();

    println!("\n===== 练习3：书架迭代器 =====");
    // 这里调用你实现的 BookShelf 迭代器
}
