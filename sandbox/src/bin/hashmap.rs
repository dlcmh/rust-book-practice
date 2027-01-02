use std::collections::{HashMap, hash_map::Entry};

fn main() {
    let mut h: HashMap<(usize, usize), usize> = HashMap::new();

    // #1
    h.insert((1, 1), 1);
    h.insert((1, 2), 1);
    println!("#1: {:?}", h);
    // #1: {(1, 1): 1, (1, 2): 1}

    // #2
    println!("#2a: {:?}", h.entry((1, 2)));
    // #2a: Entry(OccupiedEntry { key: (1, 2), value: 1, .. })

    println!("#2b: {:?}", h.get(&(1, 2)));
    // #2b: Some(1)

    println!("#2c: {:?}", h.get(&(9, 9)));
    // #2c: None

    // If no entry, first insert one with value = 0 (default for usize),
    // or if an entry already exists,
    // increment its value by 1.
    let new_entry: (usize, usize) = (1, 3);
    *h.entry(new_entry).or_default() += 1;
    println!("#2d: {:?}", h.get(&new_entry));
    // #2d: Some(1)

    // Increment value of existing entry by 33
    let existing_entry: (usize, usize) = (1, 1);
    if let Some(v) = h.get_mut(&existing_entry) {
        *v += 33;
    }
    println!("#2e: {:?}", h.get(&existing_entry));
    // #2e: Some(34)

    println!("3a: {:?}", h.entry((1, 1)));
    // 3a: Entry(OccupiedEntry { key: (1, 1), value: 1, .. })

    match h.entry((1, 1)) {
        Entry::Occupied(e) => println!("3b: occupied key={:?} value={:?}", e.key(), e.get()),
        Entry::Vacant(e) => println!("3b: vacant key={:?}", e.key()),
    }
    // 3b: occupied key=(1, 1) value=1

    match h.entry((9, 9)) {
        Entry::Occupied(e) => println!("3b: occupied key={:?} value={:?}", e.key(), e.get()),
        Entry::Vacant(e) => println!("3b: vacant key={:?}", e.key()),
    }
    // 3b: vacant key=(9, 9)
}
