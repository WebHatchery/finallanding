//! Browse events by subject or step through the colony's daily accounts.
use crate::colony::chronicle::Category;
use crate::data::game_data;
use crate::state::play::PlayState;
use crate::ui::actions::UiAction;
use crate::ui::context::*;
use crate::ui::theme::*;
use macroquad::prelude::*;

fn subjects(ui: &mut Ui, play: &PlayState, content: Rect) {
    let data = game_data();
    let mut y = content.y;
    for category in std::iter::once(None).chain(Category::ALL.into_iter().map(Some)) {
        let rect = Rect::new(content.x, y, 312.0, 52.0);
        let name = data.label(category.map_or("all", |c| c.label_key()));
        let selected = play.panel_index == 0 && play.chronicle_filter == category;
        if ui.button(
            rect,
            name,
            if selected {
                Tone::Selected
            } else {
                Tone::Normal
            },
            true,
        ) {
            ui.act(UiAction::PanelIndex(0));
            ui.act(UiAction::ChronicleFilter(category));
        }
        y += 62.0;
    }
    super::choice(
        ui,
        Rect::new(content.x, y + 18.0, 312.0, 54.0),
        data.label("daily_reports"),
        play.panel_index == 1,
        UiAction::PanelIndex(1),
    );
}

fn navigation(ui: &mut Ui, area: Rect, index: usize, count: usize) {
    if count < 2 {
        return;
    }
    let data = game_data();
    let y = area.bottom() - 52.0;
    ui.action_button(
        Rect::new(area.x, y, 156.0, 50.0),
        data.label("newer"),
        Tone::Normal,
        index > 0,
        UiAction::Scroll(-1.0),
    );
    ui.action_button(
        Rect::new(area.x + 168.0, y, 156.0, 50.0),
        data.label("older"),
        Tone::Normal,
        index + 1 < count,
        UiAction::Scroll(1.0),
    );
    label(
        &format!("{} / {}", index + 1, count),
        area.x + 352.0,
        y + 13.0,
        TEXT_BODY,
        TEXT_DIM,
    );
}

fn report(ui: &mut Ui, play: &PlayState, area: Rect) {
    let data = game_data();
    let reports = &play.sim.colony.chronicle.reports;
    let offset = (play.scroll as usize).min(reports.len().saturating_sub(1));
    let Some(report) = reports.iter().rev().nth(offset) else {
        label(
            data.label("nothing_recorded"),
            area.x,
            area.y,
            TEXT_BODY,
            TEXT_DIM,
        );
        return;
    };
    let title = format!(
        "{} {}   ·   {} {}   ·   {} {:.0}",
        data.label("day"),
        report.day,
        report.population,
        data.label("people_short"),
        data.label("mood"),
        report.mood
    );
    label(&title, area.x, area.y, TEXT_LARGE, ACCENT);
    let mut y = area.y + 66.0;
    for line in &report.lines {
        y += paragraph(line, area.x, y, area.w, TEXT_BODY, TEXT) + 18.0;
    }
    navigation(ui, area, offset, reports.len());
    let rect = Rect::new(area.right() - 286.0, area.bottom() - 52.0, 286.0, 50.0);
    if ui.button(rect, data.label("show_day"), Tone::Normal, true) {
        ui.act(UiAction::PanelIndex(0));
        ui.act(UiAction::ChronicleFilter(None));
        ui.act(UiAction::ChronicleDay(Some(report.day)));
    }
}

fn entries(ui: &mut Ui, play: &PlayState, area: Rect) {
    const PAGE: usize = 7;
    let data = game_data();
    let all: Vec<_> = play
        .sim
        .colony
        .chronicle
        .entries
        .iter()
        .rev()
        .filter(|e| play.chronicle_filter.is_none_or(|c| c == e.category))
        .filter(|e| play.chronicle_day.is_none_or(|d| d == e.day))
        .collect();
    let pages = all.len().div_ceil(PAGE);
    let index = (play.scroll as usize).min(pages.saturating_sub(1));
    let mut y = area.y;
    if let Some(day) = play.chronicle_day {
        label(
            &format!("{} {}", data.label("day"), day),
            area.x,
            y + 9.0,
            TEXT_LARGE,
            ACCENT,
        );
        ui.action_button(
            Rect::new(area.right() - 160.0, y, 160.0, 46.0),
            data.label("all_days"),
            Tone::Normal,
            true,
            UiAction::ChronicleDay(None),
        );
        y += 62.0;
    }
    for entry in all.into_iter().skip(index * PAGE).take(PAGE) {
        let stamp = format!("{} {}   {:02}:00", data.label("day"), entry.day, entry.hour);
        label(&stamp, area.x, y, TEXT_BODY, TEXT);
        label(
            data.label(entry.category.label_key()),
            area.x,
            y + 27.0,
            TEXT_SMALL,
            category_color(entry.category),
        );
        let height = paragraph(
            &entry.text,
            area.x + 200.0,
            y,
            area.w - 200.0,
            TEXT_BODY,
            if entry.importance > 0 { TEXT } else { TEXT_DIM },
        );
        y += height.max(46.0) + 22.0;
    }
    if pages == 0 {
        label(
            data.label("nothing_recorded"),
            area.x,
            y,
            TEXT_BODY,
            TEXT_DIM,
        );
    }
    navigation(ui, area, index, pages);
}

pub fn draw(ui: &mut Ui, play: &PlayState, content: Rect) {
    subjects(ui, play, content);
    let area = super::inset(Rect::new(
        content.x + 342.0,
        content.y,
        content.w - 342.0,
        content.h,
    ));
    if play.panel_index == 1 {
        report(ui, play, area);
    } else {
        entries(ui, play, area);
    }
}
