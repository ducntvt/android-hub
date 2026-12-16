//! Experimental direct RGBA upload. Keep the normal canvas as the fallback.
use super::{Message, Screen, State};
use iced::{
    Element, Rectangle,
    advanced::{Shell, image},
    mouse,
    widget::{
        Shader, canvas,
        shader::{self, Viewport, wgpu},
    },
};
use std::sync::{Arc, Mutex, OnceLock};

fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        cfg!(debug_assertions) && std::env::var("ANDROID_HUB_DIRECT_TEXTURE").as_deref() == Ok("1")
    })
}

// Iced can request downlevel device limits (2048 pixels per texture edge).
fn supported(width: u32, height: u32, len: usize) -> bool {
    (1..=2048).contains(&width)
        && (1..=2048).contains(&height)
        && len == (width * height * 4) as usize
}

pub(in crate::app) fn display(screen: Screen<'_>, width: f32, height: f32) -> Element<'_, Message> {
    if enabled()
        && let image::Handle::Rgba {
            width: w,
            height: h,
            pixels,
            ..
        } = screen.image
        && supported(*w, *h, pixels.len())
    {
        Shader::new(Live(screen)).width(width).height(height).into()
    } else {
        canvas(screen).width(width).height(height).into()
    }
}

struct Live<'a>(Screen<'a>);
#[derive(Default)]
struct LiveState {
    input: State,
    surface: Arc<Mutex<Option<Surface>>>,
}

impl shader::Program<Message> for Live<'_> {
    type State = LiveState;
    type Primitive = Frame;
    fn update(
        &self,
        state: &mut LiveState,
        event: shader::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
        _: &mut Shell<'_, Message>,
    ) -> (iced::event::Status, Option<Message>) {
        let event = match event {
            shader::Event::Mouse(e) => canvas::Event::Mouse(e),
            shader::Event::Keyboard(e) => canvas::Event::Keyboard(e),
            _ => return (iced::event::Status::Ignored, None),
        };
        canvas::Program::update(&self.0, &mut state.input, event, bounds, cursor)
    }
    fn draw(&self, state: &LiveState, _: mouse::Cursor, _: Rectangle) -> Frame {
        Frame {
            handle: self.0.image.clone(),
            surface: state.surface.clone(),
        }
    }
}

#[derive(Debug)]
struct Frame {
    handle: image::Handle,
    surface: Arc<Mutex<Option<Surface>>>,
}

struct Pipeline {
    render: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    target: wgpu::TextureFormat,
    device_key: Arc<()>,
}

impl Pipeline {
    fn new(device: &wgpu::Device, target: wgpu::TextureFormat) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Hub display"),
            source: wgpu::ShaderSource::Wgsl(include_str!("texture.wgsl").into()),
        });
        let render = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Hub display"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: "vertex",
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: "fragment",
                targets: &[Some(target.into())],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Self {
            render,
            sampler,
            target,
            device_key: Arc::new(()),
        }
    }
}

// The widget owns its resources. Closing a slot drops its texture even if
// there are no more display primitives to prepare in this renderer.
#[derive(Debug)]
struct Surface {
    key: Arc<()>,
    texture: wgpu::Texture,
    bounds: wgpu::Buffer,
    group: wgpu::BindGroup,
    uploaded: Option<image::Id>,
}

impl Surface {
    fn new(device: &wgpu::Device, pipeline: &Pipeline, size: wgpu::Extent3d) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Hub RGBA"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: if pipeline.target.is_srgb() {
                wgpu::TextureFormat::Rgba8UnormSrgb
            } else {
                wgpu::TextureFormat::Rgba8Unorm
            },
            usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let bounds = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Hub display bounds"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let view = texture.create_view(&Default::default());
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Hub display"),
            layout: &pipeline.render.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&pipeline.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: bounds.as_entire_binding(),
                },
            ],
        });
        Self {
            key: pipeline.device_key.clone(),
            texture,
            bounds,
            group,
            uploaded: None,
        }
    }
}

impl shader::Primitive for Frame {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        storage: &mut shader::Storage,
        bounds: &Rectangle,
        viewport: &Viewport,
    ) {
        let image::Handle::Rgba {
            id,
            width,
            height,
            pixels,
        } = &self.handle
        else {
            return;
        };
        if storage.get::<Pipeline>().is_none_or(|p| p.target != format) {
            storage.store(Pipeline::new(device, format));
        }
        let pipeline = storage.get::<Pipeline>().unwrap();
        let size = wgpu::Extent3d {
            width: *width,
            height: *height,
            depth_or_array_layers: 1,
        };
        let mut slot = self.surface.lock().unwrap();
        if slot
            .as_ref()
            .is_some_and(|s| s.texture.size() != size || !Arc::ptr_eq(&s.key, &pipeline.device_key))
        {
            *slot = None;
        }
        let surface = slot.get_or_insert_with(|| Surface::new(device, pipeline, size));
        if surface.uploaded != Some(*id) {
            queue.write_texture(
                surface.texture.as_image_copy(),
                pixels,
                wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(*width * 4),
                    rows_per_image: None,
                },
                size,
            );
            surface.uploaded = Some(*id);
        }
        let rect = *bounds * viewport.scale_factor() as f32;
        let bytes = [rect.x, rect.y, rect.width, rect.height].map(f32::to_le_bytes);
        queue.write_buffer(&surface.bounds, 0, bytes.as_flattened());
    }

    fn render(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        storage: &shader::Storage,
        target: &wgpu::TextureView,
        clip: &Rectangle<u32>,
    ) {
        let slot = self.surface.lock().unwrap();
        let (Some(surface), Some(pipeline)) = (slot.as_ref(), storage.get::<Pipeline>()) else {
            return;
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Hub display"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });
        pass.set_scissor_rect(clip.x, clip.y, clip.width, clip.height);
        pass.set_pipeline(&pipeline.render);
        pass.set_bind_group(0, &surface.group, &[]);
        pass.draw(0..3, 0..1);
    }
}

#[cfg(test)]
mod tests {
    use super::super::Input;
    use super::*;
    use iced::{Point, Size, keyboard, widget::shader::Program};

    #[test]
    fn direct_upload_requires_complete_rgba_within_device_limits() {
        assert!(supported(1080, 2048, 1080 * 2048 * 4));
        assert!(supported(2048, 1080, 1080 * 2048 * 4));
        assert!(!supported(2049, 1, 2049 * 4));
        assert!(!supported(0, 1, 0));
        assert!(!supported(1, 1, 3));
        assert!(!supported(u32::MAX, u32::MAX, 4));
    }

    #[test]
    fn shader_routes_input_to_the_current_session() {
        let image = image::Handle::from_rgba(1, 1, vec![0; 4]);
        let mut live = Live(Screen {
            id: "slot",
            image: &image,
            width: 800,
            height: 1600,
            rotation: 0,
            epoch: 3,
            generation: Some(8),
            focused: true,
        });
        let mut state = LiveState::default();
        let mut send = |live: &Live<'_>, event| {
            live.update(
                &mut state,
                event,
                Rectangle::new(Point::new(50., 10.), Size::new(200., 400.)),
                mouse::Cursor::Available(Point::new(150., 210.)),
                &mut Shell::new(&mut Vec::new()),
            )
            .1
        };
        for down in [true, false] {
            let event = if down {
                mouse::Event::ButtonPressed(mouse::Button::Left)
            } else {
                mouse::Event::ButtonReleased(mouse::Button::Left)
            };
            assert!(matches!(send(&live, shader::Event::Mouse(event)),
                Some(Message::DeviceInput(id, 3, Some(8), Input::Mouse {x:400, y:800, down:d})) if id == "slot" && d == down));
        }
        let key = keyboard::Key::Named(keyboard::key::Named::Enter);
        let enter = shader::Event::Keyboard(keyboard::Event::KeyPressed {
            modified_key: key.clone(),
            key,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::Enter),
            location: keyboard::Location::Standard,
        });
        assert!(
            matches!(send(&live, enter.clone()),Some(Message::DeviceInput(_,3,Some(8),Input::Key(k))) if k=="Enter")
        );
        live.0.generation = Some(9);
        assert!(send(&live, enter).is_none());
    }
}
