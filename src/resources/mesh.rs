use glow::HasContext;

use crate::resources::vertex_array::VertexArray;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Primitive {
    Points,
    Lines,
    LineStrip,
    LineLoop,
    Triangles,
    TriangleStrip,
    TriangleFan,
}

impl From<Primitive> for u32 {
    fn from(value: Primitive) -> Self {
        match value {
            Primitive::Points => glow::POINTS,
            Primitive::Lines => glow::LINES,
            Primitive::LineLoop => glow::LINE_LOOP,
            Primitive::LineStrip => glow::LINE_STRIP,
            Primitive::Triangles => glow::TRIANGLES,
            Primitive::TriangleStrip => glow::TRIANGLE_STRIP,
            Primitive::TriangleFan => glow::TRIANGLE_FAN,
        }
    }
}

#[derive(Debug)]
pub struct Mesh<'ctx, 'buffer> {
    vertex_array: VertexArray<'ctx, 'buffer>,
    primitive: Primitive,
    count: u32,
}

impl<'ctx, 'buffer> Mesh<'ctx, 'buffer> {
    pub fn new(vertex_array: VertexArray<'ctx, 'buffer>, primitive: Primitive, count: u32) -> Self {
        Self {
            vertex_array,
            primitive,
            count,
        }
    }

    pub(crate) fn draw(&self) {
        self.vertex_array.bind();

        unsafe {
            if let Some(index_type) = self.vertex_array.index_type() {
                self.vertex_array.ctx.draw_elements(
                    self.primitive.into(),
                    self.count as i32,
                    index_type.into(),
                    0,
                );
            } else {
                self.vertex_array
                    .ctx
                    .draw_arrays(self.primitive.into(), 0, self.count as i32);
            }
        }
    }
}
