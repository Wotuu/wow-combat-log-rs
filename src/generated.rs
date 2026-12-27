//! Generated input for the tests that compare a routine with a plainer one that defines its
//! result.

/// Every string of up to `max_pieces` of `pieces`, the empty one included.
pub(crate) fn all_strings(pieces: &[&str], max_pieces: usize) -> Vec<String> {
    let mut strings = vec![String::new()];
    let mut previous = 0;
    for _ in 0..max_pieces {
        let end = strings.len();
        for index in previous..end {
            for piece in pieces {
                strings.push(format!("{}{piece}", strings[index]));
            }
        }
        previous = end;
    }

    strings
}

/// `count` strings of up to `max_pieces` of `pieces`, the same ones on every run.
pub(crate) fn random_strings(
    pieces: &[&str],
    max_pieces: usize,
    count: usize,
) -> impl Iterator<Item = String> {
    let mut state = 1u64;
    let mut below = move |limit: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);

        (state >> 33) as usize % limit
    };

    (0..count).map(move |_| {
        let length = below(max_pieces + 1);
        (0..length).map(|_| pieces[below(pieces.len())]).collect()
    })
}
