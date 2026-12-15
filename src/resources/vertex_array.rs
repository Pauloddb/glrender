use glow::HasContext;

use crate::resources::buffer::{Buffer, BufferTarget};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttributeType {
    Float,
    Double,
    Byte,
    UnsignedByte,
    Short,
    UnsignedShort,
    Int,
    UnsignedInt,
}

impl From<AttributeType> for u32 {
    fn from(value: AttributeType) -> Self {
        match value {
            AttributeType::Float => glow::FLOAT,
            AttributeType::Double => glow::DOUBLE,
            AttributeType::Byte => glow::BYTE,
            AttributeType::UnsignedByte => glow::UNSIGNED_BYTE,
            AttributeType::Short => glow::SHORT,
            AttributeType::UnsignedShort => glow::UNSIGNED_SHORT,
            AttributeType::Int => glow::INT,
            AttributeType::UnsignedInt => glow::UNSIGNED_INT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttributeInterpretation {
    Float,
    Integer,
    Double,
}

#[derive(Debug, Clone)]
pub struct VertexAttributeFormat {
    components: usize,
    comp_type: AttributeType,
    interpretation: AttributeInterpretation,
    rel_offset: usize,
    normalized: bool,
}

impl VertexAttributeFormat {
    pub fn new(
        components: usize,
        comp_type: AttributeType,
        interpretation: AttributeInterpretation,
        rel_offset: usize,
        normalized: bool,
    ) -> Result<Self, AttributeFormatError> {
        let format = Self {
            components,
            comp_type,
            interpretation,
            rel_offset,
            normalized,
        };

        format.validate()?;
        Ok(format)
    }

    fn validate(&self) -> Result<(), AttributeFormatError> {
        if !(1..=4).contains(&self.components) {
            return Err(AttributeFormatError::InvalidComponentCount);
        }

        let is_integer = matches!(
            self.comp_type,
            AttributeType::Byte
                | AttributeType::UnsignedByte
                | AttributeType::Short
                | AttributeType::UnsignedShort
                | AttributeType::Int
                | AttributeType::UnsignedInt
        );

        match self.interpretation {
            AttributeInterpretation::Float => {
                if self.normalized && !is_integer {
                    return Err(AttributeFormatError::InvalidNormalization);
                }
            }
            AttributeInterpretation::Integer => {
                if !is_integer {
                    return Err(AttributeFormatError::InvalidTypeInterpretation);
                }

                if self.normalized {
                    return Err(AttributeFormatError::InvalidNormalization);
                }
            }
            AttributeInterpretation::Double => {
                if self.comp_type != AttributeType::Double {
                    return Err(AttributeFormatError::InvalidTypeInterpretation);
                }

                if self.normalized {
                    return Err(AttributeFormatError::InvalidNormalization);
                }
            }
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttributeFormatError {
    InvalidComponentCount,
    InvalidTypeInterpretation,
    InvalidNormalization,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VertexArrayError {
    InvalidBufferTarget,
}

#[derive(Debug)]
pub struct VertexArray<'ctx> {
    ctx: &'ctx glow::Context,
    id: glow::VertexArray,
}

impl<'ctx> VertexArray<'ctx> {
    pub fn new(ctx: &'ctx glow::Context) -> Result<Self, String> {
        let id = unsafe { ctx.create_vertex_array()? };

        Ok(Self { ctx, id })
    }

    pub(crate) fn bind(&self) {
        unsafe {
            self.ctx.bind_vertex_array(Some(self.id));
        }
    }

    pub fn set_vertex_buffer(
        &self,
        bind_idx: u32,
        buffer: &Buffer,
        stride: usize,
        offset: usize,
    ) -> Result<(), VertexArrayError> {
        if buffer.target != BufferTarget::Array {
            return Err(VertexArrayError::InvalidBufferTarget);
        }

        unsafe {
            self.ctx.vertex_array_vertex_buffer(
                self.id,
                bind_idx,
                Some(buffer.id),
                offset as i32,
                stride as i32,
            );
        }

        Ok(())
    }

    pub fn set_element_buffer(&self, buffer: &Buffer) -> Result<(), VertexArrayError> {
        if buffer.target != BufferTarget::ElementArray {
            return Err(VertexArrayError::InvalidBufferTarget);
        }

        unsafe {
            self.ctx
                .vertex_array_element_buffer(self.id, Some(buffer.id));
        }

        Ok(())
    }

    pub fn set_attribute(&self, location: u32, bind_idx: u32, format: VertexAttributeFormat) {
        let size = format.components as i32;
        let data_type = format.comp_type.into();
        let offset = format.rel_offset as u32;

        unsafe {
            match format.interpretation {
                AttributeInterpretation::Float => {
                    self.ctx.vertex_array_attrib_format_f32(
                        self.id,
                        location,
                        size,
                        data_type,
                        format.normalized,
                        offset,
                    );
                }
                AttributeInterpretation::Integer => {
                    self.ctx
                        .vertex_array_attrib_format_i32(self.id, location, size, data_type, offset);
                }
                AttributeInterpretation::Double => {
                    self.ctx
                        .vertex_array_attrib_format_f64(self.id, location, size, data_type, offset);
                }
            }

            self.ctx
                .vertex_array_attrib_binding_f32(self.id, location, bind_idx);

            self.ctx.enable_vertex_array_attrib(self.id, location);
        }
    }

    pub fn set_binding_divisor(&self, bind_idx: u32, divisor: u32) {
        self.bind();

        unsafe {
            self.ctx.vertex_binding_divisor(bind_idx, divisor);
        }
    }
}

impl<'ctx> Drop for VertexArray<'ctx> {
    fn drop(&mut self) {
        unsafe {
            self.ctx.delete_vertex_array(self.id);
        }
    }
}
