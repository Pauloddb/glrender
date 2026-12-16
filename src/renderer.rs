use crate::resources::{mesh::Mesh, program::Program};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RendererError {
    NoProgramBound,
}

#[derive(Debug)]
pub struct Renderer<'ctx> {
    program: Option<&'ctx Program<'ctx>>,
}

impl<'ctx> Renderer<'ctx> {
    pub fn new() -> Self {
        Self { program: None }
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
