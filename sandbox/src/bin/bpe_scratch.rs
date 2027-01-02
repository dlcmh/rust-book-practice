type TokenId = u16;
type Rule = ((TokenId, TokenId), TokenId);

fn learn_bpe() -> Vec<Rule> {
    let mut rules = Vec::new();
    rules.push(((1, 2), 3));
    rules.push(((1, 2), 3));
    rules
}

fn main() {
    let rules = learn_bpe();
    println!("{:?}", rules);
}
