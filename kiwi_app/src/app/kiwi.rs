//! The Kiwi panel: what the Kiwi reports about itself, and the Kiwi+ Net's network link.

use std::time::{Duration, Instant};

use gpui::{Context, Div, IntoElement, div, prelude::*, px, rgb};

use super::io::{checkbox, heading, note};
use super::{BORDER, KiwiApp, MUTED, PANEL, UiEvent};
use crate::netlink::{self, Adapter};
use crate::protocol::{feature, op};

/// How long to wait for the Kiwi's status to show a network link change.
const LINK_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Default)]
pub struct KiwiPanel {
    pub show: bool,
    /// This Mac's end of the network link, while there is one.
    pub adapter: Option<Adapter>,
    looking: bool,
    /// The link state asked for, and when, until the Kiwi's status shows it.
    link_wanted: Option<(bool, Instant)>,
}

impl KiwiApp {
    pub(super) fn toggle_kiwi(&mut self, cx: &mut Context<Self>) {
        self.kiwi.show = !self.kiwi.show;
        if self.kiwi.show {
            self.show_modes = false;
            self.show_picture = false;
            self.io.show = false;
            self.find_adapter();
        }
        cx.notify();
    }

    fn has_network(&self) -> bool {
        self.info.as_ref().is_some_and(|i| i.has(feature::NETWORK))
    }

    /// Look for this Mac's end of the network link in the background.
    pub(super) fn find_adapter(&mut self) {
        let Some(mac) = self.info.as_ref().filter(|i| i.has(feature::NETWORK)).and_then(|i| i.host_mac) else {
            self.kiwi.adapter = None;
            return;
        };
        if std::mem::replace(&mut self.kiwi.looking, true) {
            return;
        }
        let tx = self.events.clone();
        std::thread::spawn(move || {
            let _ = tx.unbounded_send(UiEvent::Adapter(netlink::find(mac)));
        });
    }

    pub(super) fn on_adapter(&mut self, adapter: Option<Adapter>) {
        self.kiwi.looking = false;
        self.kiwi.adapter = adapter;
    }

    fn set_network(&mut self, on: bool, cx: &mut Context<Self>) {
        self.device.send(op::NETWORK_LINK, vec![on as u8]);
        self.kiwi.link_wanted = Some((on, Instant::now()));
        cx.notify();
    }

    /// Called for every status report: has a requested network link change happened?
    pub(super) fn check_network(&mut self) {
        let Some((on, asked)) = self.kiwi.link_wanted else { return };
        let Some(state) = &self.state else { return };
        if (state.netlink != 0) == on {
            self.kiwi.link_wanted = None;
            self.flash(format!("Network link {}", if on { "on" } else { "off" }));
        } else if asked.elapsed() > LINK_TIMEOUT {
            self.kiwi.link_wanted = None;
            self.flash("The Kiwi did not change its network link");
        }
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
            .when(self.has_network(), |el| el.child(self.render_network(cx)))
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

    fn render_network(&self, cx: &mut Context<Self>) -> Div {
        let on = self.state.as_ref().is_some_and(|s| s.netlink != 0);
        let ready = self.state.is_some() && self.kiwi.link_wanted.is_none();
        let shown = self.kiwi.link_wanted.map_or(on, |(want, _)| want);
        let mac_side = match &self.kiwi.adapter {
            Some(a) => format!("{} · {}", a.name, a.ipv4.as_deref().unwrap_or("no IPv4 address")),
            None => "No adapter".into(),
        };
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(heading("NETWORK LINK"))
            .child(checkbox("net-on", "Connect the two computers", shown, ready).when(ready, |b| {
                b.on_click(cx.listener(move |app, _, _, cx| app.set_network(!on, cx)))
            }))
            .when(on, |el| {
                el.child(row("This Mac", mac_side))
                    .when_some(self.info.as_ref().and_then(|i| i.target_mac), |el, m| {
                        el.child(row("Target's MAC", crate::protocol::mac_text(m)))
                    })
                    .child(note("The target needs its own address on this network before you can reach it."))
            })
    }
}

fn row(name: &'static str, value: String) -> Div {
    div().flex().gap_2().child(div().w(px(100.)).text_color(rgb(MUTED)).child(name)).child(div().flex_1().min_w_0().child(value))
}
