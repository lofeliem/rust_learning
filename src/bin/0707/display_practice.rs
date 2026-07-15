use std::fmt;
use std::ops::{Add, Sub};

// ============================================================
//  运算符重载练习
//  type Output 已经写好，你只需要填方法体
// ============================================================

// ==================== 题目1：向量加法 ====================
// (1, 2) + (3, 4) = (4, 6)
//
struct Vector {
    x: i32,
    y: i32,
}

impl Add for Vector {
    type Output = Vector;
    fn add(self, other: Vector) -> Vector {
        // TODO: 返回新 Vector，x 和 y 分别相加
        Vector {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

// ==================== 题目2：温度相减 ====================
// 30°C - 10°C = 20°C
//
struct Temperature {
    value: f64,
}

impl Sub for Temperature {
    type Output = Temperature;
    fn sub(self, other: Temperature) -> Temperature {
        // TODO: 返回新 Temperature，value 相减
        Temperature {
            value: self.value - other.value,
        }
    }
}

impl fmt::Display for Temperature {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:.1}°C", self.value)
    }
}

// ==================== 题目3：货币相加 ====================
// 同货币相加，不同货币 panic
//
#[derive(Debug, Clone, PartialEq)]
enum Currency {
    CNY,
    USD,
}

#[derive(Debug, Clone)]
struct Money {
    amount: f64,
    currency: Currency,
}

impl Add for Money {
    type Output = Money;
    fn add(self, other: Money) -> Money {
        // TODO: 1. 校验货币类型 2. 金额相加
        if self.currency != other.currency {
            panic!("货币不同")
        }
        Money {
            amount: self.amount + other.amount,
            currency: self.currency,
        }
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let symbol = match self.currency {
            Currency::CNY => "¥",
            Currency::USD => "$",
        };
        write!(f, "{}{:.2}", symbol, self.amount)
    }
}

// ==================== main ====================
fn main() {
    // 题目1
    let c = Vector { x: 1, y: 2 } + Vector { x: 3, y: 4 };
    println!("Vector({}, {})", c.x, c.y);
    // 期望：Vector(4, 6)

    // 题目2
    let t3 = Temperature { value: 30.0 } - Temperature { value: 10.0 };
    println!("{}", t3);
    // 期望：20.0°C

    // 题目3
    let m3 = Money {
        amount: 10.0,
        currency: Currency::CNY,
    } + Money {
        amount: 5.5,
        currency: Currency::CNY,
    };
    println!("{}", m3);
    // 期望：¥15.50

    let m6 = Money {
        amount: 20.0,
        currency: Currency::USD,
    } + Money {
        amount: 15.0,
        currency: Currency::USD,
    };
    println!("{}", m6);
    // 期望：$35.00

    // 取消注释测试不同货币相加（应该 panic）
    let bad = Money {
        amount: 1.0,
        currency: Currency::CNY,
    } + Money {
        amount: 1.0,
        currency: Currency::USD,
    };
}
