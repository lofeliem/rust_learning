// ============================================
// 练习1：Deck — 双端交替取牌（消耗版）
// ============================================
// 从两端交替取：第一张（前端）、最后一张（后端）、第二张、倒数第二张……
// 输入：[A♠, K♠, Q♠, J♠, 10♠]
// 输出：A♠, 10♠, K♠, J♠, Q♠
//
// 提示：迭代器里存 cards: Vec<Card> 和一个 bool 标记当前该取前端还是后端，
//       用 remove(0) 取前端，remove(cards.len() - 1) 取后端

#[derive(Debug)]
struct Card {
    name: String,
}

impl Card {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
        }
    }
}

struct Deck {
    cards: Vec<Card>,
}

impl Deck {
    fn new(cards: Vec<Card>) -> Self {
        Self { cards }
    }
}

// TODO: 定义 DeckIntoIter
// TODO: impl Iterator for DeckIntoIter (type Item = Card)
// TODO: impl IntoIterator for Deck
struct DeckIntoIter {
    cards: Vec<Card>,
    tag: bool,
    index: usize,
}

impl Iterator for DeckIntoIter {
    type Item = Card;
    fn next(&mut self) -> Option<Self::Item> {
        if self.tag && self.index < self.cards.len() {
            let c = self.cards.remove(0);
            self.tag = !self.tag;
            Some(c)
        } else if !self.tag && self.index < self.cards.len() {
            let c = self.cards.remove(self.cards.len() - 1);
            self.tag = !self.tag;
            Some(c)
        } else {
            None
        }
    }
}

impl IntoIterator for Deck {
    type Item = Card;
    type IntoIter = DeckIntoIter;
    fn into_iter(self) -> DeckIntoIter {
        DeckIntoIter {
            cards: self.cards,
            tag: true,
            index: 0,
        }
    }
}

// ============================================
// 练习2：Playlist — 正向（消耗版）/ 反向（引用版）
// ============================================
// 消耗版 for in playlist → 正向遍历（第一首 → 最后一首）
// 引用版 for in &playlist → 反向遍历（最后一首 → 第一首）

struct Playlist {
    name: String,
    songs: Vec<String>,
}

impl Playlist {
    fn new(name: &str, songs: Vec<String>) -> Self {
        Self {
            name: name.to_string(),
            songs,
        }
    }
}

// TODO: 消耗版正向
//   - 定义 PlaylistIntoIter
//   - impl Iterator for PlaylistIntoIter (type Item = String)
//   - impl IntoIterator for Playlist
// struct PlaylistIntoIter {
//     name: String,
//     songs: Vec<String>,
//     index: usize
// }
// impl Iterator for PlaylistIntoIter {
//     type Item = String;
//     fn next(&mut self) -> Option<Self::Item> {
//         if self.index < self.songs.len() {
//             let song = self.songs.remove(0);
//             Some(song)
//         } else {
//             None
//         }
//     }
// }

// impl IntoIterator for Playlist {
//     type Item = String;
//     type IntoIter = PlaylistIntoIter;
//     fn into_iter(self) -> PlaylistIntoIter {
//         PlaylistIntoIter {
//             name: self.name,
//             songs: self.songs,
//             index: 0
//         }
//     }
// }
// TODO: 引用版反向
//   - 定义 PlaylistIter<'a> (存 &'a [String] 和 index，从后往前遍历)
//   - impl<'a> Iterator for PlaylistIter<'a> (type Item = &'a str)
//   - impl<'a> IntoIterator for &'a Playlist
struct PlaylistIntoIter<'a> {
    name: String,
    songs: &'a [String],
    index: usize,
}
impl<'a> Iterator for PlaylistIntoIter<'a> {
    type Item = &'a String;
    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.songs.len() {
            let song = &self.songs[self.songs.len() - 1 - self.index];
            self.index += 1;
            Some(song)
        } else {
            None
        }
    }
}
impl<'a> IntoIterator for &'a Playlist {
    type Item = &'a String;
    type IntoIter = PlaylistIntoIter<'a>;
    fn into_iter(self) -> PlaylistIntoIter<'a> {
        PlaylistIntoIter {
            name: self.name.clone(),
            songs: &self.songs,
            index: 0,
        }
    }
}

// ============================================
// 练习3：Scoreboard — 及格筛选（引用版）
// ============================================
// for in &board 只返回成绩 >= 60 的学生
//
// 提示：在 next() 里用一个 while 循环跳过不及格的

struct Student {
    name: String,
    score: u32,
}

impl Student {
    fn new(name: &str, score: u32) -> Self {
        Self {
            name: name.to_string(),
            score,
        }
    }
}

struct Scoreboard {
    students: Vec<Student>,
}

impl Scoreboard {
    fn new(students: Vec<Student>) -> Self {
        Self { students }
    }
}

// TODO: 定义 ScoreboardIter<'a>
// TODO: impl<'a> Iterator for ScoreboardIter<'a> (type Item = &'a Student)
// TODO: impl<'a> IntoIterator for &'a Scoreboard

// ============================================
// 测试（不要改）
// ============================================
fn main() {
    // 练习1：双端交替取牌
    println!("=== 练习1：双端交替取牌 ===");
    let deck = Deck::new(vec![
        Card::new("A♠"),
        Card::new("K♠"),
        Card::new("Q♠"),
        Card::new("J♠"),
        Card::new("10♠"),
    ]);

    for card in deck {
        println!("{}", card.name);
    }
    // 预期：A♠, 10♠, K♠, J♠, Q♠

    // 练习2：Playlist 正向（消耗版）
    println!("\n=== 练习2：Playlist 正向（消耗版）===");
    // let playlist = Playlist::new(
    //     "我的歌单",
    //     vec![
    //         "晴天".to_string(),
    //         "七里香".to_string(),
    //         "夜曲".to_string(),
    //         "简单爱".to_string(),
    //     ],
    // );

    // for song in playlist {
    //     println!("{}", song);
    // }
    // 预期：晴天, 七里香, 夜曲, 简单爱

    // 练习2：Playlist 反向（引用版）
    println!("\n=== 练习2：Playlist 反向（引用版）===");
    let playlist = Playlist::new(
        "我的歌单",
        vec![
            "晴天".to_string(),
            "七里香".to_string(),
            "夜曲".to_string(),
            "简单爱".to_string(),
        ],
    );

    for song in &playlist {
        println!("{}", song);
    }
    // 预期：简单爱, 夜曲, 七里香, 晴天

    // // 练习3：Scoreboard 及格筛选
    // println!("\n=== 练习3：Scoreboard 及格筛选 ===");
    // let board = Scoreboard::new(vec![
    //     Student::new("张三", 85),
    //     Student::new("李四", 42),
    //     Student::new("王五", 73),
    //     Student::new("赵六", 58),
    //     Student::new("钱七", 90),
    // ]);

    // for student in &board {
    //     println!("{}（{}分）", student.name, student.score);
    // }
    // 预期：张三85, 王五73, 钱七90
}
