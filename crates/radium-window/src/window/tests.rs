use super::Window;

#[test]
fn starts_at_the_top_with_one_row_or_more() {
    let window = Window::new(0);
    assert_eq!(window.top(), 0);
    assert_eq!(window.rows(), 1);
    assert_eq!(Window::new(20).rows(), 20);
}

#[test]
fn recenters_when_the_line_leaves_the_window() {
    let mut window = Window::new(10);
    window.follow(9);
    assert_eq!(window.top(), 0);
    window.follow(10);
    assert_eq!(window.top(), 5);
    window.follow(6);
    assert_eq!(window.top(), 5);
    window.follow(2);
    assert_eq!(window.top(), 0);
    window.recenter(30);
    assert_eq!(window.top(), 25);
}

#[test]
fn scrolls_by_a_screen_less_two_lines() {
    let mut window = Window::new(10);
    assert!(window.scroll_forward(30));
    assert_eq!(window.top(), 8);
    assert!(window.scroll_forward(30));
    assert_eq!(window.top(), 16);
    assert!(window.scroll_forward(30));
    assert_eq!(window.top(), 24);
    assert!(!window.scroll_forward(30));
    assert!(window.scroll_backward());
    assert_eq!(window.top(), 16);
    window.recenter(9);
    assert!(window.scroll_backward());
    assert_eq!(window.top(), 0);
    assert!(!window.scroll_backward());
}

#[test]
fn scrolls_one_line_in_a_small_window() {
    let mut window = Window::new(2);
    assert!(window.scroll_forward(5));
    assert_eq!(window.top(), 1);
    assert!(!window.scroll_forward(1));
}

#[test]
fn keeps_a_line_inside_the_window() {
    let mut window = Window::new(10);
    window.recenter(20);
    assert_eq!(window.nearest(3), 15);
    assert_eq!(window.nearest(17), 17);
    assert_eq!(window.nearest(40), 24);
}

#[test]
fn keeps_the_top_on_resize() {
    let mut window = Window::new(10);
    window.recenter(20);
    window.resize(4);
    assert_eq!((window.top(), window.rows()), (15, 4));
    window.resize(0);
    assert_eq!(window.rows(), 1);
}
