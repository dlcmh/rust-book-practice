use std::collections::HashMap;

type TokenId = u16;
type Rule = ((TokenId, TokenId), TokenId);

fn learn_bpe(data: &[u8], num_merges: usize) -> Vec<Rule> {
    println!("data: {:?}", data);
    let mut tokens: Vec<u16> = data.iter().map(|&b| b as u16).collect();
    println!("tokens: {:?}", tokens);
    let mut rules = Vec::new();
    let mut next_id: u16 = 256;

    for _ in 0..num_merges {
        let mut counts: HashMap<(u16, u16), usize> = HashMap::new();
        for w in tokens.windows(2) {
            println!("{:?}", (w[0], w[1]));
            *counts.entry((w[0], w[1])).or_insert(0) += 1;
        }
    }

    rules.push(((1, 2), 3));
    rules.push(((1, 2), 3));
    rules
}

const NUM_MERGES: usize = 3;
fn main() {
    // let data = vec![1]; // data: [1]

    // let data = String::from("中文").as_bytes();
    // Why the error occurs:
    // String::from("中文") produces an owned temporary String. Calling .as_bytes() on it returns &[u8], a borrow tied to the temporary's lifetime. Since the temporary is not bound to any variable, it is dropped at the end of the statement (line 14), leaving data dangling. The compiler's suggestion is exactly right: bind the String first:
    // let binding = String::from("中文");
    // let data = binding.as_bytes();   // borrows from `binding`, which lives longer

    let data = String::from("中文").into_bytes(); // data: [228, 184, 173, 230, 150, 135]

    let rules = learn_bpe(&data, NUM_MERGES);
    println!("rules: {:?}", rules);
}
