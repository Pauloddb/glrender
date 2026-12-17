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
pub enum BlendFactor {
    Zero,
    One,
    SrcColor,
    DstColor,
    OneMinusSrcColor,
    OneMinusDstColor,
    SrcAlpha,
    DstAlpha,
    OneMinusSrcAlpha,
    OneMinusDstAlpha,
}

impl From<BlendFactor> for u32 {
    fn from(value: BlendFactor) -> Self {
        match value {
            BlendFactor::Zero => glow::ZERO,
            BlendFactor::One => glow::ONE,
            BlendFactor::SrcColor => glow::SRC_COLOR,
            BlendFactor::DstColor => glow::DST_COLOR,
            BlendFactor::OneMinusSrcColor => glow::ONE_MINUS_SRC_COLOR,
            BlendFactor::OneMinusDstColor => glow::ONE_MINUS_DST_COLOR,
            BlendFactor::SrcAlpha => glow::SRC_ALPHA,
            BlendFactor::DstAlpha => glow::DST_ALPHA,
            BlendFactor::OneMinusSrcAlpha => glow::ONE_MINUS_SRC_ALPHA,
            BlendFactor::OneMinusDstAlpha => glow::ONE_MINUS_DST_ALPHA,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendEquation {
    Add,
    Subtract,
    ReverseSubtract,
    Min,
    Max,
}

impl From<BlendEquation> for u32 {
    fn from(value: BlendEquation) -> Self {
        match value {
            BlendEquation::Add => glow::FUNC_ADD,
            BlendEquation::Subtract => glow::FUNC_SUBTRACT,
            BlendEquation::ReverseSubtract => glow::FUNC_REVERSE_SUBTRACT,
            BlendEquation::Min => glow::MIN,
            BlendEquation::Max => glow::MAX,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepthFunc {
    Never,
    Less,
    Equal,
    LessEqual,
    Greater,
    NotEqual,
    GreaterEqual,
    Always,
}

impl From<DepthFunc> for u32 {
    fn from(value: DepthFunc) -> Self {
        match value {
            DepthFunc::Never => glow::NEVER,
            DepthFunc::Less => glow::LESS,
            DepthFunc::Equal => glow::EQUAL,
            DepthFunc::LessEqual => glow::LEQUAL,
            DepthFunc::Greater => glow::GREATER,
            DepthFunc::NotEqual => glow::NOTEQUAL,
            DepthFunc::GreaterEqual => glow::GEQUAL,
            DepthFunc::Always => glow::ALWAYS,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrontFace {
    Clockwise,
    CounterClockwise,
}

impl From<FrontFace> for u32 {
    fn from(value: FrontFace) -> Self {
        match value {
            FrontFace::Clockwise => glow::CW,
            FrontFace::CounterClockwise => glow::CCW,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CullFace {
    Front,
    Back,
    FrontAndBack,
}

impl From<CullFace> for u32 {
    fn from(value: CullFace) -> Self {
        match value {
            CullFace::Front => glow::FRONT,
            CullFace::Back => glow::BACK,
            CullFace::FrontAndBack => glow::FRONT_AND_BACK,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolygonMode {
    Fill,
    Line,
    Point,
}

impl From<PolygonMode> for u32 {
    fn from(value: PolygonMode) -> Self {
        match value {
            PolygonMode::Fill => glow::FILL,
            PolygonMode::Line => glow::LINE,
            PolygonMode::Point => glow::POINT,
        }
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

    pub fn set_polygon_mode(&self, mode: PolygonMode) {
        unsafe {
            self.ctx.polygon_mode(glow::FRONT_AND_BACK, mode.into());
        }
    }

    pub fn set_color_mask(&self, r: bool, g: bool, b: bool, a: bool) {
        unsafe {
            self.ctx.color_mask(r, g, b, a);
        }
    }

    pub fn set_scissor_test(&self, enabled: bool) {
        unsafe {
            if enabled {
                self.ctx.enable(glow::SCISSOR_TEST);
            } else {
                self.ctx.disable(glow::SCISSOR_TEST);
            }
        }
    }

    pub fn set_scissor(&self, x: i32, y: i32, w: i32, h: i32) {
        unsafe {
            self.ctx.scissor(x, y, w, h);
        }
    }

    pub fn set_face_culling(&self, enabled: bool) {
        unsafe {
            if enabled {
                self.ctx.enable(glow::CULL_FACE);
            } else {
                self.ctx.disable(glow::CULL_FACE);
            }
        }
    }

    pub fn set_cull_face(&self, face: CullFace) {
        unsafe {
            self.ctx.cull_face(face.into());
        }
    }

    pub fn set_front_face(&self, front_face: FrontFace) {
        unsafe {
            self.ctx.front_face(front_face.into());
        }
    }

    pub fn set_blending(&self, enabled: bool) {
        unsafe {
            if enabled {
                self.ctx.enable(glow::BLEND);
            } else {
                self.ctx.disable(glow::BLEND);
            }
        }
    }

    pub fn set_blend_func(&self, src: BlendFactor, dst: BlendFactor) {
        unsafe {
            self.ctx.blend_func(src.into(), dst.into());
        }
    }

    pub fn set_blend_func_separate(
        &self,
        src_rgb: BlendFactor,
        dst_rgb: BlendFactor,
        src_alpha: BlendFactor,
        dst_alpha: BlendFactor,
    ) {
        unsafe {
            self.ctx.blend_func_separate(
                src_rgb.into(),
                dst_rgb.into(),
                src_alpha.into(),
                dst_alpha.into(),
            );
        }
    }

    pub fn set_blend_equation(&self, equation: BlendEquation) {
        unsafe {
            self.ctx.blend_equation(equation.into());
        }
    }

    pub fn set_blend_equation_separate(&self, rgb: BlendEquation, alpha: BlendEquation) {
        unsafe {
            self.ctx.blend_equation_separate(rgb.into(), alpha.into());
        }
    }

    pub fn set_depth_test(&self, enabled: bool) {
        unsafe {
            if enabled {
                self.ctx.enable(glow::DEPTH_TEST);
            } else {
                self.ctx.disable(glow::DEPTH_TEST);
            }
        }
    }

    pub fn set_depth_write(&self, enabled: bool) {
        unsafe {
            self.ctx.depth_mask(enabled);
        }
    }

    pub fn set_depth_func(&self, func: DepthFunc) {
        unsafe {
            self.ctx.depth_func(func.into());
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
