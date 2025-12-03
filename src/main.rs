use pixels::{Pixels, SurfaceTexture};
use winit::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};

// Import modules from the other files
mod network;
mod html;
mod document;
mod style;
mod layout;
mod paint;

fn main() {

    let html_content = network::pull("http://google.com");
    let tokens = html::tokenize(&html_content);
    let root_node = document::build(tokens);

    let style_map = style::compute(&root_node);

    let event_loop = EventLoop::new();

    let window = WindowBuilder::new()
        .with_title("Photon")
        .with_inner_size(LogicalSize::new(800.0, 600.0))
        .build(&event_loop)
        .expect("Failed to create window");

    let size = window.inner_size();
    let width = size.width;
    let height = size.height;

    let surface = SurfaceTexture::new(width, height, &window);
    let mut pixels = Pixels::new(width, height, surface)
        .expect("Failed to create Pixels instance");
    
    let layout_boxes = layout::make(&root_node, &style_map, width as f32, height as f32);

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => *control_flow = ControlFlow::Exit,
                WindowEvent::Resized(new_size) => {
                    pixels.resize_surface(new_size.width, new_size.height).unwrap();
                }
                WindowEvent::ScaleFactorChanged { new_inner_size, .. } => {
                    pixels.resize_surface(new_inner_size.width, new_inner_size.height).unwrap();
                }
                _ => {}
            },
            Event::RedrawRequested(_) => {
                let frame = pixels.frame_mut();
                paint::draw(frame, &layout_boxes, width, height);

                if pixels.render().is_err() {
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::MainEventsCleared => {
                window.request_redraw();
            }
            _ => {}
        }
    });
}