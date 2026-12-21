//! The player panel: seek bar, transport controls, time and volume.

use cpui::{Font, Rect, Sizing, Style, Ui};

use crate::{
    app::App,
    components::{Lucide, lucide, time_label},
    theme::{PLAYER_CONTROLS_HEIGHT, PLAYER_HEIGHT},
    types::PlayMode,
};

impl App {
    pub fn player_panel(&mut self, ui: &mut Ui<'_>) {
        let p = self.palette(ui);
        ui.container(
            Style::column()
                .w_fill()
                .h(PLAYER_HEIGHT)
                .min_h(PLAYER_HEIGHT)
                .bg(p.page),
        )
        .children(|ui| {
            self.seek_row(ui);
            ui.row().w_fill().h(PLAYER_CONTROLS_HEIGHT).children(|ui| {
                self.player_song_info(ui);
                self.player_repeat(ui);
                self.player_previous(ui);
                self.player_play_pause(ui);
                self.player_next(ui);
                self.player_shuffle(ui);
                self.player_time(ui);
                self.player_volume(ui);
            });
        });
    }

    fn seek_row(&mut self, ui: &mut Ui<'_>) {
        let p = self.palette(ui);
        let position = self.position();
        let duration = self.duration();
        let preview = self.seek_preview;
        ui.container(Style::default().mx(10).h(4).w_fill().bg(p.track))
            .children(|ui| {
                let response = ui
                    .container(Style::default().absolute().inset_y(-8).w_fill())
                    .children(|ui| {
                        ui.canvas(Sizing::FILL, 20)
                            .track_pointer()
                            .aria_role(cpui::accesskit::Role::Slider)
                            .aria_label(self.t("Playback progress"))
                            .paint(|painter| {
                                let (width, height) = painter.size();
                                let center = height / 2.0;
                                let progress = if duration > 0.0 {
                                    (position / duration).clamp(0.0, 1.0)
                                } else {
                                    0.0
                                };
                                painter.rect(Rect::new(0.0, center - 2.0, width, 4.0), p.track);
                                if progress > 0.0 {
                                    painter.rect(
                                        Rect::new(0.0, center - 1.5, width * progress, 3.0),
                                        p.primary,
                                    );
                                }
                                let x = (progress * width).clamp(10.0, (width - 10.0).max(10.0));
                                painter.rounded(
                                    Rect::new(x - 10.0, center - 10.0, 20.0, 20.0),
                                    10.0,
                                    p.track_thumb_border,
                                );
                                painter.rounded(
                                    Rect::new(x - 7.0, center - 7.0, 14.0, 14.0),
                                    7.0,
                                    p.primary,
                                );
                                if let Some(preview) = preview {
                                    let label = time_label(preview);
                                    let box_width = 48.0;
                                    let left = (x - box_width / 2.0)
                                        .clamp(0.0, (width - box_width).max(0.0));
                                    painter.rounded(
                                        Rect::new(left, center - 36.0, box_width, 20.0),
                                        6.0,
                                        p.popover,
                                    );
                                    let text_width = painter.measure(Font::ui(12.0), &label);
                                    painter.text(
                                        Font::ui(12.0),
                                        (
                                            left + (box_width - text_width) / 2.0,
                                            center - 36.0 + 4.0,
                                        ),
                                        &label,
                                        p.popover_foreground,
                                    );
                                }
                            })
                    });
                let pointer = ui.pointer();
                if response.pressed()
                    && let Some((x, _)) = pointer
                {
                    let rect = response.rect();
                    let fraction = ((x - rect.x) / rect.w.max(1.0)).clamp(0.0, 1.0);
                    self.seek_preview = Some(fraction * duration);
                }
                if response.released()
                    && let Some(target) = self.seek_preview.take()
                {
                    self.seek_to(target);
                }
            });
    }

    fn player_song_info(&mut self, ui: &mut Ui<'_>) {
        let p = self.palette(ui);
        let title = match &self.current {
            Some(song) => format!("{} - {}", song.song_name, song.singer),
            None => self.t("No song selected").to_owned(),
        };
        let art = self.art.clone();
        let response = ui
            .row()
            .w(Sizing::Percent(0.35))
            .h_fill()
            .gap(3)
            .children_with_response(|ui| {
                ui.row()
                    .w(Sizing::Percent(0.2))
                    .h_fill()
                    .justify_center()
                    .children(|ui| {
                        ui.container(
                            Style::default()
                                .size(40, 40)
                                // The seek track starts 10 px in; keep the cover on or
                                // right of that edge instead of hanging past it.
                                .ml(6)
                                .rounded(4)
                                .overflow_hidden(),
                        )
                        .children(|ui| {
                            if let Some(art) = &art {
                                ui.image(art).size(40, 40);
                            }
                        });
                    });
                ui.row()
                    .w(Sizing::Percent(0.8))
                    .h_fill()
                    .justify_center()
                    .children(|ui| {
                        ui.text(title.clone())
                            .text_size(14.0)
                            .text_color(p.foreground)
                            .w_fill()
                            .truncate()
                            .text_align(cpui::Align::Center);
                    });
            })
            .1;
        if response.double_clicked() {
            self.navigate_to_page(crate::types::Page::Lyrics);
        }
    }

    fn player_repeat(&mut self, ui: &mut Ui<'_>) {
        let p = self.palette(ui);
        let selected = self.mode != PlayMode::Random;
        ui.row()
            .w(Sizing::Percent(0.06))
            .justify_center()
            .children(|ui| {
                let response = ui
                    .row()
                    .size(20, 20)
                    .justify_center()
                    .items_center()
                    .children_with_response(|ui| {
                        lucide(
                            ui,
                            if self.mode == PlayMode::Recursive {
                                Lucide::Repeat2
                            } else {
                                Lucide::Repeat
                            },
                            18.0,
                            if selected {
                                p.primary
                            } else {
                                p.text_secondary
                            },
                        );
                    })
                    .1;
                if response.clicked() {
                    self.mode = if self.mode == PlayMode::InOrder {
                        PlayMode::Recursive
                    } else {
                        PlayMode::InOrder
                    };
                    self.touch_config();
                }
            });
    }

    fn player_previous(&mut self, ui: &mut Ui<'_>) {
        if self.transport_button(ui, "previous", Lucide::SkipBack, 8.0, false) {
            self.play_previous();
        }
    }

    fn player_play_pause(&mut self, ui: &mut Ui<'_>) {
        let icon = if self.paused() {
            Lucide::Play
        } else {
            Lucide::Pause
        };
        if self.transport_button(ui, "play", icon, 9.0, true) {
            self.toggle_play();
        }
    }

    fn player_next(&mut self, ui: &mut Ui<'_>) {
        if self.transport_button(ui, "next", Lucide::SkipForward, 8.0, false) {
            self.play_next();
        }
    }

    /// A 36 × 36 transport button in its 6% column; returns whether it was clicked.
    fn transport_button(
        &mut self,
        ui: &mut Ui<'_>,
        key: &'static str,
        icon: Lucide,
        radius: f32,
        lit: bool,
    ) -> bool {
        let p = self.palette(ui);
        let was_hovered = ui.local(("transport-hover", key), || false);
        let color = if lit || was_hovered {
            p.primary
        } else {
            p.text_secondary
        };
        ui.row()
            .w(Sizing::Percent(0.06))
            .justify_center()
            .children(|ui| {
                let response = ui
                    .row()
                    .size(36, 36)
                    .rounded(radius)
                    .justify_center()
                    .items_center()
                    .hover(|s| s.bg(p.hover))
                    .active(|s| s.bg(p.pressed))
                    .children_with_response(|ui| {
                        lucide(ui, icon, 18.0, color);
                    })
                    .1;
                ui.local_mut(
                    ("transport-hover", key),
                    || false,
                    |value| *value = response.hovered(),
                );
                response.clicked()
            })
    }

    fn player_shuffle(&mut self, ui: &mut Ui<'_>) {
        let p = self.palette(ui);
        let selected = self.mode == PlayMode::Random;
        ui.row()
            .w(Sizing::Percent(0.06))
            .justify_center()
            .children(|ui| {
                let response = ui
                    .row()
                    .size(20, 20)
                    .justify_center()
                    .items_center()
                    .children_with_response(|ui| {
                        lucide(
                            ui,
                            Lucide::Shuffle,
                            18.0,
                            if selected {
                                p.primary
                            } else {
                                p.text_secondary
                            },
                        );
                    })
                    .1;
                if response.clicked() {
                    self.mode = PlayMode::Random;
                    self.touch_config();
                }
            });
    }

    fn player_time(&mut self, ui: &mut Ui<'_>) {
        let p = self.palette(ui);
        let label = format!(
            "{} / {}",
            time_label(self.position()),
            time_label(self.duration())
        );
        let response = ui
            .row()
            .w(Sizing::Percent(0.25))
            .h_fill()
            .justify_center()
            .children_with_response(|ui| {
                ui.text(label)
                    .text_size(14.0)
                    .text_color(p.foreground)
                    .tabular_nums(true);
            })
            .1;
        if response.double_clicked() {
            self.navigate_to_page(crate::types::Page::Lyrics);
        }
    }

    fn player_volume(&mut self, ui: &mut Ui<'_>) {
        let p = self.palette(ui);
        let volume = self.volume;
        let mut next_volume = None;

        ui.row().w(Sizing::Percent(0.10)).h_fill().children(|ui| {
            let hovered = ui.local("volume-hover", || false);
            let dragging = ui.local("volume-dragging", || false);
            let mut next_dragging = dragging;
            // The whole 10% column is the hover area, as in the reference: the
            // slider sits beside the icon, and moving onto it must not hide it.
            let response = ui
                .row()
                .w_fill()
                .h_fill()
                .justify_center()
                .children_with_response(|ui| {
                    ui.row()
                        .size(30, 28)
                        .justify_center()
                        .items_center()
                        .children(|ui| {
                            lucide(
                                ui,
                                Lucide::Volume2,
                                20.0,
                                if hovered { p.primary } else { p.text_secondary },
                            );
                        });
                    // Drawn after the icon so the slider is on top of it and
                    // gets the pointer where they overlap.
                    if hovered || dragging {
                        let slider = ui
                            .container(Style::default().absolute().right(2).top(19).w(20).h(30))
                            .children(|ui| {
                                ui.canvas(20, 30)
                                    .track_pointer()
                                    .aria_role(cpui::accesskit::Role::Slider)
                                    .aria_label(self.t("Volume"))
                                    .paint(|painter| {
                                        let (_, height) = painter.size();
                                        // Keep the 10 px thumb inside the track at both ends;
                                        // centered on the edge it would be half clipped.
                                        let thumb_y =
                                            5.0 + (height - 10.0).max(0.0) * (1.0 - volume);
                                        painter.rounded(
                                            Rect::new(8.0, 0.0, 4.0, height),
                                            2.0,
                                            p.track,
                                        );
                                        painter.rounded(
                                            Rect::new(8.0, thumb_y, 4.0, height - thumb_y),
                                            2.0,
                                            p.primary,
                                        );
                                        painter.rounded(
                                            Rect::new(5.0, thumb_y - 5.0, 10.0, 10.0),
                                            5.0,
                                            p.page,
                                        );
                                        painter.rounded(
                                            Rect::new(5.5, thumb_y - 4.5, 9.0, 9.0),
                                            4.5,
                                            p.primary,
                                        );
                                    })
                            });
                        if slider.pressed()
                            && let Some((_, y)) = ui.pointer()
                        {
                            let rect = slider.rect();
                            let fraction = 1.0 - ((y - rect.y) / rect.h.max(1.0)).clamp(0.0, 1.0);
                            next_volume = Some(fraction);
                            next_dragging = true;
                        }
                        if slider.released() {
                            next_dragging = false;
                        }
                    }
                })
                .1;
            ui.local_mut(
                "volume-hover",
                || false,
                |value| *value = response.hovered() || dragging,
            );
            ui.local_mut("volume-dragging", || false, |value| *value = next_dragging);
        });

        if let Some(next) = next_volume {
            self.volume = next;
            if self.audio_enabled {
                crate::audio::set_volume(next);
            }
            self.touch_config();
        }
    }
}
