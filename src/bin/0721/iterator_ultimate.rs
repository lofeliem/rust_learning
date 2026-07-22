// 终极对比：同一个数据，三种迭代方式
//
// Team 有多个 Member（name + score）
// 分别实现：消耗版、引用版、可变引用版

struct Member {
    name: String,
    score: u32,
}

struct Team {
    members: Vec<Member>,
}

// ─────────────────────────────────────────────
// 版本1：消耗版（for in team —— 拿走所有权）
// ─────────────────────────────────────────────
struct TeamIntoIter {
    members: Vec<Member>,
    index: usize,
}

impl Iterator for TeamIntoIter {
    type Item = Member;
    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.members.len() {
            let m = self.members.remove(self.index);
            Some(m)
        } else {
            None
        }
    }
}

impl IntoIterator for Team {
    type Item = Member;
    type IntoIter = TeamIntoIter;
    fn into_iter(self) -> TeamIntoIter {
        TeamIntoIter {
            members: self.members,
            index: 0,
        }
    }
}

// ─────────────────────────────────────────────
// 版本2：引用版（for in &team —— 只读借用）
// ─────────────────────────────────────────────
struct TeamIter<'a> {
    members: &'a [Member],
    index: usize,
}

impl<'a> Iterator for TeamIter<'a> {
    type Item = &'a Member;
    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.members.len() {
            let m = &self.members[self.index];
            self.index += 1;
            Some(m)
        } else {
            None
        }
    }
}

impl<'a> IntoIterator for &'a Team {
    type Item = &'a Member;
    type IntoIter = TeamIter<'a>;
    fn into_iter(self) -> TeamIter<'a> {
        TeamIter {
            members: &self.members,
            index: 0,
        }
    }
}

// ─────────────────────────────────────────────
// 版本3：可变引用版（for in &mut team —— 可修改）
// ─────────────────────────────────────────────
struct TeamIterMut<'a> {
    members: &'a mut [Member],   // ← mut！
    index: usize,
}

// impl<'a> Iterator for TeamIterMut<'a> {
//     type Item = &'a mut Member;
//     fn next(&mut self) -> Option<Self::Item> {
//         if self.index < self.members.len() {
//             // unsafe：从 &'a mut [Member] 中按位置取出可变引用
//             let ptr = self.members.as_mut_ptr();
//             unsafe {
//                 let m = &mut *ptr.add(self.index);
//                 self.index += 1;
//                 Some(m)
//             }
//         } else {
//             None
//         }
//     }
// }
impl<'a> Iterator for TeamIterMut<'a> {
    type Item = &'a mut Member;
    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.members.len() {
            let ptr = self.members.as_mut_ptr();
            unsafe {
                let m = &mut *ptr.add(self.index);
                self.index += 1;
                Some(m)
            }
        } else {
            None
        }
    }
}

impl<'a> IntoIterator for &'a mut Team {
    type Item = &'a mut Member;
    type IntoIter = TeamIterMut<'a>;
    fn into_iter(self) -> TeamIterMut<'a> {
        TeamIterMut {
            members: &mut self.members,
            index: 0,
        }
    }
}

fn main() {
    // ── 消耗版 ──
    let team = Team {
        members: vec![
            Member { name: "小明".to_string(), score: 80 },
            Member { name: "小红".to_string(), score: 95 },
        ],
    };
    for m in team {
        println!("消耗版: {} {}", m.name, m.score);
    }
    // team 已经没了

    // ── 引用版 ──
    let team = Team {
        members: vec![
            Member { name: "小明".to_string(), score: 80 },
            Member { name: "小红".to_string(), score: 95 },
        ],
    };
    for m in &team {
        println!("引用版: {} {}", m.name, m.score);
    }
    // team 还在
    println!("成员数量: {}", team.members.len());

    // ── 可变引用版 ──
    let mut team = Team {
        members: vec![
            Member { name: "小明".to_string(), score: 80 },
            Member { name: "小红".to_string(), score: 95 },
        ],
    };
    for m in &mut team {
        m.score += 10;  // 每人加 10 分
    }
    // team 还在，分数变了
    for m in &team {
        println!("加分后: {} {}", m.name, m.score);
    }
}
