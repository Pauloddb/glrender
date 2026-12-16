use glow::HasContext;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShaderType {
    Vertex,
    Fragment,
}

impl From<ShaderType> for u32 {
    fn from(value: ShaderType) -> Self {
        match value {
            ShaderType::Vertex => glow::VERTEX_SHADER,
            ShaderType::Fragment => glow::FRAGMENT_SHADER,
        }
    }
}

#[derive(Debug, Clone)]
pub enum ShaderError {
    Creation(String),
    Compilation(String),
}

#[derive(Debug)]
pub struct Shader<'ctx> {
    pub(crate) ctx: &'ctx glow::Context,
    pub(crate) id: glow::NativeShader,
    pub(crate) stype: ShaderType,
}

impl<'ctx> Shader<'ctx> {
    pub fn new(
        ctx: &'ctx glow::Context,
        shader_type: ShaderType,
        source: &str,
    ) -> Result<Self, ShaderError> {
        let id = unsafe {
            let id = ctx
                .create_shader(shader_type.into())
                .map_err(ShaderError::Creation)?;

            ctx.shader_source(id, source);
            ctx.compile_shader(id);

            if !ctx.get_shader_compile_status(id) {
                let log = ctx.get_shader_info_log(id);
                ctx.delete_shader(id);

                return Err(ShaderError::Compilation(log));
            }

            id
        };

        Ok(Self {
            ctx,
            id,
            stype: shader_type,
        })
    }
}

impl<'ctx> Drop for Shader<'ctx> {
    fn drop(&mut self) {
        unsafe {
            self.ctx.delete_shader(self.id);
        }
    }
}
