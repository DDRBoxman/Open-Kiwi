//! The Kiwi panel: what the Kiwi reports about itself, and sound.

use gpui::{Context, Div, IntoElement, div, prelude::*, px, rgb};

use super::io::{button, checkbox, heading, note};
use super::{BORDER, KiwiApp, MUTED, PANEL};

const VOLUME_STEP: i16 = 10;

#[derive(Default)]
pub struct KiwiPanel {
    pub show: bool,
}

impl KiwiApp {
    pub(super) fn toggle_kiwi(&mut self, cx: &mut Context<Self>) {
        self.kiwi.show = !self.kiwi.show;
        if self.kiwi.show {
            self.show_modes = false;
            self.show_picture = false;
            self.io.show = false;
        }
        cx.notify();
    }

    fn change_volume(&mut self, delta: i16, cx: &mut Context<Self>) {
        self.prefs.volume = (self.prefs.volume as i16 + delta).clamp(0, 100) as u8;
        self.prefs.muted = false;
        self.apply_volume();
        self.prefs.save();
        cx.notify();
    }

    pub(super) fn render_kiwi_panel(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = div()
            .id("kiwi-panel")
            .occlude()
            .absolute()
            .top(px(46.))
            .right(px(12.))
            .w(px(340.))
            .max_h(px(620.))
            .overflow_y_scroll()
            .p_3()
            .flex()
            .flex_col()
            .gap_3()
            .bg(rgb(PANEL))
            .border_1()
            .border_color(rgb(BORDER))
            .rounded_md()
            .shadow_lg()
            .text_sm();
        panel
            .child(self.render_status_rows())
            .child(self.render_sound(cx))
    }

    fn render_status_rows(&self) -> Div {
        let section = div().flex().flex_col().gap_1().child(heading("STATUS"));
        let Some(info) = &self.info else {
            return section.child(div().text_color(rgb(MUTED)).child("The Kiwi isn't connected."));
        };
        let extras = info.feature_names();
        section
            .child(row("Model", info.board.clone()))
            .child(row("Firmware", format!("{}.{}", info.firmware.0, info.firmware.1)))
            .when_some(self.state.as_ref(), |el, s| el.child(row("Temperature", format!("{} °C", s.temperature_c))))
            .child(row("Extras", if extras.is_empty() { "None".into() } else { extras }))
            .child(row("Side port", if info.gpio_count == 0 { "None".into() } else { format!("{} pins", info.gpio_count) }))
    }

    fn render_sound(&self, cx: &mut Context<Self>) -> Div {
        let has_audio = self.capture.as_ref().is_some_and(|c| c.has_audio());
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(heading("SOUND"))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div().flex_1().child(
                            checkbox("sound-on", "Play the target's sound", !self.prefs.muted, true)
                                .on_click(cx.listener(|app, _, _, cx| app.toggle_mute(cx))),
                        ),
                    )
                    .child(
                        button("vol-down", "−", false, true)
                            .on_click(cx.listener(|app, _, _, cx| app.change_volume(-VOLUME_STEP, cx))),
                    )
                    .child(div().w(px(44.)).text_center().child(format!("{}%", self.prefs.volume)))
                    .child(
                        button("vol-up", "+", false, true)
                            .on_click(cx.listener(|app, _, _, cx| app.change_volume(VOLUME_STEP, cx))),
                    ),
            )
            .when(!has_audio, |el| {
                el.child(note("No sound from the Kiwi. Check Microphone access in System Settings › Privacy & Security."))
            })
    }
}

fn row(name: &'static str, value: String) -> Div {
    div().flex().gap_2().child(div().w(px(100.)).text_color(rgb(MUTED)).child(name)).child(div().flex_1().min_w_0().child(value))
}
