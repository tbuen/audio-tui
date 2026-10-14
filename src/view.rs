use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style, Styled, Stylize};
use ratatui::symbols::{border, line};
use ratatui::text::{Line, Text};
use ratatui::widgets::{Block, LineGauge, List, Paragraph, Widget};
use throbber_widgets_tui::Throbber;

use backend::AudioState;

use crate::model::{Model, Pane, Playing, View, Volume};

pub fn view(model: &mut Model, frame: &mut Frame) {
    let layout = Layout::vertical([Constraint::Min(1), Constraint::Percentage(100)]);
    let [top_area, main_area] = layout.areas(frame.area());

    // top

    let title = format!("{} {}", env!("CARGO_PKG_NAME"), env!("VERSION")).bold();

    let volume = match model.volume() {
        Volume::None => "--dB ".bold(),
        Volume::ReadOnly(v) | Volume::ReadWrite(v) => format!("{v}dB ").bold(),
    };

    let con_state = if model.connected() {
        "\u{f0132}".green()
    } else {
        "\u{f012e}".red()
    };

    let layout = Layout::horizontal([
        Constraint::Min(1),
        Constraint::Percentage(100),
        Constraint::Min(u16::try_from(volume.width()).unwrap()),
        Constraint::Min(u16::try_from(title.width()).unwrap()),
        Constraint::Min(1),
    ])
    .horizontal_margin(1)
    .spacing(1);

    let [throb_area, gauge_area, volume_area, title_area, con_area] = layout.areas(top_area);

    if model.throbbing() {
        let throb = Throbber::default()
            .throbber_set(throbber_widgets_tui::BRAILLE_EIGHT_DOUBLE)
            .style(Style::default().bold());
        frame.render_stateful_widget(throb, throb_area, &mut model.throbber_state());
    }

    if let Some(p) = model.gauge() {
        let gauge = LineGauge::default()
            .filled_symbol(line::THICK_HORIZONTAL)
            .ratio(f64::from(p) / 100.0);
        frame.render_widget(gauge, gauge_area);
    }

    frame.render_widget(volume, volume_area);
    frame.render_widget(title, title_area);
    frame.render_widget(con_state, con_area);

    // main

    let layout = Layout::horizontal([
        Constraint::Min(60),
        Constraint::Percentage(100),
        Constraint::Min(60),
    ])
    .spacing(2);

    let [left, middle, right] = layout.areas(main_area);

    // left

    match model.active_pane() {
        Pane::Files => {
            render_list(model.fileview(), frame, left);
        }
        Pane::Tags => {
            render_list(model.tagview(), frame, left);
        }
    }

    // middle

    render_playing(model.playing(), frame, middle);

    // right

    /*let instructions = Line::from(vec![
        " Decrement ".into(),
        "<Left>".blue().bold(),
        " Increment ".into(),
        "<Right>".blue().bold(),
        " Quit ".into(),
        "<Q> ".blue().bold(),
    ]);*/
    let block = Block::bordered()
        //.title_bottom(instructions.centered())
        .border_set(border::THICK);

    let counter_text = Text::from(vec![Line::from(vec![
        //"Value: ".into(),
        //model.counter().to_string().yellow(),
    ])]);

    let paragraph = Paragraph::new(counter_text).centered().block(block);

    frame.render_widget(paragraph, right);

    //frame.render_widget(paragraph, frame.area());

    let engine = model.toast_engine();
    engine.set_area(main_area);
    engine.render(main_area, frame.buffer_mut());
}

fn render_list(view: &View, frame: &mut Frame, area: Rect) {
    let mut current = view.current().to_owned();
    if !current.is_empty() {
        current.insert(0, ' ');
        current.push(' ');
    }

    let items = view.content();

    let mut state = *view.list_state();

    let sel = match state.selected() {
        Some(idx) => idx + 1,
        None => 0,
    };

    let block = Block::bordered()
        .title(current.bold())
        .title_bottom(Line::from(format!(" {}/{} ", sel, items.len())).right_aligned())
        .border_set(border::THICK);

    let list = List::new(items)
        .style(Color::Black)
        .highlight_style(Modifier::REVERSED)
        .highlight_symbol("> ")
        .block(block);

    frame.render_stateful_widget(list, area, &mut state);
}

fn render_playing(playing: Option<&Playing>, frame: &mut Frame, area: Rect) {
    if let Some(p) = playing {
        let layout = Layout::vertical([
            Constraint::Percentage(100),
            Constraint::Min(2),
            Constraint::Min(1),
        ]);
        let [_, playing_area, gauge_area] = layout.areas(area);

        match &p.state {
            AudioState::Stop => {}
            x @ (AudioState::Play { file, pos } | AudioState::Pause { file, pos }) => {
                let pos_str = format!("{}:{:02}", pos / 60, pos % 60);
                let color = if matches!(x, AudioState::Pause { .. }) {
                    Color::DarkGray
                } else {
                    Color::Black
                };
                let (playing, gauge, remaining) = if let Some(tag) = &p.tag {
                    let ratio = if tag.duration == 0 {
                        0.0
                    } else {
                        f64::from(*pos) / f64::from(tag.duration)
                    };
                    let rem = tag.duration.saturating_sub(*pos);
                    let rem = format!(" -{}:{:02}", rem / 60, rem % 60);
                    (
                        Text::from(vec![
                            Line::from(tag.title.as_str()).set_style(color),
                            Line::from(format!("{} - {}", tag.artist, tag.album)).set_style(color),
                        ]),
                        LineGauge::default()
                            .filled_symbol(line::THICK_HORIZONTAL)
                            .set_style(color)
                            .ratio(ratio)
                            .label(pos_str),
                        rem.set_style(color),
                    )
                } else {
                    (
                        Text::from(Line::from(file.as_str())).set_style(color),
                        LineGauge::default()
                            .filled_symbol(line::THICK_HORIZONTAL)
                            .set_style(color)
                            .ratio(0.0)
                            .label(pos_str),
                        String::new().set_style(color),
                    )
                };
                let par = Paragraph::new(playing).centered();
                frame.render_widget(par, playing_area);
                let layout = Layout::horizontal([
                    Constraint::Percentage(100),
                    Constraint::Min(u16::try_from(remaining.width()).unwrap()),
                ]);
                let [gauge_area_gauge, gauge_area_remaining] = layout.areas(gauge_area);
                frame.render_widget(gauge, gauge_area_gauge);
                frame.render_widget(remaining, gauge_area_remaining);
            }
        }
    }
}
