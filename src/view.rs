//! Drawing a `ClusterSnapshot`.
//!
//! Behind the `gui` feature, because the core must build without a graphics stack. What is
//! drawn here is the whole cluster, not one machine: the view this replaces lived inside the
//! server's own GUI and could only ever show the host it ran on.
//!
//! Two rules run through it. Every icon is an SVG from [`crate::icons`], never a character:
//! a glyph resolves in whatever font the system finds and lands as a different weight, a
//! colour emoji, or a missing-glyph box. And an absent measurement is drawn as absent - a
//! temperature of zero is a reading, and a rate of zero means never measured.

use eframe::egui;
use egui::{Color32, RichText};

use crate::theme;

use crate::icons::Icon;
use crate::model::{ClusterSnapshot, Device, Health, Node};

/// Nothing measured reads as `-`, everywhere, so a blank is never mistaken for a zero.
fn or_dash(value: Option<f32>, unit: &str) -> String {
    value.map_or_else(|| "-".to_string(), |v| format!("{v:.0}{unit}"))
}

fn health_colour(h: Health) -> Color32 {
    match h {
        Health::Online => theme::success(),
        Health::Degraded => theme::warning(),
        Health::Offline => theme::error(),
        Health::Unknown => theme::ink_dim(),
    }
}

fn health_word(h: Health) -> &'static str {
    match h {
        Health::Online => "online",
        Health::Degraded => "degraded",
        Health::Offline => "offline",
        Health::Unknown => "not yet reached",
    }
}

/// A quiet caption in capitals over a block, the way a section is named.
fn caption(ui: &mut egui::Ui, text: &str) {
    ui.label(
        RichText::new(text.to_uppercase())
            .size(theme::size::SMALL)
            .color(theme::ink_dim()),
    );
}

/// A card: the panel fill on a hairline, rounded, with the content padded inside.
fn card<R>(ui: &mut egui::Ui, body: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::NONE
        .fill(theme::panel())
        .stroke(egui::Stroke::new(theme::HAIRLINE, theme::border()))
        .corner_radius(theme::RADIUS)
        .inner_margin(theme::PANEL_PADDING)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            body(ui)
        })
        .inner
}

/// A recessed block inside a card, for a device or a table.
fn well<R>(ui: &mut egui::Ui, body: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::NONE
        .fill(theme::raised())
        .corner_radius(theme::RADIUS)
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            body(ui)
        })
        .inner
}

/// A memory bar. Thresholds are the ones a reader already knows from the tool this replaces:
/// comfortable up to 70 percent, tight to 90, then red.
fn memory_bar(ui: &mut egui::Ui, device: &Device) {
    let Some(fraction) = device.used_fraction() else {
        ui.label(
            RichText::new("no capacity reported")
                .size(theme::size::SMALL)
                .color(theme::ink_dim())
                .italics(),
        );
        return;
    };
    let colour = match fraction {
        f if f > 0.90 => theme::error(),
        f if f > 0.70 => theme::warning(),
        _ => theme::success(),
    };
    const GB: f32 = (1024 * 1024 * 1024) as f32;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Memory")
                .size(theme::size::SMALL)
                .color(theme::ink_dim()),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!(
                    "{:.1} / {:.1} GB  {:.0}%",
                    device.used_bytes().unwrap_or(0) as f32 / GB,
                    device.memory_bytes as f32 / GB,
                    fraction * 100.0
                ))
                .size(theme::size::SMALL)
                .monospace()
                .color(theme::ink()),
            );
        });
    });
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), BAR_H),
        egui::Sense::hover(),
    );
    let round = egui::CornerRadius::same((BAR_H / 2.0) as u8);
    ui.painter().rect_filled(rect, round, theme::border());
    let mut filled = rect;
    filled.set_width((rect.width() * fraction).max(BAR_H));
    ui.painter().rect_filled(filled, round, colour);
}

/// Height of a memory bar.
const BAR_H: f32 = 8.0;

/// One reading with its icon, such as the temperature.
fn stat(ui: &mut egui::Ui, icon: Icon, value: String) {
    icon.show(ui, 12.0, theme::ink_dim());
    ui.label(
        RichText::new(value)
            .size(theme::size::SMALL)
            .monospace()
            .color(theme::ink()),
    );
}

fn device_row(ui: &mut egui::Ui, device: &Device) {
    well(ui, |ui| {
        ui.horizontal(|ui| {
            theme::pill(
                ui,
                &device.device_type,
                if device.available() {
                    theme::success()
                } else {
                    theme::ink_dim()
                },
            );
            ui.label(theme::title(&device.name, theme::size::VALUE));
            ui.label(
                RichText::new(format!("#{}", device.device_id))
                    .size(theme::size::SMALL)
                    .color(theme::ink_dim()),
            );
        });
        ui.add_space(theme::GAP_LABEL);
        memory_bar(ui, device);
        ui.add_space(theme::GAP_LABEL);
        ui.horizontal(|ui| {
            stat(
                ui,
                Icon::Chart,
                or_dash(device.utilization_gpu_percent, "%"),
            );
            ui.add_space(theme::GAP_WIDGETS);
            stat(ui, Icon::Thermometer, or_dash(device.temperature_c, "C"));
            ui.add_space(theme::GAP_WIDGETS);
            stat(
                ui,
                Icon::Bolt,
                match (device.power_watts, device.power_limit_watts) {
                    (Some(w), Some(cap)) => format!("{w:.0}/{cap:.0}W"),
                    (Some(w), None) => format!("{w:.0}W"),
                    _ => "-".to_string(),
                },
            );
        });
    });
}

fn node_card(ui: &mut egui::Ui, node: &Node) {
    card(ui, |ui| {
        ui.horizontal(|ui| {
            Icon::Server.show(ui, 14.0, theme::ink_dim());
            ui.label(theme::title(&node.endpoint, theme::size::BODY));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                theme::pill(ui, health_word(node.health), health_colour(node.health));
            });
        });
        let mut facts: Vec<String> = Vec::new();
        if let Some(rtt) = node.rtt_ms {
            facts.push(format!("{rtt:.0} ms"));
        }
        if let Some(v) = &node.version {
            facts.push(v.clone());
        }
        if let Some(state) = &node.state {
            facts.push(format!("{} in flight, {} lane(s)", state.busy, state.lanes));
        }
        if !facts.is_empty() {
            ui.label(
                RichText::new(facts.join("   "))
                    .size(theme::size::SMALL)
                    .color(theme::ink_dim()),
            );
        }
        ui.add_space(theme::GAP_WIDGETS);
        if node.devices.is_empty() {
            // Honest emptiness reads as breakage, so it is named rather than left blank.
            ui.label(
                RichText::new("no devices reported")
                    .size(theme::size::SMALL)
                    .color(theme::ink_dim())
                    .italics(),
            );
        }
        for device in &node.devices {
            device_row(ui, device);
            ui.add_space(theme::GAP_WIDGETS);
        }
        // Why a node is down is the whole reason to look at it. The terminal view names the
        // failure; leaving it out here turns an offline card into a card with nothing in it.
        for error in &node.errors {
            egui::Frame::NONE
                .fill(theme::tinted(theme::error(), ROW_WASH_A))
                .corner_radius(theme::RADIUS)
                .inner_margin(egui::Margin::symmetric(10, 6))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        Icon::Warning.show(ui, 12.0, theme::error());
                        ui.label(
                            RichText::new(error)
                                .size(theme::size::SMALL)
                                .color(theme::error()),
                        );
                    });
                });
            ui.add_space(theme::GAP_LABEL);
        }
        for placement in &node.placements {
            caption(ui, "Placement");
            ui.label(
                RichText::new(placement.headline())
                    .size(theme::size::VALUE)
                    .color(theme::ink()),
            );
            well(ui, |ui| {
                for segment in &placement.segments {
                    ui.label(
                        RichText::new(format!(
                            "{}:{}  L{}-{}  ({} layers)",
                            segment.device_type,
                            segment.device_id,
                            segment.first,
                            segment.last,
                            segment.layers()
                        ))
                        .size(theme::size::SMALL)
                        .monospace()
                        .color(theme::ink_dim()),
                    );
                }
            });
            ui.add_space(theme::GAP_WIDGETS);
        }
        for (model, layers) in node.layer_times_by_model() {
            caption(ui, "Layer time");
            ui.label(
                RichText::new(format!("{model}: ms to issue each layer, per token"))
                    .size(theme::size::VALUE)
                    .color(theme::ink()),
            );
            well(ui, |ui| {
                for row in layers.chunks(LAYER_CELLS_PER_ROW) {
                    let cells: Vec<String> = row
                        .iter()
                        .map(|t| format!("L{:02} {:<5} {:>7.3}", t.layer, t.device, t.ms_per_token))
                        .collect();
                    ui.label(
                        RichText::new(cells.join("  "))
                            .size(theme::size::SMALL)
                            .monospace()
                            .color(theme::ink_dim()),
                    );
                }
            });
        }
        if node.measuring && node.layer_times.iter().all(|t| t.tokens == 0) {
            ui.label(
                RichText::new("measuring layer time: nothing decoded yet")
                    .size(theme::size::SMALL)
                    .color(theme::ink_dim()),
            );
        }
    });
}

/// How many layer cells share one row of the card.
const LAYER_CELLS_PER_ROW: usize = 3;

/// Alpha of the wash under a finding or a failure.
const ROW_WASH_A: u8 = 26;

/// What doctor found, or that it found nothing.
///
/// The terminal view has carried this from the start and the drawn one did not, which left the
/// window showing the cluster without the one thing only an observer can say about it.
pub fn findings(ui: &mut egui::Ui, findings: &[crate::doctor::Finding]) {
    ui.horizontal(|ui| {
        ui.label(theme::title("Doctor", theme::size::BODY));
        let (text, tint) = if findings.is_empty() {
            ("clear".to_string(), theme::success())
        } else {
            (format!("{} found", findings.len()), theme::warning())
        };
        theme::pill(ui, &text, tint);
    });
    ui.add_space(theme::GAP_WIDGETS);
    if findings.is_empty() {
        ui.horizontal(|ui| {
            Icon::Check.show(ui, 12.0, theme::success());
            ui.label(
                RichText::new("Nothing to report")
                    .size(theme::size::VALUE)
                    .color(theme::success()),
            );
        });
        return;
    }
    for finding in findings {
        egui::Frame::NONE
            .fill(theme::tinted(theme::warning(), ROW_WASH_A))
            .corner_radius(theme::RADIUS)
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    Icon::Warning.show(ui, 12.0, theme::warning());
                    ui.label(
                        RichText::new(crate::doctor::title(finding.rule))
                            .size(theme::size::VALUE)
                            .color(theme::warning()),
                    );
                });
                ui.label(
                    RichText::new(&finding.detail)
                        .size(theme::size::VALUE)
                        .color(theme::ink()),
                );
            });
        ui.add_space(theme::GAP_WIDGETS);
    }
}

/// The least width of one node card, and so how many columns the window fits.
const CARD_MIN_W: f32 = 420.0;

/// The whole cluster, one card per node, in as many columns as the window fits.
pub fn cluster(ui: &mut egui::Ui, snapshot: &ClusterSnapshot) {
    ui.horizontal(|ui| {
        Icon::Globe.show(ui, 18.0, theme::accent());
        ui.label(theme::title(
            snapshot.cluster.as_deref().unwrap_or("cluster"),
            theme::size::TITLE,
        ));
        let all = snapshot.online() == snapshot.nodes.len() && !snapshot.nodes.is_empty();
        theme::pill(
            ui,
            &format!("{} of {} online", snapshot.online(), snapshot.nodes.len()),
            if all {
                theme::success()
            } else {
                theme::warning()
            },
        );
        let (joules, complete) = snapshot.energy_j();
        if joules > 0.0 {
            // A sum over nodes that do not all report is labelled, never printed bare.
            theme::pill(
                ui,
                &format!("{joules:.0} J{}", if complete { "" } else { " (partial)" }),
                if complete {
                    theme::ink_dim()
                } else {
                    theme::warning()
                },
            );
        }
    });
    ui.add_space(theme::GAP_WIDGETS);

    if !snapshot.foreign.is_empty() {
        egui::Frame::NONE
            .fill(theme::tinted(theme::warning(), ROW_WASH_A))
            .corner_radius(theme::RADIUS)
            .inner_margin(egui::Margin::symmetric(12, 10))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    Icon::Warning.show(ui, 14.0, theme::warning());
                    ui.label(
                        RichText::new("Another cluster on this network")
                            .size(theme::size::BODY)
                            .color(theme::warning()),
                    );
                });
                for (name, endpoint) in &snapshot.foreign {
                    ui.label(
                        RichText::new(format!("{name} at {endpoint}"))
                            .size(theme::size::VALUE)
                            .color(theme::ink()),
                    );
                }
                ui.label(
                    RichText::new(
                        "No node reports this: discovery drops a name mismatch in silence.",
                    )
                    .size(theme::size::SMALL)
                    .color(theme::ink_dim()),
                );
            });
        ui.add_space(theme::GAP_WIDGETS);
    }

    // A view with no seed runs only with discovery on, so an empty list is one still waiting
    // for an announcement.
    if snapshot.nodes.is_empty() {
        ui.label(
            RichText::new("Listening for announcements.")
                .size(theme::size::VALUE)
                .color(theme::ink_dim())
                .italics(),
        );
        return;
    }
    let columns =
        ((ui.available_width() / CARD_MIN_W).floor() as usize).clamp(1, snapshot.nodes.len());
    ui.columns(columns, |cols| {
        for (i, node) in snapshot.nodes.iter().enumerate() {
            let col = &mut cols[i % columns];
            node_card(col, node);
            col.add_space(theme::GAP_WIDGETS);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An unmeasured value prints as `-`, not as zero. A zero here would be read as a card
    /// running at ambient temperature or drawing no power.
    #[test]
    fn an_absent_reading_is_drawn_absent() {
        assert_eq!(or_dash(None, "C"), "-");
        assert_eq!(or_dash(Some(0.0), "C"), "0C");
        assert_eq!(or_dash(Some(61.4), "C"), "61C");
    }

    /// A device reporting no capacity has no fraction, rather than a fraction of zero.
    #[test]
    fn a_device_without_capacity_has_no_fraction() {
        let empty = Device::default();
        assert_eq!(empty.used_fraction(), None);
        let card = Device {
            memory_bytes: 100,
            available_memory_bytes: Some(25),
            ..Default::default()
        };
        assert_eq!(card.used_fraction(), Some(0.75));
        assert_eq!(card.used_bytes(), Some(75));
        // The CPU row: capacity known, free memory not. Unmeasured, not full.
        let cpu = Device {
            memory_bytes: 100,
            available_memory_bytes: None,
            ..Default::default()
        };
        assert_eq!(cpu.used_bytes(), None);
        assert_eq!(cpu.used_fraction(), None);
    }

    /// An offline node draws the reason it is offline. Without it the card is empty, which
    /// reads as a node with nothing on it rather than a node that could not be reached.
    #[test]
    fn a_failed_node_carries_its_reason_into_the_drawing() {
        use egui_kittest::kittest::Queryable;

        fn drawn(errors: Vec<String>) -> bool {
            let node = Node {
                endpoint: "http://192.0.2.11:11435".into(),
                health: Health::Offline,
                rtt_ms: None,
                version: None,
                uptime_s: None,
                state: None,
                devices: vec![],
                placements: vec![],
                in_flight: vec![],
                peers: vec![],
                clustered: None,
                energy_j: None,
                errors,
                measuring: false,
                layer_times: vec![],
            };
            let mut harness = crate::theme::test_harness(move |ui| node_card(ui, &node));
            harness.run();
            harness
                .query_by_label_contains("error sending request")
                .is_some()
        }
        assert!(drawn(vec!["/health: error sending request".into()]));
        // The same call with nothing to say must fail to find it, or the test proves nothing.
        assert!(!drawn(vec![]));
    }

    /// `last` is inclusive: a segment from 24 to 35 holds twelve layers, not eleven.
    #[test]
    fn a_segment_counts_its_last_layer() {
        let s = crate::model::Segment {
            first: 24,
            last: 35,
            ..Default::default()
        };
        assert_eq!(s.layers(), 12);
        let one = crate::model::Segment {
            first: 7,
            last: 7,
            ..Default::default()
        };
        assert_eq!(one.layers(), 1);
    }
}
