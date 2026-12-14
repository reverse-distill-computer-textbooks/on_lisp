//! Enumerate finite pure choices while rejecting inconsistent prefixes.
fn solve(n: usize, edges: &[(usize, usize)]) -> Vec<Vec<u8>> {
    // The fixture contract is 0 <= a < b < n for every edge (a,b).
    fn visit(n: usize, edges: &[(usize, usize)], path: &mut Vec<u8>, out: &mut Vec<Vec<u8>>) {
        let i = path.len();
        if i == n { out.push(path.clone()); return; }
        for color in 0..3 {
            if edges.iter().any(|&(a,b)| b == i && path[a] == color) { continue; }
            path.push(color);
            visit(n, edges, path, out);
            path.pop();
        }
    }
    let mut out = Vec::new();
    visit(n, edges, &mut Vec::new(), &mut out);
    out
}

fn main() {
    let answers = solve(3, &[(0,1), (0,2), (1,2)]);
    let first: String = answers[0].iter().map(|&c| char::from(b'0'+c)).collect();
    println!("triangle: {} colorings; first={first}", answers.len());
}

#[test]
fn all_small_graphs() {
    for n in 0..=5 {
        let pairs: Vec<_> = (0..n).flat_map(|b| (0..b).map(move |a| (a,b))).collect();
        for mask in 0..(1usize << pairs.len()) {
            let edges: Vec<_> = pairs.iter().enumerate()
                .filter_map(|(i,&p)| (mask >> i & 1 == 1).then_some(p)).collect();
            let expect: Vec<_> = (0..3usize.pow(n as u32)).filter_map(|mut k| {
                let mut c = vec![0; n];
                for slot in c.iter_mut().rev() { *slot = (k%3) as u8; k /= 3; }
                edges.iter().all(|&(a,b)| c[a] != c[b]).then_some(c)
            }).collect();
            assert_eq!(solve(n, &edges), expect);
        }
    }
}
