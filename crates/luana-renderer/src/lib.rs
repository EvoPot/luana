use std::ptr::null;

use sdl2::{
    EventPump, Sdl, VideoSubsystem,
    event::Event,
    video::{GLContext, Window},
};

pub struct Renderer {
    _sdl: Sdl,
    _video: VideoSubsystem,
    _ctx: GLContext,
    window: Window,
    event_pump: EventPump,
    pub draw: DrawContext,
    pub events: Vec<Event>,
}

pub struct DrawContext {
    pub(crate) rgb_vertex: u32,
    pub(crate) rgb_vertices: Vec<RGBVertex>,
    pub(crate) layer: f32,
}

pub struct RGBVertex {
    pos: [f32; 2],
    col: [f32; 3],
    layer: f32,
}

impl DrawContext {
    pub fn init() -> Self {
        let rgb_vertex = unsafe {
            Self::upload_program(
                Self::upload_shader(
                    c"
                    precision mediump float;
                    attribute vec2 aPos;
                    attribute vec3 aCol;
                    attribute float aLayer;
                    varying vec3 vCol;
                    void main() {
                        gl_Position = vec4(aPos,aLayer,1.0);
                        vCol = aCol;
                    }
                ",
                    gl::VERTEX_SHADER,
                ),
                Self::upload_shader(
                    c"
                        precision mediump float;
                        varying vec3 vCol;
                        void main() {
                            gl_FragColor = vec4(vCol,1.0);
                        }
                    ",
                    gl::FRAGMENT_SHADER,
                ),
            )
        };
        let rgb_vertices = Vec::new();
        let layer = 0.;

        Self {
            rgb_vertex,
            rgb_vertices,
            layer,
        }
    }

    pub fn push_rgb_vertex(&mut self, pos: [f32; 2], col: [f32; 3]) {
        self.rgb_vertices.push(RGBVertex {
            pos,
            col,
            layer: self.layer,
        });
        self.layer += 0.01
    }

    pub(crate) unsafe fn rgb_vertex_attribptr(&mut self) {
        unsafe {
            let apos = gl::GetAttribLocation(self.rgb_vertex, c"aPos".as_ptr());
            let acol = gl::GetAttribLocation(self.rgb_vertex, c"aCol".as_ptr());
            let alayer = gl::GetAttribLocation(self.rgb_vertex, c"aLayer".as_ptr());
            gl::EnableVertexAttribArray(apos as u32);
            gl::EnableVertexAttribArray(acol as u32);
            gl::EnableVertexAttribArray(alayer as u32);
            let off = std::mem::offset_of!(RGBVertex, pos);
            gl::VertexAttribPointer(
                apos as u32,
                2,
                gl::FLOAT,
                gl::FALSE,
                std::mem::size_of::<RGBVertex>() as i32,
                off as *const _,
            );
            let off = std::mem::offset_of!(RGBVertex, col);
            gl::VertexAttribPointer(
                acol as u32,
                3,
                gl::FLOAT,
                gl::FALSE,
                std::mem::size_of::<RGBVertex>() as i32,
                off as *const _,
            );
            let off = std::mem::offset_of!(RGBVertex, layer);
            gl::VertexAttribPointer(
                alayer as u32,
                1,
                gl::FLOAT,
                gl::FALSE,
                std::mem::size_of::<RGBVertex>() as i32,
                off as *const _,
            );
        }
    }

    pub(crate) fn rgb_vertex_vbo(&mut self) -> u32 {
        unsafe {
            let mut vbo = 0;
            gl::GenBuffers(1, &mut vbo);
            gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
            gl::BufferData(
                gl::ARRAY_BUFFER,
                (self.rgb_vertices.len() * size_of::<RGBVertex>()) as isize,
                self.rgb_vertices.as_ptr() as *const _,
                gl::STATIC_DRAW,
            );
            vbo
        }
    }

    pub fn draw_all(&mut self) {
        unsafe {
            gl::ClearColor(0., 0., 0., 1.);
            gl::Clear(gl::COLOR_BUFFER_BIT);
            gl::UseProgram(self.rgb_vertex);
            let vbo = self.rgb_vertex_vbo();
            self.rgb_vertex_attribptr();
            gl::DrawArrays(gl::TRIANGLES, 0, self.rgb_vertices.len() as i32);
            gl::DeleteBuffers(1, &vbo);
            self.rgb_vertices.clear();

            self.layer = 0.;
        }
    }

    pub(crate) unsafe fn upload_program(vs: u32, fs: u32) -> u32 {
        unsafe {
            let out = gl::CreateProgram();
            gl::AttachShader(out, vs);
            gl::AttachShader(out, fs);
            gl::LinkProgram(out);
            out
        }
    }

    pub(crate) unsafe fn upload_shader(input: &'static std::ffi::CStr, ty: u32) -> u32 {
        unsafe {
            let out = gl::CreateShader(ty);
            gl::ShaderSource(out, 1, &input.as_ptr() as *const _, null());
            gl::CompileShader(out);
            out
        }
    }
}

impl Renderer {
    pub fn init() -> Self {
        let _sdl = sdl2::init().unwrap();
        let _video = _sdl.video().unwrap();
        let event_pump = _sdl.event_pump().unwrap();
        _video
            .gl_attr()
            .set_context_profile(sdl2::video::GLProfile::GLES);
        _video.gl_attr().set_context_version(2, 0);
        let window = _video
            .window("Luana App", 800, 600)
            .opengl()
            .build()
            .unwrap();
        let _ctx = window.gl_create_context().unwrap();
        gl::load_with(|s| _video.gl_get_proc_address(s) as *const _);
        let draw = DrawContext::init();
        let events = Vec::new();
        Self {
            _sdl,
            _video,
            _ctx,
            window,
            draw,
            event_pump,
            events,
        }
    }

    pub fn flush(&mut self) {
        self.window.gl_swap_window();
        self.events = self.event_pump.poll_iter().collect();
    }
}
