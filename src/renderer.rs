use glow::HasContext;

use crate::resources::{mesh::Mesh, program::Program};
use std::ops::BitOr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClearBuffer {
    Color,
    Depth,
    Stencil,
}

impl From<ClearBuffer> for u32 {
    fn from(value: ClearBuffer) -> Self {
        match value {
            ClearBuffer::Color => glow::COLOR_BUFFER_BIT,
            ClearBuffer::Depth => glow::DEPTH_BUFFER_BIT,
            ClearBuffer::Stencil => glow::STENCIL_BUFFER_BIT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClearBuffers(u32);

impl From<ClearBuffer> for ClearBuffers {
    fn from(value: ClearBuffer) -> Self {
        Self(u32::from(value))
    }
}

impl BitOr for ClearBuffer {
    type Output = ClearBuffers;

    fn bitor(self, rhs: Self) -> Self::Output {
        ClearBuffers(u32::from(self) | u32::from(rhs))
    }
}

impl BitOr<ClearBuffer> for ClearBuffers {
    type Output = Self;

    fn bitor(self, rhs: ClearBuffer) -> Self::Output {
        Self(self.0 | u32::from(rhs))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RendererError {
    NoProgramBound,
}

#[derive(Debug)]
pub struct Renderer<'ctx> {
    ctx: &'ctx glow::Context,
    program: Option<&'ctx Program<'ctx>>,
}

impl<'ctx> Renderer<'ctx> {
    pub fn new(ctx: &'ctx glow::Context) -> Self {
        Self { ctx, program: None }
    }

    pub fn set_viewport(&self, x: i32, y: i32, w: i32, h: i32) {
        unsafe {
            self.ctx.viewport(x, y, w, h);
        }
    }

    pub fn set_clear_color(&self, r: f32, g: f32, b: f32, a: f32) {
        unsafe {
            self.ctx.clear_color(r, g, b, a);
        }
    }

    pub fn clear(&self, mask: impl Into<ClearBuffers>) {
        unsafe {
            self.ctx.clear(mask.into().0);
        }
    }

    pub fn use_program(&mut self, program: &'ctx Program<'ctx>) {
        program.bind();
        self.program = Some(program);
    }

    pub fn draw(&self, mesh: &'ctx Mesh<'ctx, '_>) -> Result<(), RendererError> {
        if self.program.is_none() {
            return Err(RendererError::NoProgramBound);
        }

        mesh.draw();
        Ok(())
    }
}
