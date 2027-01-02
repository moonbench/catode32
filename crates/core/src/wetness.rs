//! How wet the cat is from the rain: it drips (see
//! [`crate::entities::drips`]), looks cross about it, and dries off indoors
//! or when the player dries it. RAM only, not saved.

/// Seconds of steady rain in the open to get soaked. A storm takes half as
/// long, and a drizzle longer. A cat heads in once it's wet enough to mind
/// (`behaviors::common::shelter_urge`), so this is also about how long it
/// stays out.
const SOAK_SECS: f32 = 180.0;
/// Seconds out of the rain for a soaked cat to dry by itself.
const DRY_SECS: f32 = 120.0;
/// How many times faster it dries while licking itself.
const LICK_DRY: f32 = 3.0;
/// Level from which it minds being wet, and from which it's soaked.
const WET_FROM: f32 = 1.0 / 3.0;
const SOAKED_FROM: f32 = 2.0 / 3.0;
/// Staying wet makes it a little sick, after this long out of the rain
/// (in the rain, the weather's own rate covers it).
const SICK_AFTER_SECS: f32 = 60.0;
const SICK_PER_MIN: f32 = 0.2;

#[derive(Clone, Copy, Debug)]
pub struct Wetness {
    /// 0 (dry) to 1 (soaked through).
    level: f32,
    /// Seconds since rain last reached it.
    out_of_rain: f32,
}

impl Wetness {
    pub const DRY: Wetness = Wetness { level: 0.0, out_of_rain: 0.0 };

    /// `rain` is how much of it reaches the cat: 0 is none, 1 is steady rain
    /// and 2 a storm.
    pub fn tick(&mut self, dt: f32, rain: f32, licking: bool) {
        if rain > 0.0 {
            self.level = (self.level + rain * dt / SOAK_SECS).min(1.0);
            self.out_of_rain = 0.0;
        } else {
            let rate = if licking { LICK_DRY } else { 1.0 };
            self.level = (self.level - rate * dt / DRY_SECS).max(0.0);
            self.out_of_rain += dt;
        }
    }

    pub fn level(&self) -> f32 {
        self.level
    }

    /// For the debug screens, as if it had just come in from the rain.
    pub fn set_level(&mut self, level: f32) {
        *self = Wetness { level: level.clamp(0.0, 1.0), out_of_rain: 0.0 };
    }

    pub fn is_damp(&self) -> bool {
        self.level > 0.0
    }

    /// Wet enough to be cross about it.
    pub fn is_wet(&self) -> bool {
        self.level >= WET_FROM
    }

    pub fn is_soaked(&self) -> bool {
        self.level >= SOAKED_FROM
    }

    /// Wet, and somewhere it can dry off.
    pub fn is_drying(&self) -> bool {
        self.is_wet() && self.out_of_rain > 0.0
    }

    /// Sickness gained per minute from staying wet.
    pub fn sick_per_min(&self, vaccinated: bool) -> f32 {
        if self.is_damp() && self.out_of_rain >= SICK_AFTER_SECS {
            SICK_PER_MIN * crate::needs::exposure_sick_scale(vaccinated)
        } else {
            0.0
        }
    }
}
