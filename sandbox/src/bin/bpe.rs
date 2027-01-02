use std::collections::HashMap;

type TokenId = u16;
type LearnedMergeRule = ((TokenId, TokenId), TokenId);

/// Learn `num_merges` merge rules from `data`.
/// Returns list of (pair, new_token_id) rules.
fn learn_bpe(data: &[u8], num_merges: usize) -> Vec<LearnedMergeRule> {
    // Start: each byte is its own token id (0..=255)
    let mut tokens: Vec<u16> = data.iter().map(|&b| b as u16).collect();
    let mut rules = Vec::new();
    let mut next_id: u16 = 256;

    for _ in 0..num_merges {
        // Count adjacent pairs
        let mut counts: HashMap<(u16, u16), usize> = HashMap::new();
        for w in tokens.windows(2) {
            *counts.entry((w[0], w[1])).or_insert(0) += 1;
        }
        // Find most frequent pair
        let Some((&best_pair, _)) = counts.iter().max_by_key(|&(_, &c)| c) else {
            break;
        };

        // Merge all occurrences
        let mut merged = Vec::with_capacity(tokens.len());
        let mut i = 0;
        while i < tokens.len() {
            if i + 1 < tokens.len() && (tokens[i], tokens[i + 1]) == best_pair {
                merged.push(next_id);
                i += 2;
            } else {
                merged.push(tokens[i]);
                i += 1;
            }
        }
        tokens = merged;
        rules.push((best_pair, next_id));
        next_id += 1;
    }
    rules
}

/// Encode using learned rules (in order).
fn encode(data: &[u8], rules: &[LearnedMergeRule]) -> Vec<u16> {
    let mut tokens: Vec<u16> = data.iter().map(|&b| b as u16).collect();
    for &(pair, new_id) in rules {
        let mut out = Vec::with_capacity(tokens.len());
        let mut i = 0;
        while i < tokens.len() {
            if i + 1 < tokens.len() && (tokens[i], tokens[i + 1]) == pair {
                out.push(new_id);
                i += 2;
            } else {
                out.push(tokens[i]);
                i += 1;
            }
        }
        tokens = out;
    }
    tokens
}

/// Decode token ids back to bytes by reversing merges.
fn decode(tokens: &[u16], rules: &[LearnedMergeRule]) -> Vec<u8> {
    // Build expansion map: id -> (left, right), then expand recursively.
    let mut expansions: HashMap<u16, (u16, u16)> = HashMap::new();
    for &((a, b), id) in rules {
        expansions.insert(id, (a, b));
    }
    fn expand(id: u16, exp: &HashMap<u16, (u16, u16)>, out: &mut Vec<u8>) {
        match exp.get(&id) {
            Some(&(a, b)) => {
                expand(a, exp, out);
                expand(b, exp, out);
            }
            None => out.push(id as u8), // 0..=255 are raw bytes
        }
    }
    let mut out = Vec::new();
    for &t in tokens {
        expand(t, &expansions, &mut out);
    }
    out
}

fn main() {
    let text = b"aaabdaaabac";
    let rules = learn_bpe(text, 3);
    let encoded = encode(text, &rules);
    let decoded = decode(&encoded, &rules);

    println!("original: {} bytes", text.len());
    println!("encoded:  {:?} ({} tokens)", encoded, encoded.len());
    println!("decoded:  {:?}", String::from_utf8_lossy(&decoded));
    assert_eq!(decoded, text);
}
