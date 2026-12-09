//! Port of the parts of Python's `difflib` used by thefuck: `SequenceMatcher`
//! ratios and `get_close_matches`, including the autojunk heuristic and
//! the exact `(score, candidate)` ordering of `heapq.nlargest`.

use std::collections::HashMap;

pub struct SequenceMatcher {
    a: Vec<char>,
    b: Vec<char>,
    b2j: HashMap<char, Vec<usize>>,
    full_b_count: Option<HashMap<char, usize>>,
    matching_blocks: Option<usize>,
}

fn calculate_ratio(matches: usize, length: usize) -> f64 {
    if length > 0 { 2.0 * matches as f64 / length as f64 } else { 1.0 }
}

impl SequenceMatcher {
    pub fn new(a: &str, b: &str) -> Self {
        let mut matcher = SequenceMatcher {
            a: Vec::new(),
            b: Vec::new(),
            b2j: HashMap::new(),
            full_b_count: None,
            matching_blocks: None,
        };
        matcher.set_seq2(b);
        matcher.set_seq1(a);
        matcher
    }

    pub fn set_seq1(&mut self, a: &str) {
        self.a = a.chars().collect();
        self.matching_blocks = None;
    }

    pub fn set_seq2(&mut self, b: &str) {
        self.b = b.chars().collect();
        self.matching_blocks = None;
        self.full_b_count = None;
        self.chain_b();
    }

    fn chain_b(&mut self) {
        let mut b2j: HashMap<char, Vec<usize>> = HashMap::new();
        for (i, &elt) in self.b.iter().enumerate() {
            b2j.entry(elt).or_default().push(i);
        }
        let n = self.b.len();
        if n >= 200 {
            let ntest = n / 100 + 1;
            b2j.retain(|_, idxs| idxs.len() <= ntest);
        }
        self.b2j = b2j;
    }

    /// `find_longest_match(alo, ahi, blo, bhi)` without junk (thefuck never passes `isjunk`).
    fn find_longest_match(&self, alo: usize, ahi: usize, blo: usize, bhi: usize) -> (usize, usize, usize) {
        let (a, b) = (&self.a, &self.b);
        let (mut besti, mut bestj, mut bestsize) = (alo, blo, 0usize);
        let mut j2len: HashMap<usize, usize> = HashMap::new();
        for (i, elt) in a.iter().enumerate().take(ahi).skip(alo) {
            let mut new_j2len: HashMap<usize, usize> = HashMap::new();
            if let Some(indices) = self.b2j.get(elt) {
                for &j in indices {
                    if j < blo {
                        continue;
                    }
                    if j >= bhi {
                        break;
                    }
                    let k = j.checked_sub(1).and_then(|p| j2len.get(&p)).copied().unwrap_or(0) + 1;
                    new_j2len.insert(j, k);
                    if k > bestsize {
                        besti = i + 1 - k;
                        bestj = j + 1 - k;
                        bestsize = k;
                    }
                }
            }
            j2len = new_j2len;
        }
        // Junk is empty, so only the non-junk extension loops can apply; popular
        // elements removed by autojunk are still "non-junk" for this purpose.
        while besti > alo && bestj > blo && a[besti - 1] == b[bestj - 1] {
            besti -= 1;
            bestj -= 1;
            bestsize += 1;
        }
        while besti + bestsize < ahi && bestj + bestsize < bhi && a[besti + bestsize] == b[bestj + bestsize] {
            bestsize += 1;
        }
        (besti, bestj, bestsize)
    }

    fn matched_count(&mut self) -> usize {
        if let Some(count) = self.matching_blocks {
            return count;
        }
        let mut queue = vec![(0, self.a.len(), 0, self.b.len())];
        let mut total = 0;
        while let Some((alo, ahi, blo, bhi)) = queue.pop() {
            let (i, j, k) = self.find_longest_match(alo, ahi, blo, bhi);
            if k > 0 {
                total += k;
                if alo < i && blo < j {
                    queue.push((alo, i, blo, j));
                }
                if i + k < ahi && j + k < bhi {
                    queue.push((i + k, ahi, j + k, bhi));
                }
            }
        }
        self.matching_blocks = Some(total);
        total
    }

    pub fn ratio(&mut self) -> f64 {
        let matches = self.matched_count();
        calculate_ratio(matches, self.a.len() + self.b.len())
    }

    pub fn quick_ratio(&mut self) -> f64 {
        if self.full_b_count.is_none() {
            let mut counts = HashMap::new();
            for &elt in &self.b {
                *counts.entry(elt).or_insert(0usize) += 1;
            }
            self.full_b_count = Some(counts);
        }
        let full = self.full_b_count.as_ref().expect("initialised above");
        let mut avail: HashMap<char, isize> = HashMap::new();
        let mut matches = 0;
        for &elt in &self.a {
            let numb = match avail.get(&elt) {
                Some(&n) => n,
                None => full.get(&elt).copied().unwrap_or(0) as isize,
            };
            avail.insert(elt, numb - 1);
            if numb > 0 {
                matches += 1;
            }
        }
        calculate_ratio(matches, self.a.len() + self.b.len())
    }

    pub fn real_quick_ratio(&self) -> f64 {
        let (la, lb) = (self.a.len(), self.b.len());
        calculate_ratio(la.min(lb), la + lb)
    }
}

/// `difflib.get_close_matches(word, possibilities, n, cutoff)`.
///
/// Panics with Python's `ValueError` message for invalid `n` or `cutoff`.
pub fn get_close_matches<S: AsRef<str>>(word: &str, possibilities: &[S], n: i64, cutoff: f64) -> Vec<String> {
    if n <= 0 {
        panic!("ValueError: n must be > 0: {n}");
    }
    if !(0.0..=1.0).contains(&cutoff) {
        panic!("ValueError: cutoff must be in [0.0, 1.0]: {cutoff}");
    }
    let mut result: Vec<(f64, &str)> = Vec::new();
    let mut matcher = SequenceMatcher::new("", word);
    for x in possibilities {
        let x = x.as_ref();
        matcher.set_seq1(x);
        if matcher.real_quick_ratio() >= cutoff && matcher.quick_ratio() >= cutoff && matcher.ratio() >= cutoff {
            result.push((matcher.ratio(), x));
        }
    }
    result.sort_by(|l, r| r.0.total_cmp(&l.0).then_with(|| r.1.cmp(l.1)));
    result.truncate(n as usize);
    result.into_iter().map(|(_, x)| x.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ratio_matches_python() {
        assert_eq!(SequenceMatcher::new("abcd", "bcde").ratio(), 0.75);
        assert_eq!(SequenceMatcher::new("", "").ratio(), 1.0);
        assert_eq!(SequenceMatcher::new("fuck", "git push").ratio(), 0.16666666666666666);
    }

    #[test]
    fn close_matches_order_and_cutoff() {
        let words = ["ape", "apple", "peach", "puppy"];
        assert_eq!(get_close_matches("appel", &words, 3, 0.6), vec!["apple", "ape"]);
        assert_eq!(get_close_matches("brnch", &["branch", "status"], 1, 0.6), vec!["branch"]);
        // ties are broken by descending candidate, like heapq.nlargest on tuples
        assert_eq!(get_close_matches("ab", &["xb", "ax", "ab"], 3, 0.1), vec!["ab", "xb", "ax"]);
    }

    #[test]
    #[should_panic(expected = "n must be > 0")]
    fn rejects_non_positive_n() {
        get_close_matches::<&str>("a", &[], 0, 0.6);
    }
}
