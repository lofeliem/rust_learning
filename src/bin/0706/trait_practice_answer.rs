// ============================================================
//  Trait & 泛型 练习题 —— 完整答案
//  涵盖：trait定义 · 泛型结构体 · trait bound · where语法
//        trait object (dyn) · 关联类型 · 综合实战
// ============================================================

// ==================== 题目1：数字集合 ====================
// 知识点：trait 定义、泛型结构体 + trait bound、where 语法

mod ex1 {
    // A. 定义 trait Numeric
    // 注意：add 消费 self（move 语义），所以 sum 时要求 T: Copy
    trait Numeric {
        fn zero() -> Self;
        fn add(self, other: Self) -> Self;
    }

    // B. 为 i32 和 f64 实现
    impl Numeric for i32 {
        fn zero() -> Self {
            0
        }
        fn add(self, other: Self) -> Self {
            self + other
        }
    }

    impl Numeric for f64 {
        fn zero() -> Self {
            0.0
        }
        fn add(self, other: Self) -> Self {
            self + other
        }
    }

    // C. 泛型结构体 NumSet<T>
    struct NumSet<T> {
        items: Vec<T>,
    }

    // 注意：impl 块上也要加 trait bound
    impl<T: Numeric + Copy> NumSet<T> {
        fn new() -> Self {
            NumSet { items: Vec::new() }
        }

        fn push(&mut self, item: T) {
            self.items.push(item);
        }

        fn sum(&self) -> T {
            // add 消费 self，所以这里需要 T: Copy
            // 否则 add(item.clone(), acc) 也行，但 clone 不如 Copy 约束干净
            let mut acc = T::zero();
            for &item in &self.items {
                acc = acc.add(item);
            }
            acc
        }
    }

    // D. where 语法
    // where 比 inline bound 更可读，尤其是多约束时
    fn print_sum<T>(num_set: &NumSet<T>)
    where
        T: Numeric + std::fmt::Display + Copy,
    {
        println!("总和: {}", num_set.sum());
    }

    pub fn run() {
        println!("--- 数字集合 ---");
        let mut int_set = NumSet::new();
        int_set.push(1);
        int_set.push(2);
        int_set.push(3);
        print_sum(&int_set); // 总和: 6

        let mut float_set = NumSet::new();
        float_set.push(1.5);
        float_set.push(2.5);
        float_set.push(3.0);
        print_sum(&float_set); // 总和: 7
    }
}

// ==================== 题目2：动物音乐会（trait object） ====================
// 知识点：dyn Trait、Box、异质集合、为什么不能用泛型

mod ex2 {
    // A. 定义 Singer trait
    trait Singer {
        fn sing(&self) -> String;
    }

    // B. 实现两种歌手
    struct Cat;
    struct Dog;

    impl Singer for Cat {
        fn sing(&self) -> String {
            "喵喵喵！🎵".to_string()
        }
    }

    impl Singer for Dog {
        fn sing(&self) -> String {
            "汪汪汪！🎶".to_string()
        }
    }

    // C. 合唱团 —— 用 trait object 实现异质集合
    struct Choir {
        members: Vec<Box<dyn Singer>>,
    }

    impl Choir {
        fn new() -> Self {
            Choir {
                members: Vec::new(),
            }
        }

        // 'static 是必须的：Box<dyn Singer> 默认要求 'static
        // 如果省略，编译器会报错
        fn join(&mut self, singer: impl Singer + 'static) {
            self.members.push(Box::new(singer));
        }

        fn perform(&self) {
            for member in &self.members {
                println!("{}", member.sing());
            }
        }
    }

    pub fn run() {
        println!("--- 动物音乐会 ---");
        let mut choir = Choir::new();
        choir.join(Cat);
        choir.join(Dog);
        choir.join(Cat);
        choir.perform();
        // 输出：
        // 喵喵喵！🎵
        // 汪汪汪！🎶
        // 喵喵喵！🎵
        //
        // 思考题答案：
        // Choir<Cat> 只能装 Cat，Choir<Dog> 只能装 Dog
        // 用 Box<dyn Singer> 可以让 Cat 和 Dog 混在同一个 Vec 里
        // 代价：动态分发（虚函数表），比泛型的静态分发稍慢
    }
}

// ==================== 题目3：迭代器（关联类型） ====================
// 知识点：关联类型 vs 泛型参数

mod ex3 {
    // A. 关联类型版本
    //    对比标准库 Iterator<Item = T>：Rust 也用了关联类型！
    trait Iterable {
        type Item; // 关联类型：每个实现者只定义一个 Item 类型
        fn next(&mut self) -> Option<Self::Item>;
    }

    // B. Counter 实现
    struct Counter {
        current: i32,
        max: i32,
    }

    impl Counter {
        fn new(max: i32) -> Self {
            Counter { current: 0, max }
        }
    }

    impl Iterable for Counter {
        type Item = i32; // 一个 Counter 只能产出 i32

        fn next(&mut self) -> Option<Self::Item> {
            if self.current < self.max {
                let val = self.current;
                self.current += 1;
                Some(val)
            } else {
                None
            }
        }
    }

    // C. 泛型消费函数
    fn collect_all<I: Iterable>(iter: &mut I) -> Vec<I::Item> {
        let mut result = Vec::new();
        while let Some(item) = iter.next() {
            result.push(item);
        }
        result
    }

    pub fn run() {
        println!("--- 迭代器 ---");
        let mut counter = Counter::new(5);
        let items = collect_all(&mut counter);
        println!("收集到的元素: {:?}", items); // [0, 1, 2, 3, 4]

        // 思考题答案：
        // 如果 Iterable<T> 是泛型参数而非关联类型：
        //   trait Iterable<T> { fn next(&mut self) -> Option<T>; }
        //
        // 问题1：一个类型可以实现多次 Iterable<i32>、Iterable<String>...
        //        实现者需要写 impl Iterable<i32> for Counter 和
        //        impl Iterable<String> for Counter，编译器无法推断用哪个
        //
        // 问题2：消费方要写 collect_all<I: Iterable<T>, T>(iter: &mut I) -> Vec<T>
        //        泛型参数 T 像病毒一样传播到所有使用它的地方
        //
        // 关联类型的规则：当每个实现者只有一个"自然"的类型时，用关联类型
        //                  当调用方可能需要不同 T 时（如 From<T>），用泛型参数
    }
}

// ==================== 题目4：银行系统（综合） ====================
// 知识点：supertrait、默认实现、泛型 + trait object 混用

mod ex4 {
    // A. Asset trait
    trait Asset {
        fn value(&self) -> f64;
        fn description(&self) -> String;
    }

    // B. Taxable: Asset —— supertrait 写法
    //    意思是：要实现 Taxable 必须先实现 Asset
    //    这样 tax() 默认实现里就能安全调用 self.value()
    trait Taxable: Asset {
        fn tax_rate(&self) -> f64;
        // 默认实现：利用 Asset::value()
        fn tax(&self) -> f64 {
            self.value() * self.tax_rate()
        }
    }

    // C. 三种资产
    struct House {
        area: f64,
        unit_price: f64,
    }

    impl Asset for House {
        fn value(&self) -> f64 {
            self.area * self.unit_price
        }
        fn description(&self) -> String {
            format!(
                "房产（{}㎡ × {}元/㎡ = {:.0}元）",
                self.area,
                self.unit_price,
                self.value()
            )
        }
    }

    impl Taxable for House {
        fn tax_rate(&self) -> f64 {
            0.015 // 1.5% 契税
        }
    }

    struct Stock {
        name: String,
        shares: u32,
        price: f64,
    }

    impl Asset for Stock {
        fn value(&self) -> f64 {
            self.shares as f64 * self.price
        }
        fn description(&self) -> String {
            format!(
                "股票 {}（{}股 × {:.2}元 = {:.2}元）",
                self.name,
                self.shares,
                self.price,
                self.value()
            )
        }
    }

    impl Taxable for Stock {
        fn tax_rate(&self) -> f64 {
            0.001 // 0.1% 印花税
        }
    }

    // Cash 只实现 Asset，不实现 Taxable（现金不收税）
    struct Cash(f64);

    impl Asset for Cash {
        fn value(&self) -> f64 {
            self.0
        }
        fn description(&self) -> String {
            format!("现金 {:.2}元（免税）", self.0)
        }
    }

    // D. 泛型组合 —— 只能装同一种资产
    struct Portfolio<T: Asset> {
        name: String,
        assets: Vec<T>,
    }

    impl<T: Asset> Portfolio<T> {
        fn new(name: &str) -> Self {
            Portfolio {
                name: name.to_string(),
                assets: Vec::new(),
            }
        }

        fn add(&mut self, asset: T) {
            self.assets.push(asset);
        }

        fn total_value(&self) -> f64 {
            self.assets.iter().map(|a| a.value()).sum()
        }
    }

    // E. 多 trait 约束函数
    fn print_portfolio_report<T>(portfolio: &Portfolio<T>)
    where
        T: Asset + Taxable,
    {
        println!("📊 组合「{}」报告：", portfolio.name);
        let mut total_tax = 0.0;
        for asset in &portfolio.assets {
            let tax = asset.tax();
            total_tax += tax;
            println!("  {} → 税额: {:.2}元", asset.description(), tax);
        }
        println!(
            "  总价值: {:.2}元 | 总税额: {:.2}元",
            portfolio.total_value(),
            total_tax
        );
    }

    // F.（加分）用 trait object 实现异质资产组合
    //
    // 策略：再定义一个 AssetTax  trait，同时继承 Asset + Taxable
    // 然后 Box<dyn AssetTax> 就能同时调用两个 trait 的方法
    //
    // 注意：Rust 不支持 Box<dyn Asset + Taxable>（多 trait object 不稳定）
    // 所以需要组合 trait：

    trait AssetTax: Asset + Taxable {}
    // 空白实现：对所有同时实现 Asset 和 Taxable 的类型自动实现 AssetTax
    impl<T: Asset + Taxable> AssetTax for T {}

    struct MixedPortfolio {
        name: String,
        assets: Vec<Box<dyn AssetTax>>,
    }

    impl MixedPortfolio {
        fn new(name: &str) -> Self {
            MixedPortfolio {
                name: name.to_string(),
                assets: Vec::new(),
            }
        }

        fn add(&mut self, asset: impl Asset + Taxable + 'static) {
            self.assets.push(Box::new(asset));
        }

        fn report(&self) {
            println!("📊 混合组合「{}」报告：", self.name);
            let total: f64 = self.assets.iter().map(|a| a.value()).sum();
            let total_tax: f64 = self.assets.iter().map(|a| a.tax()).sum();
            for asset in &self.assets {
                println!(
                    "  {} → 税额: {:.2}元",
                    asset.description(),
                    asset.tax()
                );
            }
            println!("  总价值: {:.2}元 | 总税额: {:.2}元", total, total_tax);
        }
    }

    pub fn run() {
        println!("--- 泛型组合（同质资产）---");

        // 房产组合 —— 只装 House
        let mut house_portfolio = Portfolio::new("房产投资");
        house_portfolio.add(House {
            area: 100.0,
            unit_price: 50000.0,
        });
        house_portfolio.add(House {
            area: 80.0,
            unit_price: 35000.0,
        });
        print_portfolio_report(&house_portfolio);

        println!();

        // 股票组合 —— 只装 Stock
        let mut stock_portfolio = Portfolio::new("股票投资");
        stock_portfolio.add(Stock {
            name: "茅台".to_string(),
            shares: 1000,
            price: 1800.0,
        });
        stock_portfolio.add(Stock {
            name: "腾讯".to_string(),
            shares: 500,
            price: 380.0,
        });
        print_portfolio_report(&stock_portfolio);

        println!();

        // F. 混合组合 —— 什么资产都能装
        println!("--- 混合组合（异质资产）---");
        let mut mixed = MixedPortfolio::new("综合财富");
        mixed.add(House {
            area: 120.0,
            unit_price: 45000.0,
        });
        mixed.add(Stock {
            name: "特斯拉".to_string(),
            shares: 200,
            price: 250.0,
        });
        // mixed.add(Cash(50000.0)); // 编译错误！Cash 没实现 Taxable
        mixed.report();

        // 关键对比：
        // Portfolio<T>   → 静态分发，性能好，但只能装同类型
        // MixedPortfolio  → 动态分发，有虚函数开销，但可以混装不同类型
        //                   代价：需要 'static + 不能直接用 dyn Asset + Taxable
    }
}

// ==================== 测试入口 ====================
fn main() {
    ex1::run();
    println!();
    ex2::run();
    println!();
    ex3::run();
    println!();
    ex4::run();
}
