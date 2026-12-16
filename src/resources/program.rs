use glow::HasContext;

use crate::resources::shader::{Shader, ShaderType};

#[derive(Debug)]
pub enum ProgramError {
    Creation(String),
    Linking(String),
    InvalidVertexShader,
    InvalidFragmentShader,
    InvalidContext,
}

#[derive(Debug)]
pub struct Program<'ctx> {
    ctx: &'ctx glow::Context,
    id: glow::NativeProgram,
}

impl<'ctx> Program<'ctx> {
    pub fn new(
        ctx: &'ctx glow::Context,
        vertex_shader: Shader,
        fragment_shader: Shader,
    ) -> Result<Self, ProgramError> {
        if vertex_shader.stype != ShaderType::Vertex {
            return Err(ProgramError::InvalidVertexShader);
        }

        if fragment_shader.stype != ShaderType::Fragment {
            return Err(ProgramError::InvalidFragmentShader);
        }

        if !std::ptr::eq(ctx, fragment_shader.ctx) || !std::ptr::eq(ctx, vertex_shader.ctx) {
            return Err(ProgramError::InvalidContext);
        }

        let id = unsafe {
            let id = ctx.create_program().map_err(ProgramError::Creation)?;

            ctx.attach_shader(id, vertex_shader.id);
            ctx.attach_shader(id, fragment_shader.id);
            ctx.link_program(id);

            if !ctx.get_program_link_status(id) {
                let log = ctx.get_program_info_log(id);

                ctx.delete_program(id);

                return Err(ProgramError::Linking(log));
            }

            ctx.detach_shader(id, vertex_shader.id);
            ctx.detach_shader(id, fragment_shader.id);

            id
        };

        Ok(Self { ctx, id })
    }

    pub(crate) fn bind(&self) {
        unsafe {
            self.ctx.use_program(Some(self.id));
        }
    }

    pub(crate) fn unbind(&self) {
        unsafe {
            self.ctx.use_program(None);
        }
    }
}

impl<'ctx> Drop for Program<'ctx> {
    fn drop(&mut self) {
        unsafe {
            self.ctx.delete_program(self.id);
        }
    }
}
