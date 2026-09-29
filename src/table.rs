//! Table renderer. Port of `lipgloss/table`.

use std::sync::Arc;

use crate::ansi::truncate;
use crate::border::{normal_border, Border};
use crate::join::join_horizontal;
use crate::size::width as str_width;
use crate::style::Style;
use crate::wrap::wrap as wrap_str;
use crate::TOP;

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

/// Sentinel value for the header row in [StyleFunc].
pub const HEADER_ROW: i32 = -1;

// ---------------------------------------------------------------------------
// Data trait
// ---------------------------------------------------------------------------

/// Tabular data source.  Port of `table.Data`.
pub trait Data {
    fn at(&self, row: usize, col: usize) -> &str;
    fn rows(&self) -> usize;
    fn columns(&self) -> usize;
}

// ---------------------------------------------------------------------------
// StringData
// ---------------------------------------------------------------------------

/// String-backed [Data].  Port of `table.StringData`.
pub struct StringData {
    rows: Vec<Vec<String>>,
    columns: usize,
}

impl StringData {
    pub fn new() -> Self {
        StringData {
            rows: Vec::new(),
            columns: 0,
        }
    }

    pub fn append(&mut self, row: Vec<String>) {
        self.columns = self.columns.max(row.len());
        self.rows.push(row);
    }
}

impl Default for StringData {
    fn default() -> Self {
        StringData::new()
    }
}

impl Data for StringData {
    fn at(&self, row: usize, col: usize) -> &str {
        self.rows
            .get(row)
            .and_then(|r| r.get(col))
            .map(|s| s.as_str())
            .unwrap_or("")
    }
    fn rows(&self) -> usize {
        self.rows.len()
    }
    fn columns(&self) -> usize {
        self.columns
    }
}

// ---------------------------------------------------------------------------
// StyleFunc
// ---------------------------------------------------------------------------

pub type StyleFunc = Arc<dyn Fn(i32, usize) -> Style + Send + Sync>;

fn default_style_fn(_: i32, _: usize) -> Style {
    Style::new()
}

// ---------------------------------------------------------------------------
// Table
// ---------------------------------------------------------------------------

/// A styled table renderer.  Port of `table.Table`.
pub struct Table {
    base_style: Style,
    style_fn: StyleFunc,
    border: Border,
    border_top: bool,
    border_bottom: bool,
    border_left: bool,
    border_right: bool,
    border_header: bool,
    border_column: bool,
    border_row: bool,
    border_style: Style,
    headers: Vec<String>,
    data: Box<dyn Data>,

    width: usize,
    height: usize,
    use_manual_height: bool,
    y_offset: usize,
    wrap: bool,
}

impl Table {
    /// Create a new table with default border and no data.
    pub fn new() -> Self {
        Table {
            base_style: Style::new(),
            style_fn: Arc::new(default_style_fn),
            border: normal_border(),
            border_top: true,
            border_bottom: true,
            border_left: true,
            border_right: true,
            border_header: true,
            border_column: true,
            border_row: false,
            border_style: Style::new(),
            headers: Vec::new(),
            data: Box::new(StringData::new()),
            width: 0,
            height: 0,
            use_manual_height: false,
            y_offset: 0,
            wrap: true,
        }
    }

    // --- data ---------------------------------------------------------------

    pub fn headers(mut self, headers: Vec<impl Into<String>>) -> Self {
        self.headers = headers.into_iter().map(|h| h.into()).collect();
        self
    }

    pub fn row(mut self, row: Vec<impl Into<String>>) -> Self {
        if let Some(sd) = self.data.downcast_mut() {
            sd.append(row.into_iter().map(|s| s.into()).collect());
        }
        self
    }

    pub fn rows(mut self, rows: Vec<Vec<impl Into<String>>>) -> Self {
        for row in rows {
            self = self.row(row);
        }
        self
    }

    // --- styling ------------------------------------------------------------

    pub fn style_fn(mut self, f: StyleFunc) -> Self {
        self.style_fn = f;
        self
    }

    pub fn base_style(mut self, style: Style) -> Self {
        self.base_style = style.clone();
        self.border_style = self.border_style.inherit(&style);
        self
    }

    pub fn border(mut self, b: Border) -> Self {
        self.border = b;
        self
    }

    pub fn border_top(mut self, v: bool) -> Self {
        self.border_top = v;
        self
    }
    pub fn border_bottom(mut self, v: bool) -> Self {
        self.border_bottom = v;
        self
    }
    pub fn border_left(mut self, v: bool) -> Self {
        self.border_left = v;
        self
    }
    pub fn border_right(mut self, v: bool) -> Self {
        self.border_right = v;
        self
    }
    pub fn border_header(mut self, v: bool) -> Self {
        self.border_header = v;
        self
    }
    pub fn border_column(mut self, v: bool) -> Self {
        self.border_column = v;
        self
    }
    pub fn border_row(mut self, v: bool) -> Self {
        self.border_row = v;
        self
    }

    pub fn border_style(mut self, style: Style) -> Self {
        self.border_style = style.inherit(&self.base_style);
        self
    }

    pub fn width(mut self, w: usize) -> Self {
        self.width = w;
        self
    }

    pub fn height(mut self, h: usize) -> Self {
        self.height = h;
        self.use_manual_height = true;
        self
    }

    pub fn y_offset(mut self, o: usize) -> Self {
        self.y_offset = o;
        self
    }
    pub fn wrap(mut self, w: bool) -> Self {
        self.wrap = w;
        self
    }

    // --- cell style ---------------------------------------------------------

    fn cell_style(&self, row: i32, col: usize) -> Style {
        self.style_fn.as_ref()(row, col).inherit(&self.base_style)
    }

    // --- render -------------------------------------------------------------

    /// Render the table to an ANSI string.
    pub fn render(&self) -> String {
        self.to_string()
    }
}

impl Default for Table {
    fn default() -> Self {
        Table::new()
    }
}

// Helper: downcast &mut Box<dyn Data> to &mut StringData
trait DataDowncast {
    fn downcast_mut(&mut self) -> Option<&mut StringData>;
}
impl DataDowncast for Box<dyn Data> {
    fn downcast_mut(&mut self) -> Option<&mut StringData> {
        // We know the only concrete impl in this crate is StringData.
        // Use a raw-pointer cast guarded by a type check via a helper trait.
        let ptr: *mut dyn Data = self.as_mut();
        // Safety: we only ever put StringData in here via Table::new().
        unsafe { (ptr as *mut StringData).as_mut() }
    }
}

impl std::fmt::Display for Table {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let has_headers = !self.headers.is_empty();
        let has_rows = self.data.rows() > 0;

        if !has_headers && !has_rows {
            return Ok(());
        }

        // Extend headers with empty cells if data has more columns.
        let mut headers = self.headers.clone();
        if has_headers {
            while headers.len() < self.data.columns() {
                headers.push(String::new());
            }
        }

        let num_cols = if has_headers {
            headers.len().max(self.data.columns())
        } else {
            self.data.columns()
        };

        // Collect all rows as String matrices.
        let data_rows: Vec<Vec<String>> = (0..self.data.rows())
            .map(|r| {
                (0..num_cols)
                    .map(|c| self.data.at(r, c).to_string())
                    .collect()
            })
            .collect();

        // Compute column widths and row heights.
        let (col_widths, row_heights, first_visible, last_visible, overflow_height) =
            self.compute_sizes(&headers, &data_rows, num_cols);

        let mut sb = String::new();

        if self.border_top {
            sb.push_str(&self.construct_top_border(&col_widths));
            sb.push('\n');
        }

        if has_headers {
            sb.push_str(&self.construct_headers(&headers, &col_widths, &row_heights));
        }

        let bottom = if self.border_bottom {
            self.construct_bottom_border(&col_widths)
        } else {
            String::new()
        };

        if self.data.rows() > 0 {
            for r in first_visible..self.data.rows() {
                if last_visible != usize::MAX && r > last_visible {
                    break;
                }
                sb.push_str(&self.construct_row(r, false, &col_widths, &row_heights, has_headers));
            }
            if last_visible != usize::MAX {
                sb.push_str(&self.construct_overflow_row(&col_widths, overflow_height));
            }
        }

        sb.push_str(&bottom);

        // Trim trailing newline then apply max dimensions.
        let trimmed = sb.trim_end_matches('\n');
        let result = Style::new()
            .max_height(self.compute_total_height(&row_heights, has_headers) as i32)
            .max_width(self.width as i32)
            .render(&[trimmed]);

        write!(f, "{}", result)
    }
}

impl Table {
    fn construct_top_border(&self, widths: &[usize]) -> String {
        let mut s = String::new();
        if self.border_left {
            s.push_str(&self.border_style.render(&[&self.border.top_left]));
        }
        for (i, &w) in widths.iter().enumerate() {
            s.push_str(&self.border_style.render(&[&self.border.top.repeat(w)]));
            if i < widths.len() - 1 && self.border_column {
                s.push_str(&self.border_style.render(&[&self.border.middle_top]));
            }
        }
        if self.border_right {
            s.push_str(&self.border_style.render(&[&self.border.top_right]));
        }
        s
    }

    fn construct_bottom_border(&self, widths: &[usize]) -> String {
        let mut s = String::new();
        if self.border_left {
            s.push_str(&self.border_style.render(&[&self.border.bottom_left]));
        }
        for (i, &w) in widths.iter().enumerate() {
            s.push_str(&self.border_style.render(&[&self.border.bottom.repeat(w)]));
            if i < widths.len() - 1 && self.border_column {
                s.push_str(&self.border_style.render(&[&self.border.middle_bottom]));
            }
        }
        if self.border_right {
            s.push_str(&self.border_style.render(&[&self.border.bottom_right]));
        }
        s
    }

    fn construct_headers(&self, headers: &[String], widths: &[usize], heights: &[usize]) -> String {
        let mut sb = String::new();
        let height = heights.first().copied().unwrap_or(1);
        let left = format!("{}\n", self.border_style.render(&[&self.border.left])).repeat(height);
        let left = left.trim_end_matches('\n');

        let mut cells: Vec<String> = Vec::new();
        if self.border_left {
            cells.push(left.to_string());
        }
        for (j, header) in headers.iter().enumerate() {
            let cell_style = self.cell_style(HEADER_ROW, j);
            let header_text = self.truncate_cell(header, HEADER_ROW, j, widths, heights);
            let v_margins = cell_style.get_vertical_margins();
            let h_margins = cell_style.get_horizontal_margins();
            cells.push(
                cell_style
                    .height((height as i32 - v_margins).max(1))
                    .width((widths[j] as i32 - h_margins).max(0))
                    .render(&[&header_text]),
            );
            if j < headers.len() - 1 && self.border_column {
                cells.push(left.to_string());
            }
        }
        if self.border_right {
            let right =
                format!("{}\n", self.border_style.render(&[&self.border.right])).repeat(height);
            cells.push(right.trim_end_matches('\n').to_string());
        }
        sb.push_str(&join_horizontal(
            TOP,
            &cells.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
        ));
        sb.push('\n');

        if self.border_header {
            if self.border_left {
                sb.push_str(&self.border_style.render(&[&self.border.middle_left]));
            }
            for (i, &w) in widths.iter().enumerate() {
                sb.push_str(&self.border_style.render(&[&self.border.top.repeat(w)]));
                if i < widths.len() - 1 && self.border_column {
                    sb.push_str(&self.border_style.render(&[&self.border.middle]));
                }
            }
            if self.border_right {
                sb.push_str(&self.border_style.render(&[&self.border.middle_right]));
            }
            sb.push('\n');
        }
        sb
    }

    fn construct_row(
        &self,
        index: usize,
        is_overflow: bool,
        widths: &[usize],
        heights: &[usize],
        has_headers: bool,
    ) -> String {
        let mut sb = String::new();
        let num_cols = widths.len();
        let height = if !is_overflow {
            let h_offset = if has_headers { 1 } else { 0 };
            heights.get(index + h_offset).copied().unwrap_or(1)
        } else {
            1
        };

        let left = format!("{}\n", self.border_style.render(&[&self.border.left])).repeat(height);
        let left = left.trim_end_matches('\n');

        let mut cells: Vec<String> = Vec::new();
        if self.border_left {
            cells.push(left.to_string());
        }
        for c in 0..num_cols {
            let cell_text = if is_overflow {
                "…".to_string()
            } else {
                self.data.at(index, c).to_string()
            };
            let cell_style = self.cell_style(index as i32, c);
            let cell_text = if !self.wrap && !is_overflow {
                self.truncate_cell(&cell_text, index as i32, c, widths, heights)
            } else {
                cell_text
            };
            let v_margins = cell_style.get_vertical_margins();
            let h_margins = cell_style.get_horizontal_margins();
            cells.push(
                cell_style
                    .height((height as i32 - v_margins).max(1))
                    .max_height(height as i32)
                    .width((widths[c] as i32 - h_margins).max(0))
                    .max_width(widths[c] as i32)
                    .render(&[&cell_text]),
            );
            if c < num_cols - 1 && self.border_column {
                cells.push(left.to_string());
            }
        }
        if self.border_right {
            let right =
                format!("{}\n", self.border_style.render(&[&self.border.right])).repeat(height);
            cells.push(right.trim_end_matches('\n').to_string());
        }
        sb.push_str(&join_horizontal(
            TOP,
            &cells.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
        ));
        sb.push('\n');

        if self.border_row && !is_overflow && index + 1 < self.data.rows() {
            if self.border_left {
                sb.push_str(&self.border_style.render(&[&self.border.middle_left]));
            }
            for (i, &w) in widths.iter().enumerate() {
                sb.push_str(&self.border_style.render(&[&self.border.bottom.repeat(w)]));
                if i < widths.len() - 1 && self.border_column {
                    sb.push_str(&self.border_style.render(&[&self.border.middle]));
                }
            }
            if self.border_right {
                sb.push_str(&self.border_style.render(&[&self.border.middle_right]));
            }
            sb.push('\n');
        }
        sb
    }

    fn construct_overflow_row(&self, widths: &[usize], overflow_height: usize) -> String {
        self.construct_row(0, true, widths, &[overflow_height; 1], false)
    }

    fn truncate_cell(
        &self,
        cell: &str,
        row: i32,
        col: usize,
        widths: &[usize],
        heights: &[usize],
    ) -> String {
        let has_headers = !self.headers.is_empty();
        let h_offset = if has_headers { 1 } else { 0 };
        let height = if row == HEADER_ROW {
            1
        } else {
            heights.get(row as usize + h_offset).copied().unwrap_or(1)
        };
        let cell_width = widths.get(col).copied().unwrap_or(0);
        let cell_style = self.cell_style(row, col);
        let length = (cell_width * height)
            .saturating_sub(cell_style.get_horizontal_padding() as usize)
            .saturating_sub(cell_style.get_horizontal_margins() as usize);
        truncate(cell, length, "…")
    }

    // -------------------------------------------------------------------------
    // Sizing
    // -------------------------------------------------------------------------

    fn compute_sizes(
        &self,
        headers: &[String],
        data_rows: &[Vec<String>],
        num_cols: usize,
    ) -> (Vec<usize>, Vec<usize>, usize, usize, usize) {
        let has_headers = !headers.is_empty();

        // Build all_rows: headers first if present, then data rows.
        let headers_vec: Vec<String>;
        let all_rows: Vec<&Vec<String>> = if has_headers {
            headers_vec = headers.to_vec();
            std::iter::once(&headers_vec)
                .chain(data_rows.iter())
                .collect()
        } else {
            headers_vec = Vec::new();
            let _ = &headers_vec;
            data_rows.iter().collect()
        };

        // Collect per-column info.
        let mut col_max: Vec<usize> = vec![0; num_cols];
        let mut col_medians: Vec<Vec<usize>> = vec![Vec::new(); num_cols];
        let mut col_x_padding: Vec<usize> = vec![0; num_cols];
        let mut col_fixed_width: Vec<usize> = vec![0; num_cols];

        for (row_idx, row) in all_rows.iter().enumerate() {
            let data_row_idx = if has_headers {
                row_idx as i32 - 1
            } else {
                row_idx as i32
            };
            for (j, cell) in row.iter().enumerate().take(num_cols) {
                let cell_w = str_width(cell);
                col_max[j] = col_max[j].max(cell_w);
                if !(has_headers && row_idx == 0) {
                    col_medians[j].push(cell_w);
                }
                let style = self.cell_style(data_row_idx, j);
                col_x_padding[j] = col_x_padding[j].max(style.get_horizontal_frame_size() as usize);
                let fw = style.get_width() as usize;
                if fw > 0 {
                    col_fixed_width[j] = col_fixed_width[j].max(fw);
                }
            }
        }

        // Compute medians.
        let col_median: Vec<usize> = col_medians.iter().map(|v| median(v)).collect();

        // Initial max column widths.
        let mut col_widths: Vec<usize> = (0..num_cols)
            .map(|j| {
                if col_fixed_width[j] > 0 {
                    col_fixed_width[j]
                } else {
                    col_max[j] + col_x_padding[j]
                }
            })
            .collect();

        // Determine target table width.
        let total_border = btoi(self.border_left)
            + btoi(self.border_right)
            + (num_cols.saturating_sub(1)) * btoi(self.border_column);

        let target = if self.width > 0 {
            self.width
        } else {
            col_widths.iter().sum::<usize>() + total_border
        };

        let current_total: usize = col_widths.iter().sum::<usize>() + total_border;

        if current_total <= target {
            // Expand to fill target width.
            col_widths = self.expand_widths(col_widths, &col_fixed_width, total_border, target);
        } else {
            // Shrink to fit.
            col_widths = self.shrink_widths(
                col_widths,
                &col_fixed_width,
                &col_median,
                total_border,
                target,
            );
        }

        // Compute row heights.
        let num_rows = all_rows.len();
        let mut row_heights = vec![1usize; num_rows];
        for (i, row) in all_rows.iter().enumerate() {
            let data_row_idx = if has_headers { i as i32 - 1 } else { i as i32 };
            for (j, cell) in row.iter().enumerate().take(num_cols) {
                let style = self.cell_style(data_row_idx, j);
                let fixed_h = style.get_height() as usize;
                if fixed_h > 0 {
                    row_heights[i] = row_heights[i].max(fixed_h);
                }
                // Headers are always 1 line + padding.
                if has_headers && i == 0 {
                    let vpad = style.get_vertical_frame_size() as usize;
                    row_heights[i] = (1 + vpad).max(row_heights[i]);
                    continue;
                }
                if self.wrap {
                    let content_w =
                        col_widths[j].saturating_sub(style.get_horizontal_frame_size() as usize);
                    let h = detect_content_height(cell, content_w)
                        + style.get_vertical_frame_size() as usize;
                    row_heights[i] = row_heights[i].max(h);
                }
            }
        }

        // Compute visible row range.
        let (first, last, overflow_h) =
            self.visible_row_indexes(&row_heights, num_rows, has_headers);

        (col_widths, row_heights, first, last, overflow_h)
    }

    fn expand_widths(
        &self,
        mut widths: Vec<usize>,
        fixed: &[usize],
        total_border: usize,
        target: usize,
    ) -> Vec<usize> {
        loop {
            let current: usize = widths.iter().sum::<usize>() + total_border;
            if current >= target {
                break;
            }
            let mut shortest_idx = 0;
            let mut shortest_w = usize::MAX;
            for (j, &w) in widths.iter().enumerate() {
                if fixed[j] > 0 {
                    continue;
                }
                if w < shortest_w {
                    shortest_w = w;
                    shortest_idx = j;
                }
            }
            if shortest_w == usize::MAX {
                break;
            }
            widths[shortest_idx] += 1;
        }
        widths
    }

    fn shrink_widths(
        &self,
        mut widths: Vec<usize>,
        fixed: &[usize],
        median: &[usize],
        total_border: usize,
        target: usize,
    ) -> Vec<usize> {
        // Pass 1: shrink columns that are very big (>= half target width).
        loop {
            let current: usize = widths.iter().sum::<usize>() + total_border;
            if current <= target {
                break;
            }
            let mut big_idx: Option<usize> = None;
            let mut big_w = 0;
            for (j, &w) in widths.iter().enumerate() {
                if fixed[j] > 0 {
                    continue;
                }
                if w >= target / 2 && w > big_w {
                    big_w = w;
                    big_idx = Some(j);
                }
            }
            match big_idx {
                Some(i) if widths[i] > 0 => widths[i] -= 1,
                _ => break,
            }
        }
        // Pass 2: shrink column with biggest excess over median.
        loop {
            let current: usize = widths.iter().sum::<usize>() + total_border;
            if current <= target {
                break;
            }
            let mut best_diff = 0i32;
            let mut best_idx: Option<usize> = None;
            for (j, &w) in widths.iter().enumerate() {
                if fixed[j] > 0 {
                    continue;
                }
                let diff = w as i32 - median[j] as i32;
                if diff > 0 && diff > best_diff {
                    best_diff = diff;
                    best_idx = Some(j);
                }
            }
            match best_idx {
                Some(i) if widths[i] > 0 => widths[i] -= 1,
                _ => break,
            }
        }
        // Pass 3: shrink any biggest remaining column.
        loop {
            let current: usize = widths.iter().sum::<usize>() + total_border;
            if current <= target {
                break;
            }
            let mut big_idx: Option<usize> = None;
            let mut big_w = 0;
            for (j, &w) in widths.iter().enumerate() {
                if fixed[j] > 0 {
                    continue;
                }
                if w > big_w {
                    big_w = w;
                    big_idx = Some(j);
                }
            }
            match big_idx {
                Some(i) if widths[i] > 0 => widths[i] -= 1,
                _ => break,
            }
        }
        widths
    }

    fn visible_row_indexes(
        &self,
        heights: &[usize],
        num_rows: usize,
        has_headers: bool,
    ) -> (usize, usize, usize) {
        if !self.use_manual_height {
            return (0, usize::MAX, 0);
        }
        let last_index = num_rows.saturating_sub(1 + btoi(has_headers));
        let h_offset = btoi(has_headers);

        let fixed = btoi(self.border_top)
            + btoi(self.border_bottom)
            + if has_headers { heights[0] } else { 0 }
            + btoi(has_headers && self.border_header);

        let mut available = self.height.saturating_sub(fixed) + btoi(self.border_row);

        let mut first = self.y_offset;
        let mut last = first.saturating_sub(1);

        // Grow downward.
        while available > 0 && last < last_index {
            let row_h =
                heights.get(last + 1 + h_offset).copied().unwrap_or(1) + btoi(self.border_row);
            let overflow = if last + 1 < last_index {
                1 + btoi(self.border_row)
                    + heights
                        .get(last + 2 + h_offset)
                        .copied()
                        .unwrap_or(0)
                        .saturating_sub(heights.get(last + 2 + h_offset).copied().unwrap_or(0))
                    + btoi(self.border_row)
            } else {
                0
            };
            if available < row_h + overflow {
                break;
            }
            last += 1;
            available = available.saturating_sub(row_h);
        }

        if last >= last_index {
            // Try to grow upward.
            while available > 0 && first > 0 {
                let row_h =
                    heights.get(first - 1 + h_offset).copied().unwrap_or(1) + btoi(self.border_row);
                if available < row_h {
                    break;
                }
                first -= 1;
                available = available.saturating_sub(row_h);
            }
        }

        if last >= last_index {
            return (first, usize::MAX, 0);
        }

        let overflow_h = 1 + heights
            .get(last + 1 + h_offset)
            .copied()
            .unwrap_or(0)
            .saturating_sub(heights.get(last + 1 + h_offset).copied().unwrap_or(0));
        (first, last, overflow_h)
    }

    fn compute_total_height(&self, heights: &[usize], has_headers: bool) -> usize {
        heights.iter().sum::<usize>().saturating_sub(1)
            + btoi(has_headers)
            + btoi(self.border_top)
            + btoi(self.border_bottom)
            + btoi(self.border_header)
            + self.data.rows() * btoi(self.border_row)
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn btoi(b: bool) -> usize {
    if b {
        1
    } else {
        0
    }
}

fn median(v: &[usize]) -> usize {
    if v.is_empty() {
        return 0;
    }
    let mut sorted = v.to_vec();
    sorted.sort_unstable();
    let n = sorted.len();
    if n.is_multiple_of(2) {
        (sorted[n / 2 - 1] + sorted[n / 2]) / 2
    } else {
        sorted[n / 2]
    }
}

fn detect_content_height(content: &str, width: usize) -> usize {
    if width == 0 {
        return 1;
    }
    let content = content.replace("\r\n", "\n");
    let mut h = 0;
    for line in content.split('\n') {
        let wrapped = wrap_str(line, width, "");
        h += wrapped.matches('\n').count() + 1;
    }
    h
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_table_builds() {
        let t = Table::new()
            .headers(vec!["Name", "Age"])
            .row(vec!["Kini", "4"])
            .row(vec!["Eli", "1"]);
        let s = t.render();
        assert!(s.contains("Name"));
        assert!(s.contains("Kini"));
        assert!(s.contains("Eli"));
    }

    #[test]
    fn table_no_headers() {
        let t = Table::new().row(vec!["A", "B"]).row(vec!["C", "D"]);
        let s = t.render();
        assert!(s.contains("A"));
        assert!(s.contains("D"));
    }

    #[test]
    fn empty_table_is_empty() {
        let t = Table::new();
        assert_eq!(t.render(), "");
    }

    #[test]
    fn table_borders_present() {
        let t = Table::new().headers(vec!["Col"]).row(vec!["Val"]);
        let s = t.render();
        // Normal border uses │ and ─ characters.
        assert!(s.contains('│') || s.contains('─'));
    }

    #[test]
    fn median_helper() {
        assert_eq!(median(&[1, 3, 2]), 2);
        assert_eq!(median(&[1, 2, 3, 4]), 2);
        assert_eq!(median(&[]), 0);
    }
}
