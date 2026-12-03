use std::collections::HashMap;

pub fn solve(input: &[i32], take_top_n: usize, most: bool) -> i32 {
    let mut hash_map = HashMap::new();

    for value in input.iter() {
        let count = hash_map.get_mut(value);
        if let Some(count) = count {
            *count += 1;
        } else {
            hash_map.insert(value, 1 as usize);
        }
    }

    let mut rev: HashMap<usize, Vec<i32>> = HashMap::new();
    for (&value, count) in hash_map.iter() {
        if let Some(old) = rev.get_mut(count) {
            old.push(*value);
        } else {
            rev.insert(*count, vec![*value]);
        }
    }

    let mut x = rev.iter().collect::<Vec<_>>();
    x.sort_by(|(a, _), (b, _)| a.cmp(b));

    if most {
        return collect(x.iter().rev(), take_top_n);
    }
    collect(x.iter(), take_top_n)
}

fn collect<'a>(i: impl Iterator<Item = &'a (&'a usize, &'a Vec<i32>)>, n: usize) -> i32 {
    i.flat_map(|&(_, v)| v.clone())
        .take(n)
        .reduce(|acc, e| acc * e)
        .expect("The input should contain atleast one value")
}
