use glam::{IVec2, ivec2};

pub fn manhattan_circle(radius: i32) -> impl Iterator<Item = IVec2> {
    assert!(radius >= 0);
    (-radius..=radius)
        .into_iter()
        .flat_map(move |x| {
            let max_y = radius - x.abs();
            if max_y == 0 {
                [Some(ivec2(x, 0)), None]
            } else {
                [Some(ivec2(x, max_y)), Some(ivec2(x, -max_y))]
            }
        })
        .flatten()
}

pub fn manhattan_disk(radius: i32) -> impl Iterator<Item = IVec2> {
    assert!(radius >= 0);
    (-radius..=radius).into_iter().flat_map(move |x| {
        let max_y = radius - x.abs();
        (-max_y..=max_y).into_iter().map(move |y| ivec2(x, y))
    })
}

pub fn manhattan_circle_at(center: IVec2, radius: i32) -> impl Iterator<Item = IVec2> {
    manhattan_circle(radius).map(move |p| center + p)
}
