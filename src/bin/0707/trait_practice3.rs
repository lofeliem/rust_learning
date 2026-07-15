// ============================================================
//  Trait + 泛型 实战练习（5 道题）
//  比上一轮更综合，但不涉及 Box/dyn/lifetime
//  每道题：定义 trait → 实现 → 泛型结构体 → 泛型函数
// ============================================================

// ==================== 题目1：排行榜 ====================
//
// 1. 定义 trait Scored：
//    - fn score(&self) -> f64
//    - fn name(&self) -> &str
//
trait Scored {
    fn score(&self) -> f64;
    fn name(&self) -> &str;
}
// 2. 定义结构体 Player { name: String, points: f64 }，实现 Scored
//
struct Player {
    name: String,
    points: f64,
}
impl Scored for Player {
    fn score(&self) -> f64 {
        self.points
    }
    fn name(&self) -> &str {
        &self.name
    }
}
// 3. 定义结构体 Team { name: String, wins: u32, draws: u32, losses: u32 }
//    - 积分公式：胜 × 3 + 平 × 1
//    - 实现 Scored
//
struct Team {
    name: String,
    wins: u32,
    draws: u32,
    losses: u32,
}
impl Scored for Team {
    fn score(&self) -> f64 {
        self.wins as f64 * 3.0 + self.draws as f64
    }
    fn name(&self) -> &str {
        &self.name
    }
}
// 4. 定义泛型结构体 Leaderboard<T: Scored>：
//    - 字段：entries: Vec<T>
//    - 方法：new() -> Self
//    - 方法：add(&mut self, entry: T)
//    - 方法：top(&self, n: usize) -> Vec<&T>
//      返回分数最高的前 n 名（按分数降序，不足 n 个就返回全部）
//    - 方法：rank_of(&self, name: &str) -> Option<usize>
//      返回某名称的排名（第1名返回1），找不到返回 None
//
struct Leaderboard<T: Scored> {
    entries: Vec<T>,
}
impl<T: Scored> Leaderboard<T> {
    fn new() -> Self {
        Leaderboard {
            entries: Vec::new(),
        }
    }
    fn add(&mut self, entry: T) {
        self.entries.push(entry)
    }
    fn top(&self, n: usize) -> Vec<&T> {
        // ===== 修改1：top 函数完全重写 =====
        // 原代码逻辑无法正确排序，且 self.entries = top_list 在
        // &self 下不合法。改用 sort_by 排序后截断。
        let mut sorted: Vec<&T> = self.entries.iter().collect();
        sorted.sort_by(|a, b| {
            b.score()
                .partial_cmp(&a.score())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        if sorted.len() > n {
            sorted.truncate(n);
        }
        sorted
    }
    fn rank_of(&self, name: &str) -> Option<usize> {
        // ===== 修改2：先找到目标分数，再数有多少人比它高 =====
        // 原代码返回的是 0-based 索引，排名应该是 1-based
        let target_score = self.entries.iter().find(|t| t.name() == name)?.score();
        let rank = self
            .entries
            .iter()
            .filter(|t| t.score() > target_score)
            .count()
            + 1;
        Some(rank)
    }
}
// 5. 写一个函数 print_leaderboard：
//    - 输入：&Leaderboard<T>，其中 T: Scored
//    - 打印排行榜："第1名: xxx (分数: xxx)" 这样
fn print_leaderboard<T: Scored>(team: &Leaderboard<T>) {
    for t in &team.entries {
        println!("{},{}", t.name(), t.score());
    }
}
// ==================== 题目2：任务调度器 ====================
//
// 1. 定义 trait Task：
//    - fn execute(&self) -> String    执行任务，返回执行结果
//    - fn priority(&self) -> u8       优先级 1~10，数字越大越优先
//    - fn name(&self) -> &str
//
trait Task {
    fn execute(&self) -> String;
    fn priority(&self) -> u8;
    fn name(&self) -> &str;
}

// 2. 定义结构体 PrintTask { msg: String, priority: u8 }，实现 Task
//    - execute 返回 msg 本身
struct PrintTask {
    msg: String,
    priority: u8,
}
impl Task for PrintTask {
    fn execute(&self) -> String {
        self.msg.clone()
    }
    fn priority(&self) -> u8 {
        self.priority
    }
    fn name(&self) -> &str {
        &self.msg
    }
}
// 3. 定义结构体 ComputeTask { a: i32, b: i32, op: char, priority: u8 }
//    - execute 返回 "{a} {op} {b} = {结果}"
//    - 支持 '+' 和 '*'，其他 op 返回 "未知操作"
struct ComputeTask {
    a: i32,
    b: i32,
    op: char,
    priority: u8,
}
impl Task for ComputeTask {
    fn execute(&self) -> String {
        let res = match self.op {
            '+' => self.a + self.b,
            '*' => self.a * self.b,
            _ => return "结果".to_string(),
        };
        format!("{} {} {} = {}", self.a, self.op, self.b, res)
    }
    fn priority(&self) -> u8 {
        self.priority
    }
    fn name(&self) -> &str {
        "idn"
    }
}
// 4. 定义泛型结构体 Scheduler<T: Task>：
//    - 字段：tasks: Vec<T>
//    - 方法：new() -> Self
//    - 方法：submit(&mut self, task: T)
//    - 方法：run_highest(&mut self) -> Option<String>
//      找到优先级最高的任务，执行并返回结果，同时从队列中移除
//      如果有多个同优先级，移除最早添加的那个
//    - 方法：run_all(&mut self) -> Vec<String>
//      按优先级从高到低依次执行所有任务
//
#[derive(Debug)]
struct Scheduler<T: Task> {
    tasks: Vec<T>,
}
impl<T: Task> Scheduler<T> {
    fn new() -> Self {
        Scheduler { tasks: Vec::new() }
    }
    fn submit(&mut self, task: T) {
        self.tasks.push(task)
    }
    fn run_highest(&mut self) -> Option<String> {
        if self.tasks.is_empty() {
            return None;
        }
        let mut max_p = 0;
        let mut max_p_index = 0;
        let mut msg = " ".to_string();
        for (i, task) in self.tasks.iter().enumerate() {
            if max_p < task.priority() {
                max_p = task.priority();
                max_p_index = i;
                msg = task.execute();
            }
        }
        self.tasks.remove(max_p_index);
        return Some(msg);
    }
    fn run_all(&mut self) -> Vec<String> {
        let mut after_run_highest = Vec::new();
        while self.tasks.len() > 0 {
            if let Some(v) = self.run_highest() {
                after_run_highest.push(v);
            }
        }
        return after_run_highest;
    }
}
// 5. 写一个函数 remaining_summary：
//    - 输入：&Scheduler<T>，其中 T: Task
//    - 返回：String，格式 "剩余 x 个任务，最高优先级 y"

fn remaining_summary<T: Task>(scheduler: &Scheduler<T>) -> String {
    if scheduler.tasks.is_empty() {
        return "无任务".to_string();
    }
    let tasks_len = scheduler.tasks.len();
    let mut max_p = 0;
    for task in &scheduler.tasks {
        if max_p < task.priority() {
            max_p = task.priority();
        }
    }
    format!("剩余 {} 个任务，最高优先级 {}", tasks_len, max_p)
}
// ==================== 题目3：过滤器 ====================
//
// 1. 定义 trait Filter<T>：
//    - fn passes(&self, item: &T) -> bool  检查 item 是否通过过滤
//    - fn name(&self) -> &str               过滤器名字
//
//    注意：Filter<T> 带泛型参数 T，意味着同一个过滤器类型只能过滤一种类型
//
// 2. 定义结构体 GreaterThan(f64)，实现 Filter<f64>：
//    - 数值大于阀值的通过
//
// 3. 定义结构体 Contains(String)，实现 Filter<String>：
//    - 字符串包含指定子串的通过
//
// 4. 定义结构体 Between { min: f64, max: f64 }，实现 Filter<f64>：
//    - min < value < max 才通过
//
// 5. 写一个泛型函数 apply_filter：
//    - 输入：&[T], &impl Filter<T>
//    - 输出：Vec<&T>，返回所有通过过滤的元素引用
//
// 6. 写一个泛型函数 apply_all_filters：
//    - 输入：&[T], &[impl Filter<T>]
//    - 输出：Vec<&T>，只返回同时通过所有过滤器的元素

// ==================== 题目4：计数器组合 ====================
//
// 1. 定义 trait Counter：
//    - fn tick(&mut self)                   计数一次
//    - fn value(&self) -> u32               当前值
//    - fn reset(&mut self)                  归零
//    - fn label(&self) -> &str              标签
//
// 2. 定义结构体 Clicker { name: String, count: u32 }，实现 Counter
//
// 3. 定义结构体 LimitedClicker { name: String, count: u32, limit: u32 }
//    - 实现 Counter
//    - tick 时如果 count 已达 limit，不再增长
//    - label 返回 "{name}(上限{limit})"
//
// 4. 定义泛型结构体 Tracker<T: Counter>：
//    - 字段：counters: Vec<T>
//    - 方法：new() -> Self
//    - 方法：register(&mut self, counter: T)
//    - 方法：tick_all(&mut self) — 所有计数器各 tick 一次
//    - 方法：report(&self) -> Vec<String> — 每个计数器返回 "{label}: {value}"
//    - 方法：total(&self) -> u32 — 所有计数器值的总和
//
// 5. 写一个泛型函数 find_by_name：
//    - 输入：&Tracker<T>, &str
//    - 输出：Option<&T>，找到 label 包含指定字符串的第一个计数器

// ==================== 题目5：管道处理 ====================
//
// 1. 定义 trait Transformer：
//    - fn transform(&self, input: String) -> String
//
// 2. 定义三个转换器结构体（都实现 Transformer）：
//    - UpperCase  — 输入转大写
//    - Append { suffix: String } — 输入后面拼接 suffix
//    - Replace { from: String, to: String } — 把输入中所有 from 替换成 to
//
// 3. 定义泛型结构体 Pipeline<T: Transformer>：
//    - 字段：steps: Vec<T>
//    - 方法：new() -> Self
//    - 方法：add_step(&mut self, step: T)
//    - 方法：process(&self, input: String) -> String
//      按顺序把每个转换器应用到输入上，输出最终结果
//    - 方法：describe(&self) -> String
//      返回管道描述，格式："输入 → [步骤数]步 → 输出"
//
// 4. 写一个泛型函数 reverse_pipeline：
//    - 输入：Pipeline<T>，其中 T: Transformer
//    - 输出：Pipeline<T>，步骤顺序反过来
//    - 注意：这会消费传入的 pipeline

// ==================== 测试入口 ====================
fn main() {
    // ===== 第1题测试 =====
    println!("===== 题目1：排行榜 =====");

    // TODO: 实现后取消注释
    let mut leaderboard = Leaderboard::new();
    leaderboard.add(Player {
        name: "张三".to_string(),
        points: 95.0,
    });
    leaderboard.add(Player {
        name: "李四".to_string(),
        points: 88.0,
    });
    leaderboard.add(Player {
        name: "王五".to_string(),
        points: 92.0,
    });
    leaderboard.add(Player {
        name: "赵六".to_string(),
        points: 88.0,
    });

    print_leaderboard(&leaderboard);
    // 期望输出：
    // 第1名: 张三 (分数: 95)
    // 第2名: 王五 (分数: 92)
    // 第3名: 李四 (分数: 88)
    // 第4名: 赵六 (分数: 88)

    let top3 = leaderboard.top(3);
    println!(
        "前3名: {:?}",
        top3.iter().map(|p| p.name()).collect::<Vec<_>>()
    );
    // 期望：["张三", "王五", "李四"]

    println!("李四的排名: {:?}", leaderboard.rank_of("李四"));
    // 期望：Some(3)
    println!("不存在的排名: {:?}", leaderboard.rank_of("不存在"));
    // 期望：None

    // 测试 Team
    let mut team_board = Leaderboard::new();
    team_board.add(Team {
        name: "红队".to_string(),
        wins: 3,
        draws: 1,
        losses: 1,
    });
    team_board.add(Team {
        name: "蓝队".to_string(),
        wins: 2,
        draws: 3,
        losses: 0,
    });
    print_leaderboard(&team_board);

    // ===== 第2题测试 =====
    println!("\n===== 题目2：任务调度器 =====");

    // 测试 PrintTask 调度器（同优先级时按提交顺序执行）
    let mut printer = Scheduler::new();
    printer.submit(PrintTask {
        msg: "C".to_string(),
        priority: 3,
    });
    printer.submit(PrintTask {
        msg: "A".to_string(),
        priority: 5,
    });
    printer.submit(PrintTask {
        msg: "B".to_string(),
        priority: 5,
    });
    printer.submit(PrintTask {
        msg: "D".to_string(),
        priority: 1,
    });

    println!("{}", remaining_summary(&printer));
    // 期望：剩余 4 个任务，最高优先级 5

    if let Some(result) = printer.run_highest() {
        println!("执行最高优先级: {}", result);
    }
    // 期望：执行最高优先级: A（优先度5，最早提交的 5）

    println!("{}", remaining_summary(&printer));
    // 期望：剩余 3 个任务，最高优先级 5

    let results = printer.run_all();
    for r in &results {
        println!("  {}", r);
    }
    // 期望：B, C, D（5→3→1，同优先级按先后）

    // 测试 ComputeTask 调度器
    let mut computer = Scheduler::new();
    computer.submit(ComputeTask {
        a: 10,
        b: 20,
        op: '+',
        priority: 3,
    });
    computer.submit(ComputeTask {
        a: 7,
        b: 8,
        op: '*',
        priority: 5,
    });

    println!("{}", remaining_summary(&computer));
    // 期望：剩余 2 个任务，最高优先级 5

    if let Some(result) = computer.run_highest() {
        println!("执行最高优先级: {}", result);
    }
    // 期望：执行最高优先级: 7 * 8 = 56（优先级5）

    // ===== 第3题测试 =====
    println!("\n===== 题目3：过滤器 =====");

    // TODO: 实现后取消注释
    // let nums = [1.0, 5.0, 3.0, 8.0, 2.0, 10.0];
    // let gt = GreaterThan(4.0);
    // let between = Between { min: 2.0, max: 9.0 };
    //
    // let result = apply_filter(&nums, &gt);
    // println!("大于4的: {:?}", result);
    // // 期望：[5.0, 8.0, 10.0]
    //
    // let result2 = apply_filter(&nums, &between);
    // println!("2~9之间的: {:?}", result2);
    // // 期望：[5.0, 3.0, 8.0]
    //
    // let result3 = apply_all_filters(&nums, &[gt, between]);
    // println!("大于4且在2~9之间的: {:?}", result3);
    // // 期望：[5.0, 8.0]
    //
    // let words = ["apple", "banana", "cherry", "date"];
    // let contains_a = Contains("a".to_string());
    // let result4 = apply_filter(&words, &contains_a);
    // println!("包含a的: {:?}", result4);
    // // 期望：["apple", "banana", "date"]

    // ===== 第4题测试 =====
    println!("\n===== 题目4：计数器组合 =====");

    // TODO: 实现后取消注释
    // let mut tracker = Tracker::new();
    // tracker.register(Clicker { name: "点赞".to_string(), count: 0 });
    // tracker.register(LimitedClicker { name: "限量抢购".to_string(), count: 0, limit: 3 });
    // tracker.register(Clicker { name: "转发".to_string(), count: 0 });
    //
    // // 连续 tick 5 次
    // for _ in 0..5 {
    //     tracker.tick_all();
    // }
    //
    // let report = tracker.report();
    // for line in &report {
    //     println!("{}", line);
    // }
    // // 期望：
    // // 点赞: 5
    // // 限量抢购(上限3): 3
    // // 转发: 5
    //
    // println!("总计: {}", tracker.total());
    // // 期望：总计: 13
    //
    // match find_by_name(&tracker, "抢购") {
    //     Some(c) => println!("找到: {} = {}", c.label(), c.value()),
    //     None => println!("没找到"),
    // }
    // // 期望：找到: 限量抢购(上限3) = 3

    // ===== 第5题测试 =====
    println!("\n===== 题目5：管道处理 =====");

    // TODO: 实现后取消注释
    // let mut pipeline = Pipeline::new();
    // pipeline.add_step(UpperCase);
    // pipeline.add_step(Append { suffix: "!!!".to_string() });
    // pipeline.add_step(Replace { from: "WORLD".to_string(), to: "Rust".to_string() });
    //
    // let input = "Hello World".to_string();
    // let output = pipeline.process(input);
    // println!("输入: Hello World");
    // println!("输出: {}", output);
    // // 期望：HELLO Rust!!!
    //
    // println!("{}", pipeline.describe());
    // // 期望：输入 → [3]步 → 输出
    //
    // let reversed = reverse_pipeline(pipeline);
    // println!("反转后: {}", reversed.describe());
    // // 期望：输入 → [3]步 → 输出
}
