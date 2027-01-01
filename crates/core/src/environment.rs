use embedded_graphics::prelude::Point;
use heapless::Vec;

use crate::board::DISPLAY_W;
use crate::render::{Renderer, Sprite, SpriteOpts};

const MAX_OBJECTS_PER_LAYER: usize = 16;

#[derive(Clone, Copy)]
pub enum Layer {
    Background = 0,
    Midground = 1,
    Foreground = 2,
}

/// How fast each layer scrolls against the camera. A room can bring its
/// background nearer: see [`Environment::set_background_parallax`].
pub(crate) const PARALLAX: [f32; 3] = [0.3, 0.6, 1.0];

/// How far `layer` has scrolled when the camera is at `camera_x`, in a room
/// with the usual background.
pub fn parallax_offset(camera_x: i32, layer: Layer) -> i32 {
    (camera_x as f32 * PARALLAX[layer as usize]) as i32
}

/// The foreground world-x that's on screen at the same spot as `x` on
/// `layer`, with the camera at `camera_x`, in a room with the usual
/// background.
pub fn foreground_x(x: i32, layer: Layer, camera_x: i32) -> i32 {
    x - parallax_offset(camera_x, layer) + camera_x
}

#[derive(Clone, Copy)]
pub struct EnvObject {
    pub sprite: &'static Sprite,
    pub x: i32,
    pub y: i32,
    pub mirror_h: bool,
}

/// A sprite lying about on a layer, for a room that draws them straight
/// from a list.
pub struct Scatter {
    pub x: i32,
    pub sprite: &'static Sprite,
    /// The row just below it.
    pub y_bottom: i32,
}

pub struct Environment {
    pub world_width: i32,
    pub camera_x: i32,
    background_parallax: f32,
    layers: [Vec<EnvObject, MAX_OBJECTS_PER_LAYER>; 3],
}

impl Environment {
    pub fn new(world_width: i32) -> Self {
        Self {
            world_width,
            camera_x: 0,
            background_parallax: PARALLAX[Layer::Background as usize],
            layers: [Vec::new(), Vec::new(), Vec::new()],
        }
    }

    pub fn add_object(
        &mut self,
        layer: Layer,
        sprite: &'static Sprite,
        x: i32,
        y: i32,
        mirror_h: bool,
    ) {
        let _ = self.layers[layer as usize].push(EnvObject { sprite, x, y, mirror_h });
    }

    pub fn pan(&mut self, dx: i32) {
        let max_camera = (self.world_width - DISPLAY_W).max(0);
        self.camera_x = (self.camera_x + dx).clamp(0, max_camera);
    }

    pub fn set_camera(&mut self, x: i32) {
        let max_camera = (self.world_width - DISPLAY_W).max(0);
        self.camera_x = x.clamp(0, max_camera);
    }

    pub fn camera_offset(&self, layer: Layer) -> i32 {
        (self.camera_x as f32 * self.parallax(layer)) as i32
    }

    /// How fast `layer` scrolls against the camera in this room.
    pub fn parallax(&self, layer: Layer) -> f32 {
        match layer {
            Layer::Background => self.background_parallax,
            _ => PARALLAX[layer as usize],
        }
    }

    /// Have the background scroll at `ratio` of the camera's speed, not the
    /// usual 0.3. Nearer the midground's 0.6, the two drift apart less as the
    /// room pans, and the same back wall fits in a narrower world.
    pub fn set_background_parallax(&mut self, ratio: f32) {
        self.background_parallax = ratio;
    }

    /// The furthest world x of `layer` that comes on screen.
    pub fn layer_right(&self, layer: Layer) -> i32 {
        let p = self.parallax(layer);
        (DISPLAY_W as f32 * (1.0 - p) + self.world_width as f32 * p) as i32
    }

    pub fn draw_layer(&self, renderer: &mut Renderer, layer: Layer) {
        let camera_offset = self.camera_offset(layer);
        for obj in &self.layers[layer as usize] {
            let screen_x = obj.x - camera_offset;
            let w = obj.sprite.width as i32;
            if screen_x + w <= 0 || screen_x >= DISPLAY_W {
                continue;
            }
            renderer.draw_sprite(
                obj.sprite,
                Point::new(screen_x, obj.y),
                SpriteOpts {
                    mirror_h: obj.mirror_h,
                    ..Default::default()
                },
            );
        }
    }

    pub fn draw_scatter(&self, renderer: &mut Renderer, layer: Layer, items: &[Scatter]) {
        let offset = self.camera_offset(layer);
        for s in items {
            let sx = s.x - offset;
            if sx + s.sprite.width as i32 > 0 && sx < DISPLAY_W {
                let at = Point::new(sx, s.y_bottom - s.sprite.height as i32);
                renderer.draw_sprite(s.sprite, at, SpriteOpts::default());
            }
        }
    }
}
