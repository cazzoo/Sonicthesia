//! Rectangle layout helpers for placing widgets in virtual px.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    #[allow(dead_code)] // used from batch 1+
    Start,
    Center,
    #[allow(dead_code)] // used from batch 1+
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px < self.right() && py >= self.y && py < self.bottom()
    }

    pub fn inset(&self, d: f32) -> Rect {
        self.inset_xy(d, d)
    }

    pub fn inset_xy(&self, dx: f32, dy: f32) -> Rect {
        Rect::new(
            self.x + dx,
            self.y + dy,
            (self.w - 2.0 * dx).max(0.0),
            (self.h - 2.0 * dy).max(0.0),
        )
    }

    pub fn split_top(&self, h: f32) -> (Rect, Rect) {
        let taken = h.clamp(0.0, self.h);
        (
            Rect::new(self.x, self.y, self.w, taken),
            Rect::new(self.x, self.y + taken, self.w, self.h - taken),
        )
    }

    #[allow(dead_code)] // used from batch 1+
    pub fn split_bottom(&self, h: f32) -> (Rect, Rect) {
        let taken = h.clamp(0.0, self.h);
        (
            Rect::new(self.x, self.bottom() - taken, self.w, taken),
            Rect::new(self.x, self.y, self.w, self.h - taken),
        )
    }

    #[allow(dead_code)] // used from batch 1+
    pub fn split_left(&self, w: f32) -> (Rect, Rect) {
        let taken = w.clamp(0.0, self.w);
        (
            Rect::new(self.x, self.y, taken, self.h),
            Rect::new(self.x + taken, self.y, self.w - taken, self.h),
        )
    }

    #[allow(dead_code)] // used from batch 1+
    pub fn split_right(&self, w: f32) -> (Rect, Rect) {
        let taken = w.clamp(0.0, self.w);
        (
            Rect::new(self.right() - taken, self.y, taken, self.h),
            Rect::new(self.x, self.y, self.w - taken, self.h),
        )
    }

    /// `n` equal rows stacked top to bottom with `gap` between them.
    #[allow(dead_code)] // used from batch 1+
    pub fn rows(&self, n: usize, gap: f32) -> Vec<Rect> {
        if n == 0 {
            return Vec::new();
        }
        let total = (self.h - (n - 1) as f32 * gap).max(0.0);
        let each = total / n as f32;
        (0..n)
            .map(|i| Rect::new(self.x, self.y + i as f32 * (each + gap), self.w, each))
            .collect()
    }

    /// Columns left to right, sharing the width left after gaps by weight.
    pub fn columns(&self, weights: &[f32], gap: f32) -> Vec<Rect> {
        if weights.is_empty() {
            return Vec::new();
        }
        let total = (self.w - (weights.len() - 1) as f32 * gap).max(0.0);
        let sum: f32 = weights.iter().sum();
        let mut x = self.x;
        weights
            .iter()
            .map(|&wt| {
                let w = if sum > 0.0 { total * wt / sum } else { 0.0 }.max(0.0);
                let rect = Rect::new(x, self.y, w, self.h);
                x += w + gap;
                rect
            })
            .collect()
    }

    /// `count` cells of `cols` columns, filled row by row.
    pub fn grid(
        &self,
        cols: usize,
        cell_h: f32,
        gap_x: f32,
        gap_y: f32,
        count: usize,
    ) -> Vec<Rect> {
        if cols == 0 {
            return Vec::new();
        }
        let cell_w = ((self.w - (cols - 1) as f32 * gap_x) / cols as f32).max(0.0);
        let cell_h = cell_h.max(0.0);
        (0..count)
            .map(|i| {
                let col = (i % cols) as f32;
                let row = (i / cols) as f32;
                Rect::new(
                    self.x + col * (cell_w + gap_x),
                    self.y + row * (cell_h + gap_y),
                    cell_w,
                    cell_h,
                )
            })
            .collect()
    }

    pub fn centered(&self, w: f32, h: f32) -> Rect {
        self.align(w, h, Align::Center, Align::Center)
    }

    pub fn align(&self, w: f32, h: f32, ax: Align, ay: Align) -> Rect {
        let w = w.max(0.0);
        let h = h.max(0.0);
        let x = match ax {
            Align::Start => self.x,
            Align::Center => self.x + (self.w - w) / 2.0,
            Align::End => self.right() - w,
        };
        let y = match ay {
            Align::Start => self.y,
            Align::Center => self.y + (self.h - h) / 2.0,
            Align::End => self.bottom() - h,
        };
        Rect::new(x, y, w, h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn columns_follow_weights() {
        let cols = Rect::new(0., 0., 1000., 100.).columns(&[1.1, 0.9, 1.0], 20.0);
        let xs: Vec<f32> = cols.iter().map(|r| r.x).collect();
        let ws: Vec<f32> = cols.iter().map(|r| r.w).collect();
        assert!(
            xs.iter().zip([0., 372., 680.]).all(|(a, b)| close(*a, b)),
            "{xs:?}"
        );
        assert!(
            ws.iter().zip([352., 288., 320.]).all(|(a, b)| close(*a, b)),
            "{ws:?}"
        );
    }

    #[test]
    fn rows_split_evenly() {
        let rows = Rect::new(0., 0., 100., 320.).rows(3, 10.0);
        let ys: Vec<f32> = rows.iter().map(|r| r.y).collect();
        assert!(rows.iter().all(|r| close(r.h, 100.) && close(r.w, 100.)));
        assert!(
            ys.iter().zip([0., 110., 220.]).all(|(a, b)| close(*a, b)),
            "{ys:?}"
        );
    }

    #[test]
    fn split_top_takes_from_top() {
        let (taken, rest) = Rect::new(0., 0., 100., 100.).split_top(30.);
        assert_eq!(taken, Rect::new(0., 0., 100., 30.));
        assert_eq!(rest, Rect::new(0., 30., 100., 70.));
    }

    #[test]
    fn split_left_and_right_partition_width() {
        let r = Rect::new(0., 0., 100., 50.);
        let (a, b) = r.split_left(30.);
        assert_eq!((a.w, b.w), (30., 70.));
        assert_eq!((a.x, b.x), (0., 30.));
        let (a, b) = r.split_right(30.);
        assert_eq!((a.w, b.w), (30., 70.));
        assert_eq!((a.x, b.x), (70., 0.));
    }

    #[test]
    fn split_bottom_partitions_height() {
        let (a, b) = Rect::new(0., 0., 100., 50.).split_bottom(20.);
        assert_eq!(a, Rect::new(0., 30., 100., 20.));
        assert_eq!(b, Rect::new(0., 0., 100., 30.));
    }

    #[test]
    fn contains_includes_edges_excludes_outside() {
        let r = Rect::new(10., 10., 20., 20.);
        // Near edges are inside, far edges are not (half-open).
        assert!(r.contains(10., 10.) && r.contains(20., 20.) && r.contains(29.9, 29.9));
        assert!(!r.contains(30., 20.) && !r.contains(20., 30.) && !r.contains(9.9, 20.));
    }

    #[test]
    fn centered_places_child_in_middle() {
        assert_eq!(
            Rect::new(0., 0., 100., 100.).centered(20., 10.),
            Rect::new(40., 45., 20., 10.)
        );
    }

    #[test]
    fn oversized_split_clamps() {
        let (taken, rest) = Rect::new(0., 0., 100., 100.).split_top(150.);
        assert!(close(taken.h, 100.) && close(rest.h, 0.));

        let r = Rect::new(0., 0., 100., 100.).inset(80.);
        assert!(close(r.w, 0.) && close(r.h, 0.));

        let cols = Rect::new(0., 0., 100., 100.).columns(&[1., 1.], 500.);
        assert!(cols.iter().all(|c| close(c.w, 0.)));
    }

    #[test]
    fn grid_wraps_rows() {
        let cells = Rect::new(0., 0., 400., 1000.).grid(2, 50., 20., 10., 3);
        assert_eq!(cells.len(), 3);
        let c = cells[2];
        assert!(close(c.x, 0.) && close(c.y, 60.) && close(c.w, 190.) && close(c.h, 50.));
    }

    #[test]
    fn align_end() {
        let a = Rect::new(0., 0., 100., 100.).align(20., 10., Align::End, Align::Center);
        assert!(close(a.x, 80.) && close(a.y, 45.) && close(a.w, 20.) && close(a.h, 10.));
    }
}
