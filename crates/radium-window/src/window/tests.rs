use super::{Place, Window};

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
    window.place(30, Place::Middle);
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
    window.place(9, Place::Middle);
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
    window.place(20, Place::Middle);
    assert_eq!(window.nearest(3), 15);
    assert_eq!(window.nearest(17), 17);
    assert_eq!(window.nearest(40), 24);
}

#[test]
fn keeps_the_top_on_resize() {
    let mut window = Window::new(10);
    window.place(20, Place::Middle);
    window.resize(4);
    assert_eq!((window.top(), window.rows()), (15, 4));
    window.resize(0);
    assert_eq!(window.rows(), 1);
}

#[test]
fn puts_a_line_at_the_middle_the_top_or_the_bottom() {
    let mut window = Window::new(10);
    window.place(30, Place::Middle);
    assert_eq!(window.top(), 25);
    window.place(30, Place::Top);
    assert_eq!(window.top(), 30);
    window.place(30, Place::Bottom);
    assert_eq!(window.top(), 21);
    window.place(3, Place::Bottom);
    assert_eq!(window.top(), 0);
    assert_eq!(Place::Middle.next(), Place::Top);
    assert_eq!(Place::Top.next(), Place::Bottom);
    assert_eq!(Place::Bottom.next(), Place::Middle);
}

#[test]
fn scrolls_by_wheel_lines_inside_the_text() {
    let mut window = Window::new(10);
    window.scroll_lines_forward(3, 30);
    assert_eq!(window.top(), 3);
    window.scroll_lines_forward(50, 30);
    assert_eq!(window.top(), 20);
    window.scroll_lines_backward(3);
    assert_eq!(window.top(), 17);
    window.scroll_lines_backward(50);
    assert_eq!(window.top(), 0);
    window.scroll_lines_forward(3, 5);
    assert_eq!(window.top(), 0);
}
