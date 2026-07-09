use iced::widget::{
    button, column, container, operation, progress_bar, radio, row, scrollable, slider, space,
    text, toggler,
};
use iced::{Alignment, Border, Color, Element, Fill, Task, Theme};

pub fn main() -> iced::Result {
    iced::application(
        ScrollableDemo::default,
        ScrollableDemo::update,
        ScrollableDemo::view,
    )
    .theme(ScrollableDemo::theme)
    .run()
}

struct ScrollableDemo {
    scrollable_direction: Direction,
    scrollbar_width: u32,
    scrollbar_margin: u32,
    scroller_width: u32,
    current_scroll_offset: scrollable::RelativeOffset,
    placement_vertical: scrollable::Placement,
    placement_horizontal: scrollable::Placement,
    anchor: scrollable::Anchor,
    embedded: bool,
}

#[derive(Debug, Clone, Eq, PartialEq, Copy)]
enum Direction {
    Vertical,
    Horizontal,
    Multi,
}

#[derive(Debug, Clone)]
enum Message {
    SwitchDirection(Direction),
    PlacementVerticalChanged(scrollable::Placement),
    PlacementHorizontalChanged(scrollable::Placement),
    AlignmentChanged(scrollable::Anchor),
    ScrollbarWidthChanged(u32),
    ScrollbarMarginChanged(u32),
    ScrollerWidthChanged(u32),
    ScrollToBeginning,
    ScrollToEnd,
    Scrolled(scrollable::Viewport),
    EmbeddedSet(bool),
}

impl ScrollableDemo {
    fn new() -> Self {
        ScrollableDemo {
            scrollable_direction: Direction::Vertical,
            scrollbar_width: 10,
            scrollbar_margin: 0,
            scroller_width: 10,
            current_scroll_offset: scrollable::RelativeOffset::START,
            placement_vertical: scrollable::Placement::End,
            placement_horizontal: scrollable::Placement::End,
            anchor: scrollable::Anchor::Start,
            embedded: true,
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SwitchDirection(direction) => {
                self.current_scroll_offset = scrollable::RelativeOffset::START;
                self.scrollable_direction = direction;

                operation::snap_to(SCROLLABLE, self.current_scroll_offset)
            }
            Message::PlacementVerticalChanged(placement) => {
                self.placement_vertical = placement;

                Task::none()
            }
            Message::PlacementHorizontalChanged(placement) => {
                self.placement_horizontal = placement;

                Task::none()
            }
            Message::AlignmentChanged(alignment) => {
                self.current_scroll_offset = scrollable::RelativeOffset::START;
                self.anchor = alignment;

                operation::snap_to(SCROLLABLE, self.current_scroll_offset)
            }
            Message::ScrollbarWidthChanged(width) => {
                self.scrollbar_width = width;

                Task::none()
            }
            Message::ScrollbarMarginChanged(margin) => {
                self.scrollbar_margin = margin;

                Task::none()
            }
            Message::ScrollerWidthChanged(width) => {
                self.scroller_width = width;

                Task::none()
            }
            Message::ScrollToBeginning => {
                self.current_scroll_offset = scrollable::RelativeOffset::START;

                operation::snap_to(SCROLLABLE, self.current_scroll_offset)
            }
            Message::ScrollToEnd => {
                self.current_scroll_offset = scrollable::RelativeOffset::END;

                operation::snap_to(SCROLLABLE, self.current_scroll_offset)
            }
            Message::Scrolled(viewport) => {
                self.current_scroll_offset = viewport.relative_offset();

                Task::none()
            }
            Message::EmbeddedSet(state) => {
                self.embedded = state;

                Task::none()
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let scrollbar_width_slider =
            slider(0..=15, self.scrollbar_width, Message::ScrollbarWidthChanged);
        let scrollbar_margin_slider = slider(
            0..=15,
            self.scrollbar_margin,
            Message::ScrollbarMarginChanged,
        );
        let scroller_width_slider =
            slider(0..=15, self.scroller_width, Message::ScrollerWidthChanged);

        let scroll_slider_controls = column![
            text("Scrollbar width:"),
            scrollbar_width_slider,
            text("Scrollbar margin:"),
            scrollbar_margin_slider,
            text("Scroller width:"),
            scroller_width_slider,
        ]
        .spacing(10);

        let scroll_orientation_controls = column![
            text("Scrollbar direction:"),
            radio(
                "Vertical",
                Direction::Vertical,
                Some(self.scrollable_direction),
                Message::SwitchDirection,
            ),
            radio(
                "Horizontal",
                Direction::Horizontal,
                Some(self.scrollable_direction),
                Message::SwitchDirection,
            ),
            radio(
                "Both!",
                Direction::Multi,
                Some(self.scrollable_direction),
                Message::SwitchDirection,
            ),
        ]
        .spacing(10);

        let scroll_placement_controls = column![
            text("Scrollbar placement:"),
            radio(
                "Vertical start",
                scrollable::Placement::Start,
                Some(self.placement_vertical),
                Message::PlacementVerticalChanged,
            ),
            radio(
                "Vertical End",
                scrollable::Placement::End,
                Some(self.placement_vertical),
                Message::PlacementVerticalChanged,
            ),
            radio(
                "Horizontal start",
                scrollable::Placement::Start,
                Some(self.placement_horizontal),
                Message::PlacementHorizontalChanged,
            ),
            radio(
                "Horizontal End",
                scrollable::Placement::End,
                Some(self.placement_horizontal),
                Message::PlacementHorizontalChanged,
            )
        ]
        .spacing(10);

        let scroll_alignment_controls = column![
            text("Scrollable alignment:"),
            radio(
                "Start",
                scrollable::Anchor::Start,
                Some(self.anchor),
                Message::AlignmentChanged,
            ),
            radio(
                "End",
                scrollable::Anchor::End,
                Some(self.anchor),
                Message::AlignmentChanged,
            ),
            text("Embedded scrollbar:"),
            toggler(self.embedded)
                .label("On")
                .on_toggle(Message::EmbeddedSet),
        ]
        .spacing(10);

        let scroll_controls = row![
            scroll_slider_controls,
            scroll_orientation_controls,
            scroll_placement_controls,
            scroll_alignment_controls
        ]
        .spacing(20);

        let scroll_to_end_button = || {
            button("Scroll to end")
                .padding(10)
                .on_press(Message::ScrollToEnd)
        };

        let scroll_to_beginning_button = || {
            button("Scroll to beginning")
                .padding(10)
                .on_press(Message::ScrollToBeginning)
        };

        let scrollable_content: Element<Message> = Element::from(match self.scrollable_direction {
            Direction::Vertical => {
                let mut scrollbar = scrollable::Scrollbar::new()
                    .width(self.scrollbar_width)
                    .margin(self.scrollbar_margin)
                    .scroller_width(self.scroller_width)
                    .placement(self.placement_vertical)
                    .anchor(self.anchor);
                if self.embedded {
                    scrollbar = scrollbar.spacing(0.0);
                }

                scrollable(
                    column![
                        scroll_to_end_button(),
                        text("Beginning!"),
                        space().height(1200),
                        text("Middle!"),
                        space().height(1200),
                        text("End!"),
                        scroll_to_beginning_button(),
                    ]
                    .align_x(Alignment::Center)
                    .spacing(40),
                )
                .direction(scrollable::Direction::Vertical(scrollbar))
                .width(Fill)
                .height(Fill)
                .id(SCROLLABLE)
                .on_scroll(Message::Scrolled)
                .auto_scroll(true)
            }
            Direction::Horizontal => {
                let mut scrollbar = scrollable::Scrollbar::new()
                    .width(self.scrollbar_width)
                    .margin(self.scrollbar_margin)
                    .scroller_width(self.scroller_width)
                    .placement(self.placement_horizontal)
                    .anchor(self.anchor);
                if self.embedded {
                    scrollbar = scrollbar.spacing(0.0);
                }

                scrollable(
                    row![
                        scroll_to_end_button(),
                        text("Beginning!"),
                        space().width(1200),
                        text("Middle!"),
                        space().width(1200),
                        text("End!"),
                        scroll_to_beginning_button(),
                    ]
                    .height(450)
                    .align_y(Alignment::Center)
                    .spacing(40),
                )
                .direction(scrollable::Direction::Horizontal(scrollbar))
                .width(Fill)
                .height(Fill)
                .id(SCROLLABLE)
                .on_scroll(Message::Scrolled)
                .auto_scroll(true)
            }
            Direction::Multi => scrollable(
                //horizontal content
                row![
                    column![
                        row![text("Let's do some scrolling!")]
                            .align_y(Alignment::Center)
                            .spacing(40),
                        space().height(1200),
                        row![scroll_to_end_button(), text("Horizontal - Beginning!")]
                            .align_y(Alignment::Center)
                            .spacing(40),
                    ],
                    space().width(1200),
                    //vertical content
                    column![
                        scroll_to_end_button(),
                        text("Vertical - Beginning!"),
                        space().height(1000),
                        text("Vertical - Middle!"),
                        space().height(1200),
                        text("Vertical - End!"),
                        scroll_to_beginning_button(),
                    ]
                    .align_x(Alignment::Center)
                    .spacing(40),
                    space().width(1200),
                    column![
                        space().height(1200),
                        row![text("Horizontal - End!"), scroll_to_beginning_button()]
                            .align_y(Alignment::Center)
                            .spacing(40),
                    ],
                ]
                .spacing(40),
            )
            .direction({
                let mut scrollbar_v = scrollable::Scrollbar::new()
                    .width(self.scrollbar_width)
                    .margin(self.scrollbar_margin)
                    .scroller_width(self.scroller_width)
                    .placement(self.placement_vertical)
                    .anchor(self.anchor);
                let mut scrollbar_h = scrollable::Scrollbar::new()
                    .width(self.scrollbar_width)
                    .margin(self.scrollbar_margin)
                    .scroller_width(self.scroller_width)
                    .placement(self.placement_horizontal)
                    .anchor(self.anchor);

                if self.embedded {
                    scrollbar_v = scrollbar_v.spacing(0.0);
                    scrollbar_h = scrollbar_h.spacing(0.0);
                }

                scrollable::Direction::Both {
                    horizontal: scrollbar_h,
                    vertical: scrollbar_v,
                }
            })
            .width(Fill)
            .height(Fill)
            .id(SCROLLABLE)
            .on_scroll(Message::Scrolled)
            .auto_scroll(true),
        });

        let progress_bars: Element<Message> = match self.scrollable_direction {
            Direction::Vertical => progress_bar(0.0..=1.0, self.current_scroll_offset.y).into(),
            Direction::Horizontal => progress_bar(0.0..=1.0, self.current_scroll_offset.x)
                .style(progress_bar_custom_style)
                .into(),
            Direction::Multi => column![
                progress_bar(0.0..=1.0, self.current_scroll_offset.y),
                progress_bar(0.0..=1.0, self.current_scroll_offset.x)
                    .style(progress_bar_custom_style)
            ]
            .spacing(10)
            .into(),
        };

        let content: Element<Message> = column![scroll_controls, scrollable_content, progress_bars]
            .align_x(Alignment::Center)
            .spacing(10)
            .into();

        container(content).padding(20).into()
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }
}

impl Default for ScrollableDemo {
    fn default() -> Self {
        Self::new()
    }
}

fn progress_bar_custom_style(theme: &Theme) -> progress_bar::Style {
    progress_bar::Style {
        background: theme.palette().background.strong.color.into(),
        bar: Color::from_rgb8(250, 85, 134).into(),
        border: Border::default(),
    }
}

const SCROLLABLE: &str = "scrollable";
