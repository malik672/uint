use core::cmp::Ordering;

pub fn cmp_i8_trick(a: &[u64; 4], b: &[u64; 4]) -> Ordering {
    for i in (0..4).rev() {
        match i8::from(a[i] > b[i]) - i8::from(a[i] < b[i]) {
            -1 => return Ordering::Less,
            0 => {}
            1 => return Ordering::Greater,
            _ => unsafe { core::hint::unreachable_unchecked() },
        }
    }
    Ordering::Equal
}

pub fn cmp_builtin(a: &[u64; 4], b: &[u64; 4]) -> Ordering {
    for i in (0..4).rev() {
        match a[i].cmp(&b[i]) {
            Ordering::Equal => {}
            non_eq => return non_eq,
        }
    }
    Ordering::Equal
}

pub fn main() {
    let a = [1, 2, 3, 4];
    let b = [1, 2, 3, 5];
    let c = [1, 2, 3, 4];
    let d = [1, 2, 3, 3];

    // Test cases
    assert_eq!(cmp_i8_trick(&a, &b), cmp_builtin(&a, &b)); // Less
    assert_eq!(cmp_i8_trick(&a, &c), cmp_builtin(&a, &c)); // Equal
    assert_eq!(cmp_i8_trick(&a, &d), cmp_builtin(&a, &d)); // Greater

    println!("a < b: {:?}", cmp_i8_trick(&a, &b));
    println!("a == c: {:?}", cmp_i8_trick(&a, &c));
    println!("a > d: {:?}", cmp_i8_trick(&a, &d));
}
