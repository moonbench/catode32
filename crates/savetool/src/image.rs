//! A save partition image held in memory, and the human-readable summary of
//! what's in it.

use catode32_core::{
    context::GameContext,
    led::Led,
    ring::{Flash, SECTOR_SIZE},
    save::{self, ImageReport},
};

/// A partition image as a read-only [`Flash`].
pub struct ImageFlash<'a>(pub &'a [u8]);

impl Flash for ImageFlash<'_> {
    fn sectors(&self) -> usize {
        self.0.len() / SECTOR_SIZE
    }

    fn read(&mut self, offset: usize, buf: &mut [u8]) -> bool {
        match self.0.get(offset..offset + buf.len()) {
            Some(src) => {
                buf.copy_from_slice(src);
                true
            }
            None => false,
        }
    }

    fn write(&mut self, _offset: usize, _data: &[u8]) -> bool {
        false
    }

    fn erase(&mut self, _sector: usize) -> bool {
        false
    }
}

/// A decoded image: the report plus the cat it describes.
pub struct Inspected {
    pub report: ImageReport,
    pub ctx: GameContext,
}

/// Check an image is a whole number of flash sectors.
pub fn check_size(bytes: &[u8]) -> Result<(), String> {
    if bytes.is_empty() || bytes.len() % SECTOR_SIZE != 0 {
        return Err(format!(
            "{} bytes is not a save image (expected a multiple of {SECTOR_SIZE} bytes, normally 24576)",
            bytes.len()
        ));
    }
    Ok(())
}

pub fn inspect(bytes: &[u8]) -> Inspected {
    let mut ctx = GameContext::new(Led::new());
    let report = save::inspect_image(&mut ImageFlash(bytes), &mut ctx);
    Inspected { report, ctx }
}

impl Inspected {
    /// A few words naming what's in the image, for prompts.
    pub fn describe(&self) -> String {
        let r = &self.report;
        if r.is_empty() {
            "no save".into()
        } else if let Some(schema) = r.newer_schema {
            format!("a save from newer firmware (schema {schema}) this tool can't read")
        } else if r.has_cat() {
            let name = if self.ctx.pet_name.is_empty() { "(unnamed)" } else { self.ctx.pet_name.as_str() };
            format!("{name} (seed {:#018x}, day {})", self.ctx.pet_seed, self.ctx.day_number)
        } else if r.legacy_seq.is_some() {
            "an old-format (v0) save this tool can't check".into()
        } else {
            "an unreadable save".into()
        }
    }

    pub fn print(&self) {
        let r = &self.report;
        let c = &self.ctx;
        if r.is_empty() {
            println!("No save in this image (the device would start a new adoption).");
            return;
        }
        if let Some(schema) = r.newer_schema {
            println!(
                "This save is from newer firmware (schema {schema}; this tool reads up to {}).\n\
                 Update the device's firmware and this tool before importing it; older\n\
                 firmware keeps it locked and safe but can't load the cat.\n",
                catode32_core::ring::SCHEMA
            );
        }

        if r.has_cat() {
            println!("Cat");
            row("Name", if c.pet_name.is_empty() { "(unnamed)" } else { c.pet_name.as_str() });
            row("Seed", &format!("{:#018x}", c.pet_seed));
            if let Some(g) = c.pet_gender {
                row("Gender", &format!("{g:?}"));
            }
            if let Some(s) = c.star_sign {
                row("Star sign", &format!("{s:?}"));
            }
            row("Coins", &c.coins.to_string());
            row("Health", &format!("{:.0}", c.health));
            let stats: [(&str, f32); 17] = [
                ("fullness", c.fullness),
                ("energy", c.energy),
                ("comfort", c.comfort),
                ("playfulness", c.playfulness),
                ("focus", c.focus),
                ("fulfillment", c.fulfillment),
                ("cleanliness", c.cleanliness),
                ("curiosity", c.curiosity),
                ("sociability", c.sociability),
                ("intelligence", c.intelligence),
                ("maturity", c.maturity),
                ("affection", c.affection),
                ("fitness", c.fitness),
                ("serenity", c.serenity),
                ("courage", c.courage),
                ("loyalty", c.loyalty),
                ("manners", c.manners),
            ];
            for (i, chunk) in stats.chunks(6).enumerate() {
                let line = chunk
                    .iter()
                    .map(|(n, v)| format!("{n} {v:.0}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                row(if i == 0 { "Stats" } else { "" }, &line);
            }
            if c.sickness > 0.0 {
                row("Sickness", &format!("{:.0}", c.sickness));
            }
            row(
                "Inventory",
                &format!(
                    "{} food, {} toys, {} seeds, {} pots, {} fertilizer, {} medicine",
                    sum(&c.food_stock),
                    c.toys.len(),
                    sum(&c.seeds),
                    sum(&c.pots),
                    c.fertilizer,
                    c.medicine
                ),
            );
            row("Friends", &c.friends.len().to_string());
            if c.littermates.is_empty() {
                // Saved before littermates were: the game gives stand-ins on load.
                row("Littermates", "none saved (stand-ins on next load)");
            } else {
                let names: Vec<String> =
                    c.littermates.iter().map(|l| format!("{} ({})", l.name, l.accessory.name())).collect();
                row("Littermates", &names.join(", "));
            }

            println!("World");
            if r.world_seq.is_some() {
                row(
                    "Clock",
                    &format!(
                        "day {}, {:02}:{:02}, {:?}, time speed {}x",
                        c.day_number, c.time_hours, c.time_minutes, c.season, c.time_speed
                    ),
                );
                row("Weather", &format!("{:?}, {:.1}°", c.weather, c.temperature));
                let mut stages: Vec<(String, usize)> = Vec::new();
                for p in c.plants.iter().filter(|p| p.seed.is_some()) {
                    let s = format!("{:?}", p.stage);
                    match stages.iter_mut().find(|(n, _)| *n == s) {
                        Some((_, k)) => *k += 1,
                        None => stages.push((s, 1)),
                    }
                }
                let detail = stages.iter().map(|(s, k)| format!("{k} {s}")).collect::<Vec<_>>().join(", ");
                let planted: usize = stages.iter().map(|(_, k)| k).sum();
                row(
                    "Plants",
                    &format!(
                        "{} pots placed, {planted} planted{}",
                        c.plants.len(),
                        if detail.is_empty() { String::new() } else { format!(" ({detail})") }
                    ),
                );
                row(
                    "Scores",
                    &format!(
                        "zoomies {}, maze {}, snake {}, memory {}, meowltiply {}, \
                         cat tree {}, balancing {}, breakout {}, pest control {}, \
                         meowteor {}, herding level {}, treat toss {}",
                        c.zoomies_high_score,
                        c.maze_best_time,
                        c.snake_high_score,
                        c.memory_best_score,
                        c.meowltiply_high_score,
                        c.cattree_high_score,
                        c.balancing_high_score,
                        c.breakout_high_score,
                        c.pestcontrol_high_score,
                        c.meowteor_high_score,
                        c.herding_best_level,
                        c.treattoss_high_score
                    ),
                );
                row(
                    "Wifi",
                    &format!("{} familiar, {} recent", c.wifi_familiar.len(), c.wifi_recent.len()),
                );
            } else {
                row("", "no readable world section: the device would use new-world defaults");
            }
        } else if r.newer_schema.is_some() {
            println!("The device would lock storage and show the recovery screen.\n");
        } else {
            println!("UNREADABLE: no snapshot has an intact pet section.");
            println!("The device would lock storage and show the recovery screen.");
        }

        println!("Snapshots (newest first)");
        for s in r.snaps.iter() {
            let mut used = Vec::new();
            if r.pet_seq == Some(s.seq) {
                used.push("pet");
            }
            if r.world_seq == Some(s.seq) {
                used.push("world");
            }
            let used = if used.is_empty() { String::new() } else { format!("  <- {}", used.join(" + ")) };
            println!(
                "  seq {:>8}  {:>5} B  schema {}  pet {}  world {}{used}",
                s.seq,
                s.len,
                s.schema,
                ok(s.pet_ok),
                ok(s.world_ok)
            );
        }
        if let Some(seq) = r.legacy_seq {
            let note = if r.legacy_is_newest() {
                "newer than every snapshot: the device would load and migrate it"
            } else {
                "older than the snapshots, kept as a backup"
            };
            println!("  seq {seq:>8}  old-format (v0) record, {note}");
        }
    }
}

fn row(label: &str, value: &str) {
    println!("  {label:<10} {value}");
}

fn ok(b: bool) -> &'static str {
    if b { "ok " } else { "BAD" }
}

fn sum(xs: &[u8]) -> u32 {
    xs.iter().map(|&x| x as u32).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use catode32_core::{ring, save_v1};

    #[test]
    fn image_round_trips_through_inspect() {
        let mut cat = GameContext::new(Led::new());
        cat.pet_seed = 0xC0FFEE;
        cat.pet_name.push_str("Biscuit").unwrap();
        cat.coins = 321;
        cat.day_number = 77;

        let mut payload = vec![0u8; ring::MAX_PAYLOAD];
        let n = save_v1::encode(&cat, &mut payload).unwrap();

        // Build the image through the ring writer on a scratch RAM flash.
        struct Ram(Vec<u8>);
        impl Flash for Ram {
            fn sectors(&self) -> usize {
                self.0.len() / SECTOR_SIZE
            }
            fn read(&mut self, o: usize, b: &mut [u8]) -> bool {
                b.copy_from_slice(&self.0[o..o + b.len()]);
                true
            }
            fn write(&mut self, o: usize, d: &[u8]) -> bool {
                self.0[o..o + d.len()].iter_mut().zip(d).for_each(|(a, b)| *a &= b);
                true
            }
            fn erase(&mut self, s: usize) -> bool {
                self.0[s * SECTOR_SIZE..(s + 1) * SECTOR_SIZE].fill(0xFF);
                true
            }
        }
        let mut ram = Ram(vec![0xFF; 6 * SECTOR_SIZE]);
        let scan = ring::scan(&mut ram);
        ring::write(&mut ram, &scan, &payload[..n], 0).unwrap();

        check_size(&ram.0).unwrap();
        let seen = inspect(&ram.0);
        assert!(seen.report.has_cat());
        assert_eq!(seen.ctx.pet_name.as_str(), "Biscuit");
        assert_eq!(seen.ctx.pet_seed, 0xC0FFEE);
        assert_eq!(seen.ctx.coins, 321);
        assert_eq!(seen.ctx.day_number, 77);
        assert!(seen.describe().starts_with("Biscuit"));
    }

    #[test]
    fn odd_sized_files_are_not_images() {
        assert!(check_size(&[]).is_err());
        assert!(check_size(&[0xFF; 1000]).is_err());
        assert!(check_size(&[0xFF; SECTOR_SIZE * 6]).is_ok());
    }
}
