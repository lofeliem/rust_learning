// ============================================
//  标准答案：宠物小管家
//  对比你写的版本，标注了每处改动
// ============================================

// ---- 你的版本：没有枚举，直接用 String ----
// 改：新增 PetType 枚举
enum PetType {
    Dog,
    Cat,
    Fish,
}

struct Pet {
    name: String,
    age: u32,
    // ---- 你的版本：pet_type: String ----
    // 改：换成枚举类型
    pet_type: PetType,
}

impl Pet {
    // ---- 你的版本：只判断了 Dog/Cat，没判断年龄 ----
    // 改：用 match + 年龄范围判断
    fn can_compete(&self) -> bool {
        match self.pet_type {
            PetType::Dog | PetType::Cat => self.age >= 1 && self.age <= 10,
            PetType::Fish => false,
        }
    }

    // ---- 你的版本：返回 () 并在里面 println ----
    // 改：返回 String，用 format! 拼接
    fn description(&self) -> String {
        let type_name = match self.pet_type {
            PetType::Dog => "Dog",
            PetType::Cat => "Cat",
            PetType::Fish => "Fish",
        };
        format!("{} - {}（{}岁）", self.name, type_name, self.age)
    }
}

fn find_oldest(pets: &[&Pet]) -> Option<&Pet> {
    let mut oldest_age = 0;
    let mut oldest_pet: Option<&Pet> = None;
    for pet in pets.iter() {
        if pet.age > oldest_age {
            oldest_age = pet.age;
            oldest_pet = Some(pet);
        }
    }
    return oldest_pet;
}

fn main() {
    // ---- 你的版本：只创建了3只，缺旺财 ----
    // 改：创建4只，用枚举类型
    let wangcai = Pet {
        name: String::from("旺财"),
        age: 3,
        pet_type: PetType::Dog,
    };
    let mimi = Pet {
        name: String::from("咪咪"),
        age: 5,
        pet_type: PetType::Cat,
    };
    let xiaojin = Pet {
        name: String::from("小金"),
        age: 1,
        pet_type: PetType::Fish,
    };
    let laohuang = Pet {
        name: String::from("老黄"),
        age: 12,
        pet_type: PetType::Dog,
    };
    let pets = [&wangcai, &mimi, &xiaojin, &laohuang];

    // === 打印宠物列表 ===
    println!("=== 宠物列表 ===");
    for pet in pets.iter() {
        // ---- 你的版本：pet.description() 直接在里面打印了 ----
        // 改：description() 现在返回 String，所以用 println! 打印
        println!("{}", pet.description());
    }

    // === 打印参赛资格 ===
    println!("\n=== 参赛资格 ===");
    for pet in pets.iter() {
        // ---- 你的版本：用了 Some(String::from("能"))，类型错误 ----
        // 改：直接用 if/else 判断
        if pet.can_compete() {
            println!("{} 可以参赛", pet.name);
        } else {
            println!("{} 不能参赛", pet.name);
        }
    }

    // === 找最年长的宠物 ===
    println!("\n=== 最年长的宠物 ===");
    // ---- 你的版本：return find_oldest(...) — main 函数不能 return ----
    // 改：把结果存到变量，用 match 打印
    let oldest = find_oldest(&pets);
    match oldest {
        Some(pet) => {
            let type_name = match pet.pet_type {
                PetType::Dog => "Dog",
                PetType::Cat => "Cat",
                PetType::Fish => "Fish",
            };
            println!("最年长的是: {}, {}, {}岁", pet.name, type_name, pet.age);
        }
        None => println!("没有宠物"),
    }
}