use std::cell::Cell;

use glow::HasContext;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferTarget {
    Array,
    ElementArray,
}

impl From<BufferTarget> for u32 {
    fn from(target: BufferTarget) -> Self {
        match target {
            BufferTarget::Array => glow::ARRAY_BUFFER,
            BufferTarget::ElementArray => glow::ELEMENT_ARRAY_BUFFER,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferUsage {
    StaticDraw,
    DynamicDraw,
    StreamDraw,
}

impl From<BufferUsage> for u32 {
    fn from(target: BufferUsage) -> Self {
        match target {
            BufferUsage::StaticDraw => glow::STATIC_DRAW,
            BufferUsage::DynamicDraw => glow::DYNAMIC_DRAW,
            BufferUsage::StreamDraw => glow::STREAM_DRAW,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BufferError {
    OutOfBounds,
}

#[derive(Debug)]
pub struct Buffer<'ctx> {
    pub(crate) ctx: &'ctx glow::Context,
    pub(crate) id: glow::NativeBuffer,
    pub(crate) target: BufferTarget,
    size: Cell<usize>,
}

impl<'ctx> Buffer<'ctx> {
    pub fn new(ctx: &'ctx glow::Context, target: BufferTarget) -> Result<Self, String> {
        let id = unsafe { ctx.create_named_buffer()? };

        Ok(Self {
            ctx,
            id,
            target,
            size: Cell::new(0),
        })
    }

    pub fn set_data<T: bytemuck::Pod>(&self, data: &[T], usage: BufferUsage) {
        let bytes: &[u8] = bytemuck::cast_slice(data);

        self.size.set(bytes.len());

        unsafe {
            self.ctx
                .named_buffer_data_u8_slice(self.id, bytes, usage.into());
        }
    }

    pub fn update_data<T: bytemuck::Pod>(
        &self,
        offset: usize,
        data: &[T],
    ) -> Result<(), BufferError> {
        let bytes: &[u8] = bytemuck::cast_slice(data);

        if offset > self.size.get() || bytes.len() > self.size.get() - offset {
            return Err(BufferError::OutOfBounds);
        }

        unsafe {
            self.ctx
                .named_buffer_sub_data_u8_slice(self.id, offset as i32, bytes);
        }

        Ok(())
    }
}

impl<'ctx> Drop for Buffer<'ctx> {
    fn drop(&mut self) {
        unsafe {
            self.ctx.delete_buffer(self.id);
        }
    }
}
