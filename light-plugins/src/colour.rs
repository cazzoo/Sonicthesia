use crate::model::Rgb;

/// Index of the colour closest to `c`, the first one on a tie; 0 for an empty list.
pub fn nearest(c: Rgb, list: &[Rgb]) -> usize {
    let distance = |other: &Rgb| -> u32 {
        c.iter()
            .zip(other)
            .map(|(&a, &b)| u32::from(a.abs_diff(b)).pow(2))
            .sum()
    };
    list.iter()
        .enumerate()
        .min_by_key(|(_, other)| distance(other))
        .map_or(0, |(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_closest_and_the_first_on_a_tie() {
        let list = [[255, 0, 0], [0, 255, 0], [0, 0, 255]];
        assert_eq!(nearest([200, 30, 10], &list), 0);
        assert_eq!(nearest([10, 10, 200], &list), 2);
        assert_eq!(nearest([0, 0, 0], &list), 0);
        assert_eq!(nearest([1, 2, 3], &[[9, 9, 9], [9, 9, 9]]), 0);
        assert_eq!(nearest([1, 2, 3], &[]), 0);
    }
}
