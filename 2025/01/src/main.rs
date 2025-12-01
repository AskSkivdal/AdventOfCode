struct Dial(i32);

impl Dial {
    fn spin(&mut self, amount: i32) {
        let mut current = self.0 + amount;

        if current < 0 {
            current = 100 - current.abs()
        }

        self.0 = current % 100
    }

    fn spin_by_instruction(&mut self, instruction: &str) {
        let (direction, angle) = instruction.split_at(1);
        let angle: i32 = angle.parse().unwrap();

        if direction == "L" {
            self.spin(-angle);
        } else {
            self.spin(angle);
        }
    }
}

fn main() {
    let input: Vec<&str> = include_str!("../input.txt")
        .split("\n")
        .filter(|x| !x.is_empty())
        .collect();

    let mut dial = Dial(50);

    let mut zero_hits = 0;

    for instruction in input {
        dial.spin_by_instruction(instruction);
        if dial.0 == 0 {
            zero_hits += 1;
        }
    }

    println!("{}", zero_hits);
}

#[test]
fn test_spin() {
    let mut dial = Dial(0);

    dial.spin(10);
    assert_eq!(dial.0, 10);
    dial.spin(100);
    assert_eq!(dial.0, 10);
    dial.spin(-20);
    assert_eq!(dial.0, 90);
}

#[test]
fn test_spin_by_instruction() {
    let mut dial = Dial(50);

    dial.spin_by_instruction("L68");
    assert_eq!(dial.0, 82);

    dial.spin_by_instruction("L30");
    assert_eq!(dial.0, 52);

    dial.spin_by_instruction("R48");
    assert_eq!(dial.0, 0);

    dial.spin_by_instruction("L5");
    assert_eq!(dial.0, 95);

    dial.spin_by_instruction("R60");
    assert_eq!(dial.0, 55);

    dial.spin_by_instruction("L55");
    assert_eq!(dial.0, 0);

    dial.spin_by_instruction("L1");
    assert_eq!(dial.0, 99);
}
