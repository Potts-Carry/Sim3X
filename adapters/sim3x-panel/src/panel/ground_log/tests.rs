use super::*;

const NEITHER: GroundView = GroundView::Covered {
    lacks_heights: true,
    lacks_picture: true,
};
const NO_HEIGHTS: GroundView = GroundView::Covered {
    lacks_heights: true,
    lacks_picture: false,
};
const NO_PICTURE: GroundView = GroundView::Covered {
    lacks_heights: false,
    lacks_picture: true,
};

/// What is told of these views, each seen ten times a second for so many tenths, and when.
fn told(views: &[(GroundView, u32)]) -> Vec<(u32, News)> {
    let mut log = GroundLog::default();
    let each = views
        .iter()
        .flat_map(|(view, tenths)| (0..*tenths).map(move |_| *view));
    (0_u32..)
        .zip(each)
        .filter_map(|(at, view)| Some((at, log.news(view, Duration::from_millis(100) * at)?)))
        .collect()
}

#[test]
fn each_reason_is_told_once_and_then_that_the_view_is_back() {
    let told = told(&[
        (GroundView::Shown, 10),
        (NEITHER, 40),
        (NO_PICTURE, 100),
        (GroundView::Shown, 50),
        (NO_HEIGHTS, 30),
    ]);
    let whys: Vec<_> = [NEITHER, NO_PICTURE, NO_HEIGHTS]
        .map(|view| reason(view).unwrap())
        .into();
    assert_eq!(
        told,
        [
            (30, News::Covered(whys[0])),
            (70, News::Covered(whys[1])),
            (150, News::Back(Duration::from_secs(14))),
            (220, News::Covered(whys[2])),
        ]
    );
    assert!(whys[0] != whys[1] && whys[1] != whys[2] && whys[0] != whys[2]);
}

#[test]
fn a_moment_without_the_view_is_no_news() {
    let flicker = [(NO_PICTURE, 15), (GroundView::Shown, 1)].repeat(20);
    assert_eq!(told(&flicker), []);
    let between = [(NO_PICTURE, 5), (NO_HEIGHTS, 5)].repeat(20);
    assert_eq!(told(&between), []);
}

#[test]
fn a_page_without_the_view_ends_the_talk_of_it() {
    let told = told(&[
        (NO_PICTURE, 30),
        (GroundView::NotAsked, 30),
        (GroundView::Shown, 30),
    ]);
    assert_eq!(told.len(), 1, "{told:?}");
}
