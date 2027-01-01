use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiffLine {
    Unchanged(String),
    Added(String),
    Removed(String),
}

type CommonLengthTable = Vec<Vec<u32>>;

const MOST_COMPARED_LINE_PAIRS: usize = 4_000_000;

#[must_use]
pub fn diff_lines(
    previous_document: &str,
    current_document: &str,
) -> Vec<DiffLine> {
    let previous_lines: Vec<&str> = previous_document.lines().collect();
    let current_lines: Vec<&str> = current_document.lines().collect();
    let start = count_equal_lines(
        previous_lines.iter().copied(),
        current_lines.iter().copied(),
    );
    let mut diff = Vec::new();
    mark_lines(&mut diff, DiffLine::Unchanged, &previous_lines[..start]);

    let mut previous_rest = &previous_lines[start..];
    let mut current_rest = &current_lines[start..];
    let mut equal_end: &[&str] = &[];
    if !fits_the_table(previous_rest, current_rest) {
        let end = count_equal_lines(
            previous_rest.iter().rev().copied(),
            current_rest.iter().rev().copied(),
        );
        (previous_rest, equal_end) =
            previous_rest.split_at(previous_rest.len() - end);
        current_rest = &current_rest[..current_rest.len() - end];
    }
    if fits_the_table(previous_rest, current_rest) {
        diff_with_table(&mut diff, previous_rest, current_rest);
    } else {
        mark_lines(&mut diff, DiffLine::Removed, previous_rest);
        mark_lines(&mut diff, DiffLine::Added, current_rest);
    }
    mark_lines(&mut diff, DiffLine::Unchanged, equal_end);
    diff
}

fn count_equal_lines<'document>(
    previous_lines: impl Iterator<Item = &'document str>,
    current_lines: impl Iterator<Item = &'document str>,
) -> usize {
    let pairs = previous_lines.zip(current_lines);
    pairs
        .take_while(|(previous, current)| previous == current)
        .count()
}

fn fits_the_table(previous_lines: &[&str], current_lines: &[&str]) -> bool {
    let pair_count = previous_lines.len().checked_mul(current_lines.len());
    pair_count.is_some_and(|count| count <= MOST_COMPARED_LINE_PAIRS)
}

fn mark_lines(
    diff: &mut Vec<DiffLine>,
    mark: fn(String) -> DiffLine,
    lines: &[&str],
) {
    diff.extend(lines.iter().map(|line| mark((*line).to_owned())));
}

fn diff_with_table(
    diff: &mut Vec<DiffLine>,
    previous_lines: &[&str],
    current_lines: &[&str],
) {
    let common_lengths =
        measure_common_suffixes(previous_lines, current_lines);
    let mut previous_index = 0;
    let mut current_index = 0;
    while previous_index < previous_lines.len()
        && current_index < current_lines.len()
    {
        let previous_line = previous_lines[previous_index];
        let current_line = current_lines[current_index];
        if previous_line == current_line {
            diff.push(DiffLine::Unchanged(previous_line.to_owned()));
            previous_index += 1;
            current_index += 1;
        } else if common_lengths[previous_index + 1][current_index]
            >= common_lengths[previous_index][current_index + 1]
        {
            diff.push(DiffLine::Removed(previous_line.to_owned()));
            previous_index += 1;
        } else {
            diff.push(DiffLine::Added(current_line.to_owned()));
            current_index += 1;
        }
    }
    mark_lines(diff, DiffLine::Removed, &previous_lines[previous_index..]);
    mark_lines(diff, DiffLine::Added, &current_lines[current_index..]);
}

fn measure_common_suffixes(
    previous_lines: &[&str],
    current_lines: &[&str],
) -> CommonLengthTable {
    let mut lengths =
        vec![vec![0; current_lines.len() + 1]; previous_lines.len() + 1];
    for previous_index in (0..previous_lines.len()).rev() {
        for current_index in (0..current_lines.len()).rev() {
            let is_same_line =
                previous_lines[previous_index] == current_lines[current_index];
            let length_after_both =
                lengths[previous_index + 1][current_index + 1];
            let length_after_previous =
                lengths[previous_index + 1][current_index];
            let length_after_current =
                lengths[previous_index][current_index + 1];
            lengths[previous_index][current_index] = if is_same_line {
                length_after_both + 1
            } else {
                length_after_previous.max(length_after_current)
            };
        }
    }
    lengths
}
