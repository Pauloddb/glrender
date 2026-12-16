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
    InvalidBindingIndex,
    InvalidAttributeLocation,
    InvalidAttributeOffset,
    InvalidStride,
    InvalidOffset,
    ContextMismatch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexType {
    UByte,
    UShort,
    UInt,
}

impl From<IndexType> for u32 {
    fn from(value: IndexType) -> Self {
        match value {
            IndexType::UByte => glow::UNSIGNED_BYTE,
            IndexType::UShort => glow::UNSIGNED_SHORT,
            IndexType::UInt => glow::UNSIGNED_INT,
        }
    }
}

#[derive(Debug)]
pub struct VertexArray<'ctx, 'buffer> {
    pub(crate) ctx: &'ctx glow::Context,
    id: glow::VertexArray,
    buffers: Vec<Option<&'buffer Buffer<'ctx>>>,
    element_buffer: Option<(&'buffer Buffer<'ctx>, IndexType)>,
    max_bindings: u32,
    max_attributes: u32,
    max_relative_offset: u32,
    max_stride: usize,
}

impl<'ctx, 'buffer> VertexArray<'ctx, 'buffer> {
    pub fn new(ctx: &'ctx glow::Context) -> Result<Self, String> {
        let id = unsafe { ctx.create_named_vertex_array()? };

        let (max_bindings, max_attributes, max_relative_offset, max_stride) = unsafe {
            (
                ctx.get_parameter_i32(glow::MAX_VERTEX_ATTRIB_BINDINGS) as u32,
                ctx.get_parameter_i32(glow::MAX_VERTEX_ATTRIBS) as u32,
                ctx.get_parameter_i32(glow::MAX_VERTEX_ATTRIB_RELATIVE_OFFSET) as u32,
                ctx.get_parameter_i32(glow::MAX_VERTEX_ATTRIB_STRIDE) as usize,
            )
        };

        Ok(Self {
            ctx,
            id,
            buffers: Vec::new(),
            element_buffer: None,
            max_bindings,
            max_attributes,
            max_relative_offset,
            max_stride,
        })
    }

    pub(crate) fn index_type(&self) -> Option<IndexType> {
        self.element_buffer.map(|(_, index_type)| index_type)
    }

    pub(crate) fn bind(&self) {
        unsafe {
            self.ctx.bind_vertex_array(Some(self.id));
        }
    }

    pub fn set_vertex_buffer(
        &mut self,
        bind_idx: u32,
        buffer: &'buffer Buffer<'ctx>,
        stride: usize,
        offset: usize,
    ) -> Result<(), VertexArrayError> {
        if buffer.target != BufferTarget::Array {
            return Err(VertexArrayError::InvalidBufferTarget);
        }

        if !std::ptr::eq(self.ctx, buffer.ctx) {
            return Err(VertexArrayError::ContextMismatch);
        }

        if bind_idx >= self.max_bindings {
            return Err(VertexArrayError::InvalidBindingIndex);
        }

        if stride > self.max_stride {
            return Err(VertexArrayError::InvalidStride);
        }

        let stride = i32::try_from(stride).map_err(|_| VertexArrayError::InvalidStride)?;

        let offset = i32::try_from(offset).map_err(|_| VertexArrayError::InvalidOffset)?;

        let index = bind_idx as usize;

        if self.buffers.len() <= index {
            self.buffers.resize(index + 1, None);
        }

        unsafe {
            self.ctx
                .vertex_array_vertex_buffer(self.id, bind_idx, Some(buffer.id), offset, stride);
        }

        self.buffers[index] = Some(buffer);

        Ok(())
    }

    pub fn set_element_buffer(
        &mut self,
        buffer: &'buffer Buffer<'ctx>,
        index_type: IndexType,
    ) -> Result<(), VertexArrayError> {
        if buffer.target != BufferTarget::ElementArray {
            return Err(VertexArrayError::InvalidBufferTarget);
        }

        if !std::ptr::eq(self.ctx, buffer.ctx) {
            return Err(VertexArrayError::ContextMismatch);
        }

        unsafe {
            self.ctx
                .vertex_array_element_buffer(self.id, Some(buffer.id));
        }

        self.element_buffer = Some((buffer, index_type));

        Ok(())
    }

    pub fn set_attribute(
        &self,
        location: u32,
        bind_idx: u32,
        format: VertexAttributeFormat,
    ) -> Result<(), VertexArrayError> {
        if location >= self.max_attributes {
            return Err(VertexArrayError::InvalidAttributeLocation);
        }

        if bind_idx >= self.max_bindings {
            return Err(VertexArrayError::InvalidBindingIndex);
        }

        let offset = u32::try_from(format.rel_offset)
            .map_err(|_| VertexArrayError::InvalidAttributeOffset)?;

        if offset > self.max_relative_offset {
            return Err(VertexArrayError::InvalidAttributeOffset);
        }

        let size = format.components as i32;
        let data_type = format.comp_type.into();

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

        Ok(())
    }

    pub fn set_binding_divisor(&self, bind_idx: u32, divisor: u32) -> Result<(), VertexArrayError> {
        if bind_idx >= self.max_bindings {
            return Err(VertexArrayError::InvalidBindingIndex);
        }

        self.bind();

        unsafe {
            self.ctx.vertex_binding_divisor(bind_idx, divisor);
        }

        Ok(())
    }
}

impl<'ctx, 'buffer> Drop for VertexArray<'ctx, 'buffer> {
    fn drop(&mut self) {
        unsafe {
            self.ctx.delete_vertex_array(self.id);
        }
    }
}
