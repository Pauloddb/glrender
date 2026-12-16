use glow::HasContext;

use crate::resources::shader::{Shader, ShaderType};

#[derive(Debug)]
pub enum UniformError {
    TypeMismatch {
        expected: UniformType,
        found: UniformType,
    },
    UnsupportedType(u32),
    NotFound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UniformType {
    Float,
    Vec2,
    Vec3,
    Vec4,
    Mat3,
    Mat4,
    Int,
}

impl From<UniformType> for u32 {
    fn from(value: UniformType) -> Self {
        match value {
            UniformType::Float => glow::FLOAT,
            UniformType::Vec2 => glow::FLOAT_VEC2,
            UniformType::Vec3 => glow::FLOAT_VEC3,
            UniformType::Vec4 => glow::FLOAT_VEC4,
            UniformType::Mat3 => glow::FLOAT_MAT3,
            UniformType::Mat4 => glow::FLOAT_MAT4,
            UniformType::Int => glow::INT,
        }
    }
}

impl TryFrom<u32> for UniformType {
    type Error = u32;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        match value {
            glow::FLOAT => Ok(Self::Float),
            glow::FLOAT_VEC2 => Ok(Self::Vec2),
            glow::FLOAT_VEC3 => Ok(Self::Vec3),
            glow::FLOAT_VEC4 => Ok(Self::Vec4),
            glow::FLOAT_MAT3 => Ok(Self::Mat3),
            glow::FLOAT_MAT4 => Ok(Self::Mat4),
            glow::INT => Ok(Self::Int),
            _ => Err(value),
        }
    }
}

#[derive(Debug, Clone)]
pub struct UniformLocation<'program, 'ctx> {
    program: &'program Program<'ctx>,
    id: glow::NativeUniformLocation,
    utype: UniformType,
}

impl<'program, 'ctx> UniformLocation<'program, 'ctx> {
    fn check_type(&self, expected: UniformType) -> Result<(), UniformError> {
        if self.utype != expected {
            return Err(UniformError::TypeMismatch {
                expected,
                found: self.utype,
            });
        }

        Ok(())
    }

    pub fn set_f32(&self, value: f32) -> Result<(), UniformError> {
        self.check_type(UniformType::Float)?;

        unsafe {
            self.program
                .ctx
                .program_uniform_1_f32(self.program.id, Some(&self.id), value);
        }

        Ok(())
    }

    pub fn set_vec2(&self, value: [f32; 2]) -> Result<(), UniformError> {
        self.check_type(UniformType::Vec2)?;

        unsafe {
            self.program.ctx.program_uniform_2_f32(
                self.program.id,
                Some(&self.id),
                value[0],
                value[1],
            );
        }

        Ok(())
    }

    pub fn set_vec3(&self, value: [f32; 3]) -> Result<(), UniformError> {
        self.check_type(UniformType::Vec3)?;

        unsafe {
            self.program.ctx.program_uniform_3_f32(
                self.program.id,
                Some(&self.id),
                value[0],
                value[1],
                value[2],
            );
        }

        Ok(())
    }

    pub fn set_vec4(&self, value: [f32; 4]) -> Result<(), UniformError> {
        self.check_type(UniformType::Vec4)?;

        unsafe {
            self.program.ctx.program_uniform_4_f32(
                self.program.id,
                Some(&self.id),
                value[0],
                value[1],
                value[2],
                value[3],
            );
        }

        Ok(())
    }

    pub fn set_mat3(&self, value: &[f32; 9]) -> Result<(), UniformError> {
        self.check_type(UniformType::Mat3)?;

        unsafe {
            self.program.ctx.program_uniform_matrix_3_f32_slice(
                self.program.id,
                Some(&self.id),
                false,
                value,
            );
        }

        Ok(())
    }

    pub fn set_mat4(&self, value: &[f32; 16]) -> Result<(), UniformError> {
        self.check_type(UniformType::Mat4)?;

        unsafe {
            self.program.ctx.program_uniform_matrix_4_f32_slice(
                self.program.id,
                Some(&self.id),
                false,
                value,
            );
        }

        Ok(())
    }

    pub fn set_i32(&self, value: i32) -> Result<(), UniformError> {
        self.check_type(UniformType::Int)?;

        unsafe {
            self.program
                .ctx
                .program_uniform_1_i32(self.program.id, Some(&self.id), value);
        }

        Ok(())
    }
}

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

    pub fn get_uniform_location(
        &self,
        name: &str,
    ) -> Result<UniformLocation<'_, '_>, UniformError> {
        unsafe {
            let location = self
                .ctx
                .get_uniform_location(self.id, name)
                .ok_or(UniformError::NotFound)?;

            let uniform = (0..self.ctx.get_active_uniforms(self.id))
                .find_map(|i| self.ctx.get_active_uniform(self.id, i))
                .filter(|uniform| uniform.name == name)
                .unwrap();

            let utype =
                UniformType::try_from(uniform.utype).map_err(UniformError::UnsupportedType)?;

            Ok(UniformLocation {
                program: self,
                id: location,
                utype,
            })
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
