// 练习4：排行榜迭代器
//
// 你已经掌握了 Iterator 和 IntoIterator 的完整模式
// 包括"消耗版"和"引用版"两种迭代方式
//
// 新的认知：
//   into_iter() 不只是"把数据交给迭代器"——它是"准备迭代"的入口
//   你可以在这里做排序、过滤、转换，然后再开始遍历
//
// ============================================================
// 场景：游戏排行榜
//
// 有一个 Scoreboard，里面有多名 Player
// 每个 Player 有 name: String 和 score: u32
//
// 要求：
//   1. 我需要哪些结构体？
//      - 数据容器是什么？
//      - 迭代器结构体是什么？它需要什么字段？
//   2. 实现迭代器
//      - 每次 next() 按分数从高到低返回一个 Player
//      - 用 .remove() 取数据
//   3. 实现 IntoIterator
//      - 在 into_iter() 里用 .sort_by() 排序
//      - 排序写法：players.sort_by(|a, b| b.score.cmp(&a.score));
//   4. (*可选) 实现引用版迭代器，让 for in &scoreboard 也能用
//
// 期望输出：
//   张三: 98
//   李四: 75
//   王五: 62
//   scoreboard 还在（引用版实现了的话）
// ============================================================
// ============================================================
// 你的任务：
//   1. 给 Scoreboard 加上 new() 和 add() 方法
//   2. 创建一个 ScoreboardIter 结构体
//   3. 实现 Iterator for ScoreboardIter
//   4. 实现 IntoIterator for Scoreboard
//      （在 into_iter() 里排序，然后返回 ScoreboardIter）
//   5. (*可选) 实现 IntoIterator for &Scoreboard
//
// 完成后运行：cargo run --bin scoreboard_ex
// ============================================================

struct Player {
    name: String,
    score: u32,
}

struct Scoreboard {
    players: Vec<Player>,
}

impl Scoreboard {
    fn new() -> Self {
        Scoreboard {
            players: Vec::new(),
        }
    }
    fn add(&mut self, player: Player) {
        self.players.push(player)
    }
}
struct ScoreboardIter {
    players: Vec<Player>,
    index: usize
}

impl Iterator for ScoreboardIter {
    type Item = Player; // q1 还是有点不太懂 为啥这里要限制Item / 我直接在option<Player>不就好了
    fn next(&mut self) -> Option<Self::Item> { // q3 这是什么语法 Self::Item 为什么这里要这么写
        if self.index < self.players.len() {
            let result = self.players.remove(self.index);
            Some(result)
        } else {
            None
        }
    }
}

impl IntoIterator for Scoreboard {
    type Item = Player;  // q2 这里同理，为啥需要限制
    type IntoIter = ScoreboardIter; //q4 这里都有into_inter 方法了，为啥还要into_iter = iterator
    fn into_iter(self) -> ScoreboardIter {
        ScoreboardIter { players: self.players, index: 0 }
    }
}

fn main() {
    println!("===== 排行榜迭代器 =====");

    let mut board = Scoreboard::new();
    board.add(Player {
        name: "李四".to_string(),
        score: 75,
    });
    board.add(Player {
        name: "张三".to_string(),
        score: 98,
    });
    board.add(Player {
        name: "王五".to_string(),
        score: 62,
    });

    println!("=== 消耗版 ===");
    for player in board {
        println!("{}: {}", player.name, player.score);
    }
    // 期望输出：
    //   张三: 98
    //   李四: 75
    //   王五: 62
}
