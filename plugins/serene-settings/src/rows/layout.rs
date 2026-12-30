//! Row heights and where a row sits: the right-click menu's expanded detail lines are shorter and indented.

use crate::*;

/// The height (logical px) of a row: an expanded detail line is shorter than a normal row.
pub(crate) fn row_height(row: &Row) -> i32 {
    match row {
        Row::Detail(_) => DETAIL_H,
        _ => ROW_H,
    }
}

/// The top (logical px, from the top of the rows) of each row; the last value is the total height.
pub(crate) fn row_tops(rows: &[Row]) -> Vec<i32> {
    let mut tops = Vec::with_capacity(rows.len() + 1);
    let mut y = 0;
    tops.push(0);
    for r in rows {
        y += row_height(r);
        tops.push(y);
    }
    tops
}

/// The top (logical px) of row `i`; the total height when `i` is past the last row.
pub(crate) fn row_top(rows: &[Row], i: usize) -> i32 {
    rows.iter().take(i).map(row_height).sum()
}

/// The row under `y` (device px), scrolled by `scroll` (device px), when the rows start at `top` (device px).
pub(crate) fn row_at(rows: &[Row], y: i32, top: i32, scroll: i32, p: &dyn Fn(i32) -> i32) -> Option<usize> {
    if y < top {
        return None;
    }
    let y = y + scroll - top;
    let i = row_tops(rows).partition_point(|&t| p(t) <= y).checked_sub(1)?;
    (i < rows.len()).then_some(i)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows() -> Vec<Row> {
        let d = |s: &str| Row::Detail(menu::Detail::Info(s.into(), String::new()));
        vec![Row::Header("H".into()), d("a"), d("b"), Row::Info("x".into(), String::new())]
    }

    #[test]
    fn detail_rows_are_shorter_and_hit_by_their_own_height() {
        let rows = rows();
        assert_eq!(row_height(&rows[0]), ROW_H);
        assert_eq!(row_height(&rows[1]), DETAIL_H);
        assert_eq!(row_tops(&rows), [0, ROW_H, ROW_H + DETAIL_H, ROW_H + 2 * DETAIL_H, 2 * ROW_H + 2 * DETAIL_H]);
        let p = |v: i32| v;
        assert_eq!(row_at(&rows, ROW_H - 1, 0, 0, &p), Some(0));
        assert_eq!(row_at(&rows, ROW_H, 0, 0, &p), Some(1));
        assert_eq!(row_at(&rows, ROW_H + 2 * DETAIL_H, 0, 0, &p), Some(3));
        assert_eq!(row_at(&rows, 2 * ROW_H + 2 * DETAIL_H, 0, 0, &p), None);
        assert_eq!(row_at(&rows, 0, ROW_H, 0, &p), None);
    }

}
