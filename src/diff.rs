// Copyright 2025 Ray Krueger <raykrueger@gmail.com>
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Line-based diff used by watch mode to mark what changed between two
//! versions of a rendered document.
//!
//! `changed_lines` reports the indices of the *new* lines that are not part
//! of the longest common subsequence of the two inputs — that is, lines that
//! were added or whose content was replaced. Deleted lines have no position
//! in the new document and are therefore not reported.

/// Cells in the LCS dynamic-programming table above which we skip the
/// exact algorithm and mark every middle line as changed. Bounds transient
/// memory at ~16 MB (4M × 4-byte cells) for pathological full rewrites.
const MAX_LCS_CELLS: usize = 4_000_000;

/// Return the sorted indices of the lines in `new_lines` that were added or
/// replaced relative to `old_lines`.
pub fn changed_lines(old_lines: &[String], new_lines: &[String]) -> Vec<usize> {
    // Trim the common prefix and suffix so the LCS only ever runs on the
    // edited middle. The suffix is computed after the prefix and clipped to
    // what remains, so the two trims can never overlap.
    let prefix = old_lines
        .iter()
        .zip(new_lines)
        .take_while(|(old, new)| old == new)
        .count();
    let old_tail = &old_lines[prefix..];
    let new_tail = &new_lines[prefix..];
    let suffix = old_tail
        .iter()
        .rev()
        .zip(new_tail.iter().rev())
        .take_while(|(old, new)| old == new)
        .count();

    let old_mid = &old_tail[..old_tail.len() - suffix];
    let new_mid = &new_tail[..new_tail.len() - suffix];

    let mut changed: Vec<usize> = Vec::new();
    if old_mid.is_empty() || new_mid.is_empty() {
        // Pure insertion or deletion: every new middle line is new.
        changed.extend(prefix..prefix + new_mid.len());
        return changed;
    }

    if old_mid.len() * new_mid.len() > MAX_LCS_CELLS {
        // Too large for the exact algorithm (effectively a full rewrite);
        // treat the whole middle as changed rather than blowing up memory.
        changed.extend(prefix..prefix + new_mid.len());
        return changed;
    }

    // lcs[i][j] = length of the LCS of old_mid[..i] and new_mid[..j].
    let rows = old_mid.len() + 1;
    let cols = new_mid.len() + 1;
    let mut lcs = vec![0u32; rows * cols];
    for (i, old_line) in old_mid.iter().enumerate() {
        for (j, new_line) in new_mid.iter().enumerate() {
            let cell = (i + 1) * cols + (j + 1);
            lcs[cell] = if old_line == new_line {
                lcs[i * cols + j] + 1
            } else {
                lcs[i * cols + j + 1].max(lcs[(i + 1) * cols + j])
            };
        }
    }

    // Backtrack from (n, m): a diagonal step keeps a common line, a step
    // into new_mid marks that new line as changed.
    let (mut i, mut j) = (old_mid.len(), new_mid.len());
    while i > 0 || j > 0 {
        if i > 0
            && j > 0
            && old_mid[i - 1] == new_mid[j - 1]
            && lcs[i * cols + j] == lcs[(i - 1) * cols + (j - 1)] + 1
        {
            i -= 1;
            j -= 1;
        } else if j > 0 && (i == 0 || lcs[i * cols + j] == lcs[i * cols + (j - 1)]) {
            changed.push(prefix + j - 1);
            j -= 1;
        } else {
            i -= 1;
        }
    }
    changed.reverse();
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(values: &[&str]) -> Vec<String> {
        values.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn test_no_change_yields_no_marks() {
        let doc = lines(&["# Title", "body", "tail"]);
        assert!(changed_lines(&doc, &doc).is_empty());
    }

    #[test]
    fn test_pure_insertion_marks_new_lines() {
        let old = lines(&["a", "b"]);
        let new = lines(&["a", "x", "y", "b"]);
        assert_eq!(changed_lines(&old, &new), vec![1, 2]);
    }

    #[test]
    fn test_pure_deletion_marks_nothing() {
        let old = lines(&["a", "b", "c"]);
        let new = lines(&["a", "c"]);
        assert!(changed_lines(&old, &new).is_empty());
    }

    #[test]
    fn test_replacement_marks_new_lines() {
        let old = lines(&["a", "b", "c"]);
        let new = lines(&["a", "x", "y", "c"]);
        assert_eq!(changed_lines(&old, &new), vec![1, 2]);
    }

    #[test]
    fn test_multiple_hunks() {
        let old = lines(&["a", "b", "c", "d", "e"]);
        let new = lines(&["a", "B", "c", "d", "E"]);
        assert_eq!(changed_lines(&old, &new), vec![1, 4]);
    }

    #[test]
    fn test_full_rewrite_marks_everything() {
        let old = lines(&["a", "b", "c"]);
        let new = lines(&["x", "y", "z"]);
        assert_eq!(changed_lines(&old, &new), vec![0, 1, 2]);
    }

    #[test]
    fn test_empty_old_marks_all_new() {
        let old: Vec<String> = Vec::new();
        let new = lines(&["a", "b"]);
        assert_eq!(changed_lines(&old, &new), vec![0, 1]);
    }

    #[test]
    fn test_empty_new_marks_nothing() {
        let old = lines(&["a", "b"]);
        let new: Vec<String> = Vec::new();
        assert!(changed_lines(&old, &new).is_empty());
    }

    #[test]
    fn test_duplicated_line_needs_suffix_guard() {
        // old = [a], new = [a, a]: the common prefix already consumes the
        // first line; a suffix trim that ignored the remainder would
        // double-count and corrupt the ranges.
        let old = lines(&["a"]);
        let new = lines(&["a", "a"]);
        assert_eq!(changed_lines(&old, &new), vec![1]);
    }

    #[test]
    fn test_unicode_lines_compare_exactly() {
        let old = lines(&["café"]);
        let new = lines(&["café", "naïve"]);
        assert_eq!(changed_lines(&old, &new), vec![1]);
    }

    #[test]
    fn test_grow_then_shrink_document() {
        let old = lines(&["a", "b", "c", "d", "e", "f"]);
        let new = lines(&["a", "b", "X", "f"]);
        // Two common prefix lines, one common suffix line; the middle
        // c/d/e collapsed into the single new line "X".
        assert_eq!(changed_lines(&old, &new), vec![2]);
    }
}
