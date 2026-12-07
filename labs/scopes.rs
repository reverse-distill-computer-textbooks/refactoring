fn select(a: Option<usize>, b: Option<usize>, c: Option<usize>) -> Option<usize> {
    a.or(b).or(c)
}
fn render<'a>(scope: Option<usize>, names: [&'a str; 2]) -> &'a str {
    scope.map_or("<unresolved>", |i| names[i])
}
fn reference<'a>(a: Option<usize>, b: Option<usize>, c: Option<usize>, names: [&'a str; 2]) -> &'a str {
    let mut answer = "<unresolved>";
    for prior in [c, b, a] {
        if let Some(i) = prior { answer = names[i]; }
    }
    answer
}
fn main() {
    let ids = [None, Some(0), Some(1)];
    let maps = [["alpha", "beta"], ["shared", "shared"]];
    let (mut cases, mut misses) = (0, 0);
    for a in ids {
        for b in ids {
            for c in ids {
                for names in maps {
                    let answer = reference(a,b,c,names);
                    assert_eq!(render(select(a,b,c),names), answer);
                    misses += usize::from(render(c,names) != answer);
                    cases += 1;
                }
            }
        }
    }
    assert_eq!(select(Some(0),Some(1),Some(1)),Some(0));
    assert_eq!((cases,misses),(54,24));
    println!("scope combinations: {cases}");
    println!("running-only mutation mismatches: {misses}");
}
