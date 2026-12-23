use crate::sky::Ledge;

#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub id: u64,
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
    pub is_fullscreen: bool,
}

pub fn is_taken(front_to_back: &[Frame], width: i32, height: i32) -> bool {
    let covers = |frame: &&Frame| frame.left <= 0 && frame.top <= 0 && frame.right >= width && frame.bottom >= height;
    front_to_back.iter().find(covers).is_some_and(|frame| frame.is_fullscreen)
}

const NARROWEST: i32 = 60;

pub fn find(front_to_back: &[Frame], width: i32, floor: i32, highest: i32) -> Vec<Ledge> {
    let mut ledges = Vec::new();
    for (index, frame) in front_to_back.iter().enumerate() {
        let is_reachable = frame.top > highest && frame.top < floor - 20 && frame.right - frame.left > NARROWEST;
        if !is_reachable {
            continue;
        }
        let mut open = vec![(frame.left.max(0), frame.right.min(width))];
        for cover in &front_to_back[..index] {
            if cover.top <= frame.top && cover.bottom > frame.top {
                open = open.into_iter().flat_map(|span| cut(span, cover.left, cover.right)).collect();
            }
        }
        open.retain(|(left, right)| right - left > 8);
        if !open.is_empty() {
            ledges.push(Ledge { id: frame.id, left: frame.left, right: frame.right, top: frame.top, open });
        }
    }
    ledges
}

fn cut((left, right): (i32, i32), from: i32, to: i32) -> impl Iterator<Item = (i32, i32)> {
    let before = (left, right.min(from));
    let after = (left.max(to), right);
    let is_apart = to <= left || from >= right;
    let pieces = if is_apart { [(left, right), (0, 0)] } else { [before, after] };
    pieces.into_iter().filter(|(left, right)| left < right)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(id: u64, left: i32, top: i32, right: i32, bottom: i32) -> Frame {
        Frame { id, left, top, right, bottom, is_fullscreen: false }
    }

    #[test]
    fn a_window_in_front_hides_part_of_the_edge_behind_it() {
        let frames = [frame(1, 300, 100, 500, 400), frame(2, 100, 200, 900, 700)];
        let ledges = find(&frames, 1000, 800, 50);
        assert_eq!(ledges[0].open, vec![(300, 500)]);
        assert_eq!(ledges[1].open, vec![(100, 300), (500, 900)]);
    }

    #[test]
    fn hidden_maximised_and_offscreen_edges_are_left_out() {
        let frames = [
            frame(1, 0, 0, 1000, 800),
            frame(2, 100, 200, 400, 500),
            frame(3, 100, 900, 400, 1200),
            frame(4, 1200, 300, 1900, 600),
        ];
        assert!(find(&frames, 1000, 800, 50).is_empty());
    }

    #[test]
    fn a_fullscreen_app_takes_the_screen_until_something_covers_it() {
        let film = Frame { is_fullscreen: true, ..frame(1, 0, 0, 1000, 800) };
        let (note, maximised) = (frame(2, 100, 100, 500, 500), frame(3, 0, 0, 1000, 790));
        assert!(is_taken(&[note, film], 1000, 780));
        assert!(!is_taken(&[maximised, film], 1000, 780));
        assert!(!is_taken(&[Frame { left: 1000, right: 2000, ..film }], 1000, 780));
    }

    #[test]
    fn edges_are_kept_inside_the_screen() {
        let ledges = find(&[frame(1, -200, 300, 1500, 600)], 1000, 800, 50);
        assert_eq!(ledges[0].open, vec![(0, 1000)]);
        assert_eq!(ledges[0].left, -200);
    }
}
