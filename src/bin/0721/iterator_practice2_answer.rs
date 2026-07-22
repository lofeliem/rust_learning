// ============================================
// 练习1：Deck — 双端交替取牌（消耗版）
// ============================================
// 从两端交替取：第一张（前端）、最后一张（后端）、第二张、倒数第二张……
// 输入：[A♠, K♠, Q♠, J♠, 10♠]
// 输出：A♠, 10♠, K♠, J♠, Q♠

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

// --- 答案开始 ---

struct DeckIntoIter {
    cards: Vec<Card>,
    take_from_front: bool, // true → 取前端，false → 取后端
}

impl Iterator for DeckIntoIter {
    type Item = Card;

    fn next(&mut self) -> Option<Card> {
        if self.cards.is_empty() {
            return None;
        }

        if self.take_from_front {
            self.take_from_front = false; // 下次取后端
            Some(self.cards.remove(0))
        } else {
            self.take_from_front = true; // 下次取前端
            Some(self.cards.remove(self.cards.len() - 1))
        }
    }
}

impl IntoIterator for Deck {
    type Item = Card;
    type IntoIter = DeckIntoIter;

    fn into_iter(self) -> DeckIntoIter {
        DeckIntoIter {
            cards: self.cards,
            take_from_front: true,
        }
    }
}

// --- 答案结束 ---

// ============================================
// 练习2：Playlist — 正向（消耗版）/ 反向（引用版）
// ============================================
// 消耗版 for in playlist → 正向遍历（第一首 → 最后一首）
// 引用版 for in &playlist → 反向遍历（最后一首 → 第一首）

#[derive(Debug)]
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

// --- 答案开始（消耗版正向）---

struct PlaylistIntoIter {
    songs: Vec<String>,
    index: usize,
}

impl Iterator for PlaylistIntoIter {
    type Item = String;

    fn next(&mut self) -> Option<String> {
        if self.index < self.songs.len() {
            let song = self.songs[self.index].clone();
            self.index += 1;
            Some(song)
        } else {
            None
        }
    }
}

impl IntoIterator for Playlist {
    type Item = String;
    type IntoIter = PlaylistIntoIter;

    fn into_iter(self) -> PlaylistIntoIter {
        PlaylistIntoIter {
            songs: self.songs,
            index: 0,
        }
    }
}

// --- 答案结束 ---

// --- 答案开始（引用版反向）---

struct PlaylistIter<'a> {
    songs: &'a [String],
    index: usize, // 从 len 递减到 0
}

impl<'a> Iterator for PlaylistIter<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        if self.index == 0 {
            return None;
        }
        self.index -= 1;
        Some(&self.songs[self.index])
    }
}

impl<'a> IntoIterator for &'a Playlist {
    type Item = &'a str;
    type IntoIter = PlaylistIter<'a>;

    fn into_iter(self) -> PlaylistIter<'a> {
        PlaylistIter {
            songs: &self.songs,
            index: self.songs.len(),
        }
    }
}

// --- 答案结束 ---

// ============================================
// 练习3：Scoreboard — 及格筛选（引用版）
// ============================================
// for in &board 只返回成绩 >= 60 的学生

#[derive(Debug)]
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

// --- 答案开始 ---

struct ScoreboardIter<'a> {
    students: &'a [Student],
    index: usize,
}

impl<'a> Iterator for ScoreboardIter<'a> {
    type Item = &'a Student;

    fn next(&mut self) -> Option<&'a Student> {
        while self.index < self.students.len() {
            let student = &self.students[self.index];
            self.index += 1;
            if student.score >= 60 {
                return Some(student);
            }
        }
        None
    }
}

impl<'a> IntoIterator for &'a Scoreboard {
    type Item = &'a Student;
    type IntoIter = ScoreboardIter<'a>;

    fn into_iter(self) -> ScoreboardIter<'a> {
        ScoreboardIter {
            students: &self.students,
            index: 0,
        }
    }
}

// --- 答案结束 ---

// ============================================
// 测试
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
    let playlist = Playlist::new(
        "我的歌单",
        vec![
            "晴天".to_string(),
            "七里香".to_string(),
            "夜曲".to_string(),
            "简单爱".to_string(),
        ],
    );

    for song in playlist {
        println!("{}", song);
    }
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

    // 练习3：Scoreboard 及格筛选
    println!("\n=== 练习3：Scoreboard 及格筛选 ===");
    let board = Scoreboard::new(vec![
        Student::new("张三", 85),
        Student::new("李四", 42),
        Student::new("王五", 73),
        Student::new("赵六", 58),
        Student::new("钱七", 90),
    ]);

    for student in &board {
        println!("{}（{}分）", student.name, student.score);
    }
    // 预期：张三85, 王五73, 钱七90
}
