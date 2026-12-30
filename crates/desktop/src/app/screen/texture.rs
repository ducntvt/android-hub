//! Experimental direct RGBA upload. Keep the normal canvas as the fallback.
use super::{Message, Screen, State};
use crate::app::rgba::round_corners;
use crate::app::workspace::FRAME;
use iced::{
    Element, Rectangle,
    advanced::{Shell, image},
    mouse,
    widget::{
        Shader, canvas, container,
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

/// Only the presentation buffer gets a mask. Android screenshots and touch
/// coordinates retain the full rectangular image.
pub(in crate::app) fn frame_image(
    mut frame: android_hub_infrastructure::display::Frame,
) -> image::Handle {
    if !(enabled() && supported(frame.width, frame.height, frame.pixels.len())) {
        round_corners(
            &mut frame.pixels,
            frame.width as usize,
            frame.height as usize,
            super::radius(frame.width as f32, frame.height as f32),
        );
    }
    image::Handle::from_rgba(frame.width, frame.height, frame.pixels)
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
        // Iced truncates the primitive origin and size separately for clipping.
        // Include the focus ring in the primitive so the clip cannot cut a
        // fractional pixel off the right or bottom of the guest.
        Shader::new(Live(screen))
            .width(width + FRAME)
            .height(height + FRAME)
            .into()
    } else {
        container(canvas(screen).width(width).height(height))
            .padding(FRAME / 2.)
            .into()
    }
}

fn guest_bounds(bounds: Rectangle) -> Rectangle {
    bounds.shrink(FRAME / 2.)
}

fn pixel_bounds(bounds: Rectangle, scale: f32) -> Rectangle {
    // Snap opposing edges, not the size. This keeps the image centered even
    // when the slot starts between physical pixels.
    let r = guest_bounds(bounds) * scale;
    let x = r.x.round();
    let y = r.y.round();
    Rectangle {
        x,
        y,
        width: (r.x + r.width).round() - x,
        height: (r.y + r.height).round() - y,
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
        canvas::Program::update(
            &self.0,
            &mut state.input,
            event,
            guest_bounds(bounds),
            cursor,
        )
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
                targets: &[Some(wgpu::ColorTargetState {
                    format: target,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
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
    rect: Rectangle,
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
            rect: Rectangle::default(),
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
        let rect = pixel_bounds(*bounds, viewport.scale_factor() as f32);
        surface.rect = rect;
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
        let Some(clip) = surface
            .rect
            .intersection(&Rectangle {
                x: clip.x as f32,
                y: clip.y as f32,
                width: clip.width as f32,
                height: clip.height as f32,
            })
            .and_then(Rectangle::snap)
        else {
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
    fn presentation_mask_is_symmetric_and_keeps_the_center_and_edges_intact() {
        for (w, h) in [(300, 600), (600, 300)] {
            let mut pixels = vec![255; w * h * 4];
            round_corners(&mut pixels, w, h, super::super::radius(w as f32, h as f32));
            let alpha = |x: usize, y: usize| pixels[(y * w + x) * 4 + 3];
            for x in [0, w - 1] {
                for y in [0, h - 1] {
                    assert_eq!(alpha(x, y), 0);
                }
                assert_eq!(alpha(x, h / 2), 255);
            }
            assert_eq!(alpha(w / 2, 0), 255);
            assert_eq!(alpha(w / 2, h / 2), 255);
            assert!(pixels.chunks_exact(4).any(|px| (1..255).contains(&px[3])));
        }
    }

    #[test]
    fn opposite_edges_round_independently_in_portrait_and_landscape() {
        for scale in [1., 1.25, 1.5, 2., 3.] {
            for (width, height) in [(358.875, 638.), (638., 358.875)] {
                let outer = Rectangle::new(
                    Point::new(47.75, 16.75),
                    Size::new(width + FRAME, height + FRAME),
                );
                let guest = pixel_bounds(outer, scale);
                let left = guest.x - outer.x * scale;
                let right = (outer.x + outer.width) * scale - guest.x - guest.width;
                let top = guest.y - outer.y * scale;
                let bottom = (outer.y + outer.height) * scale - guest.y - guest.height;
                for edge in [left, right, top, bottom] {
                    assert!((edge - 2. * scale).abs() <= 0.5);
                }
                assert!((guest.width - width * scale).abs() <= 1.);
                assert!((guest.height - height * scale).abs() <= 1.);
            }
        }
    }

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
        let press = shader::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
        let mut edge_state = LiveState::default();
        let edge = |x, state: &mut LiveState| {
            live.update(
                state,
                press.clone(),
                Rectangle::new(Point::new(50., 10.), Size::new(200., 400.)),
                mouse::Cursor::Available(Point::new(x, 12.)),
                &mut Shell::new(&mut Vec::new()),
            )
            .1
        };
        assert!(edge(51., &mut edge_state).is_none());
        assert!(matches!(
            edge(52., &mut edge_state),
            Some(Message::DeviceInput(
                _,
                _,
                _,
                Input::Mouse {
                    x: 0,
                    y: 0,
                    down: true
                }
            ))
        ));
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
        assert!(matches!(send(&live, enter.clone()),Some(Message::HostKey(_,3,8,k)) if k=="Enter"));
        live.0.generation = Some(9);
        assert!(send(&live, enter).is_none());
    }
}
