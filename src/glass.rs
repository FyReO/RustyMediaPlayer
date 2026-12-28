// Real frosted glass: shrink the video behind the bar in halving steps,
// then stretch it back, clipped to a rounded rectangle. All on the GPU.
use eframe::glow::{self, HasContext};

#[derive(Default)]
pub struct Glass { size: (i32, i32), levels: Vec<(glow::Framebuffer, glow::Renderbuffer, i32, i32)> }

impl Glass {
    /// x, y, w, h are physical pixels with a bottom-left origin.
    pub unsafe fn draw(&mut self, gl: &glow::Context, screen: Option<glow::Framebuffer>, x: i32, y: i32, w: i32, h: i32, r: i32) {
        if self.size != (w, h) {
            for (f, b, ..) in self.levels.drain(..) { gl.delete_framebuffer(f); gl.delete_renderbuffer(b); }
            for i in 1..=4 {
                let (lw, lh) = ((w >> i).max(1), (h >> i).max(1));
                let (Ok(f), Ok(b)) = (gl.create_framebuffer(), gl.create_renderbuffer()) else { return };
                gl.bind_renderbuffer(glow::RENDERBUFFER, Some(b));
                gl.renderbuffer_storage(glow::RENDERBUFFER, glow::RGBA8, lw, lh);
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(f));
                gl.framebuffer_renderbuffer(glow::FRAMEBUFFER, glow::COLOR_ATTACHMENT0, glow::RENDERBUFFER, Some(b));
                self.levels.push((f, b, lw, lh));
            }
            self.size = (w, h);
        }
        gl.disable(glow::SCISSOR_TEST);
        let blit = |from, a: [i32; 4], to, b: [i32; 4]| {
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, from);
            gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, to);
            gl.blit_framebuffer(a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3], glow::COLOR_BUFFER_BIT, glow::LINEAR);
        };
        let full = [x, y, x + w, y + h];
        let mut src = (screen, full);
        for &(f, _, lw, lh) in &self.levels {
            blit(src.0, src.1, Some(f), [0, 0, lw, lh]);
            src = (Some(f), [0, 0, lw, lh]);
        }
        for &(f, _, lw, lh) in self.levels.iter().rev().skip(1) {
            blit(src.0, src.1, Some(f), [0, 0, lw, lh]);
            src = (Some(f), [0, 0, lw, lh]);
        }
        gl.enable(glow::SCISSOR_TEST);
        let r = r.min(h / 2);
        for row in 0..r {
            let d = r as f32 - row as f32 - 0.5;
            let inset = r - ((r * r) as f32 - d * d).sqrt() as i32;
            for yy in [y + row, y + h - 1 - row] {
                gl.scissor(x + inset, yy, w - 2 * inset, 1);
                blit(src.0, src.1, screen, full);
            }
        }
        gl.scissor(x, y + r, w, h - 2 * r);
        blit(src.0, src.1, screen, full);
        gl.bind_framebuffer(glow::FRAMEBUFFER, screen);
    }
}
