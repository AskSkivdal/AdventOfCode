
#[derive(PartialEq)]
enum Direction {
    NONE,
    ASCENDING,
    DESCENDING
}


fn is_report_safe(mut report: Vec<i32>) -> bool {
    let mut last = report.remove(0);
    let mut dir: Direction = Direction::NONE;

    for i in report {
        let diff = last - i;
        let ascending = diff.abs() == diff;

        if !(diff.abs() >= 1 && diff.abs() <= 3) {
            return false
        }

        if dir == Direction::NONE {
            if ascending {
                dir = Direction::ASCENDING;
            } else {
                dir = Direction::DESCENDING;
            }
        }

        if ascending {
            if dir != Direction::ASCENDING {
                return false
            }
        } else {
            if dir != Direction::DESCENDING {
                return false
            }
        }

        last = i;


    }



    return true
}

#[test]
fn test_is_report_safe() {
    assert!(is_report_safe(vec![7, 6, 4, 2, 1]));
    assert!(is_report_safe(vec![1, 3, 6, 7, 9]));

    assert!(!is_report_safe(vec![1, 2, 7, 8, 9]));
    assert!(!is_report_safe(vec![9, 7, 6, 2, 1]));

}


fn main() {
    let levels: Vec<Vec<i32>> = include_str!("../input.txt")
        .split("\n")
        .filter(|x| *x != "")
        .map(|v| v.split(" ").map(| m| i32::from_str_radix(m, 10).unwrap()).collect())
        .collect();


    let mut safe_count = 0;

    for rep in levels {
        if is_report_safe(rep.clone()) {
            safe_count += 1;
        }
    }

    println!("{:?}", safe_count);
}
