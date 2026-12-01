/// Find the product of the three most common IDs in the input.
pub fn one(input: &str) -> crate::Result<usize> {
    let mut vs = [0; 1000];
    for line in input.lines() {
        vs[line.parse::<usize>()?] += 1;
    }
    let mut vs = vs.into_iter().enumerate().collect::<Vec<_>>();
    vs.sort_unstable_by_key(|p| i32::MAX - p.1);

    Ok(vs[0].0 * vs[1].0 * vs[2].0)
}

/// Find the product of the three least common IDs in the input.
pub fn two(input: &str) -> crate::Result<usize> {
    let mut vs = [0; 1000];
    for line in input.lines() {
        vs[line.parse::<usize>()?] += 1;
    }
    let mut vs = vs.into_iter().enumerate().collect::<Vec<_>>();
    vs.sort_unstable_by_key(|p| p.1);

    let mut i = 0;
    while vs[i].1 == 0 {
        i += 1;
    }

    Ok(vs[i].0 * vs[i + 1].0 * vs[i + 2].0)
}
