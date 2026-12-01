#[derive(Debug)]
struct Dial {
    current: i32,
    times_hit_zero: i32,
    times_crossed_zero: i32,
}

impl Dial {
    fn new(current: i32) -> Self {
        Self {
            current,
            times_hit_zero: 0,
            times_crossed_zero: 0,
        }
    }

    fn spin(&mut self, amount: i32) {
        let initial = self.current;
        let naive_pos = self.current + amount;

        // Handle sign changes (zero crossing)
        if (naive_pos > 0 && initial < 0) || (naive_pos < 0 && initial > 0) {
            self.times_crossed_zero += 1;
        }

        // Handle full rotations
        let modded = naive_pos % 100;
        if modded != naive_pos {
            let div = naive_pos.abs() / 100;
            if div >= 1 {
                self.times_crossed_zero += div;
            }
        } else if naive_pos == 0 {
            // Landed exactly on zero
            self.times_crossed_zero += 1;
        }

        // Calculate final position
        self.current = if modded < 0 { modded + 100 } else { modded };

        // Track exact hits
        if self.current == 0 {
            self.times_hit_zero += 1;
        }
    }

    fn spin_by_instruction(&mut self, instruction: &str) {
        let (direction, angle) = instruction.split_at(1);
        let angle: i32 = angle.parse().unwrap();

        if direction == "L" {
            self.spin(-angle)
        } else {
            self.spin(angle)
        }
    }
}

fn main() {
    let input: Vec<&str> = include_str!("../input.txt")
        .split("\n")
        .filter(|x| !x.is_empty())
        .collect();

    let mut dial = Dial::new(50);

    for instruction in input {
        dial.spin_by_instruction(instruction);
    }

    println!("Exact hits: {}", dial.times_hit_zero);
    println!("Zero corsses: {}", dial.times_crossed_zero);
}

#[test]
fn test_spin() {
    let mut dial = Dial {
        current: 0,
        times_crossed_zero: 0,
        times_hit_zero: 0,
    };

    dial.spin(10);
    assert_eq!(dial.current, 10);
    dial.spin(100);
    assert_eq!(dial.current, 10);
    dial.spin(-20);
    assert_eq!(dial.current, 90);
}

#[test]
fn test_spin_by_instruction() {
    let mut dial = Dial::new(50);

    dial.spin_by_instruction("L68");
    assert_eq!(dial.current, 82);

    dial.spin_by_instruction("L30");
    assert_eq!(dial.current, 52);

    dial.spin_by_instruction("R48");
    assert_eq!(dial.current, 0);

    dial.spin_by_instruction("L5");
    assert_eq!(dial.current, 95);

    dial.spin_by_instruction("R60");
    assert_eq!(dial.current, 55);

    dial.spin_by_instruction("L55");
    assert_eq!(dial.current, 0);

    dial.spin_by_instruction("L1");
    assert_eq!(dial.current, 99);
}

#[test]
fn test2() {
    let mut dial = Dial::new(50);

    dial.spin_by_instruction("L68");
    assert_eq!(dial.times_crossed_zero, 1);
    dial.spin_by_instruction("L30");
    dial.spin_by_instruction("R48");
    assert_eq!(dial.times_crossed_zero, 2);
    dial.spin_by_instruction("L5");
    assert_eq!(dial.times_crossed_zero, 2);
    dial.spin_by_instruction("R60");
    assert_eq!(dial.times_crossed_zero, 3);
    dial.spin_by_instruction("L55");
    assert_eq!(dial.times_crossed_zero, 4);
    dial.spin_by_instruction("L1");
    dial.spin_by_instruction("L99");
    assert_eq!(dial.times_crossed_zero, 5);
    dial.spin_by_instruction("R14");
    dial.spin_by_instruction("L82");

    assert_eq!(dial.times_crossed_zero, 6);

    dial.spin_by_instruction("L1000");
    assert_eq!(dial.times_crossed_zero, 16);

    dial.spin_by_instruction("L32");
    assert_eq!(dial.times_crossed_zero, 17);

    dial.spin_by_instruction("R100");
    assert_eq!(dial.times_crossed_zero, 18);

    dial.spin_by_instruction("L100");
    assert_eq!(dial.times_crossed_zero, 19);

    dial.spin_by_instruction("L1");
    dial.spin_by_instruction("R100");
    assert_eq!(dial.times_crossed_zero, 20);

    dial.spin_by_instruction("R1000");
    assert_eq!(dial.times_crossed_zero, 30);
    dial.spin_by_instruction("R1001");
    assert_eq!(dial.times_crossed_zero, 41);

    dial.spin_by_instruction("L1");
    dial.spin_by_instruction("R2");
    assert_eq!(dial.times_crossed_zero, 42);

    dial.spin_by_instruction("R99");
    assert_eq!(dial.times_crossed_zero, 43);
    dial.spin_by_instruction("R1");
    dial.spin_by_instruction("L2");
    assert_eq!(dial.times_crossed_zero, 44);

    dial.spin_by_instruction("R1");
    assert_eq!(dial.times_crossed_zero, 45);
    dial.spin_by_instruction("R200");
    assert_eq!(dial.times_crossed_zero, 47);
}
