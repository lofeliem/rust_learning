// ============================================================
// 标准答案 —— 练习3：StudentList（引用版）
// ============================================================

struct Student {
    name: String,
    age: u32,
}

struct StudentList {
    students: Vec<Student>,
}

// 引用版迭代器：存的是切片引用 &[Student]
struct StudentListIter<'a> {
    students: &'a [Student],   // ← 只借不拿
    index: usize,
}

// 实现 Iterator：注意生命周期 'a 贯穿始终
impl<'a> Iterator for StudentListIter<'a> {
    type Item = &'a Student;   // ← 返回引用

    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.students.len() {
            let student = &self.students[self.index];  // 只取引用，不移除
            self.index += 1;
            Some(student)
        } else {
            None
        }
    }
}

// 为 &StudentList 实现 IntoIterator
impl<'a> IntoIterator for &'a StudentList {
    type Item = &'a Student;
    type IntoIter = StudentListIter<'a>;

    fn into_iter(self) -> StudentListIter<'a> {
        StudentListIter {
            students: self.students.as_slice(),  // Vec → &[Student]
            index: 0,
        }
    }
}
