fn primero<T>(items: &[T]) -> Option<&T> {
    if items.len() == 0 {
        None
    } else {
        items.first()
    }
}

fn intercambiar<A, B>(par: (A, B)) -> (B, A) {
    (par.1, par.0)
}

fn contar<T: std::cmp::PartialEq>(items: &[T], objetivo: &T) -> usize {
    items.iter().fold(0, |acc, i| if i == objetivo { acc + 1 } else { acc })
}

fn main() {
    assert_eq!(primero(&[1, 2, 3]), Some(&1));
    assert_eq!(primero(&["a", "b"]), Some(&"a"));
    assert_eq!(primero::<i32>(&[]), None);
    assert_eq!(intercambiar((1, "uno")), ("uno", 1));
    assert_eq!(contar(&[1, 2, 1, 3, 1], &1), 3);
    assert_eq!(contar(&["a", "b"], &"c"), 0);
}
