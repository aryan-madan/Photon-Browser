use pixels::{Pixels, SurfaceTexture};
use winit::{
    dpi::LogicalSize,
    event::{Event, VirtualKeyCode, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use std::collections::HashMap;

mod network;
mod html;
mod document;
mod style;
mod layout;
mod paint;

const URL_BAR_HEIGHT: u32 = 36;

fn compute_layout(
    root: &document::Node, 
    style_map: &HashMap<String, HashMap<String, String>>, 
    width: u32, 
    height: u32
) -> Vec<layout::LayoutBox> {
    layout::make(root, style_map, width as f32, height as f32, URL_BAR_HEIGHT as f32)
}

fn load_page(url: &str, width: u32, height: u32) -> (String, document::Node, HashMap<String, HashMap<String, String>>, Vec<layout::LayoutBox>) {
    println!("Loading URL: {}", url);
    let html_content = network::pull(url);
    
    let tokens = html::tokenize(&html_content);
    let root_node = document::build(tokens);

    let style_map = style::compute(&root_node);
    
    let layout_boxes = compute_layout(&root_node, &style_map, width, height);

    (html_content, root_node, style_map, layout_boxes)
}

fn main() {

    let initial_url = "https://phet-dev.colorado.edu/html/build-an-atom/0.0.0-3/simple-text-only-test-page.html";

    let event_loop = EventLoop::new();

    let window = WindowBuilder::new()
        .with_title("Photon")
        .with_inner_size(LogicalSize::new(800.0, 600.0))
        .build(&event_loop)
        .expect("Failed to create window");

    let size = window.inner_size();
    let mut width = size.width;
    let mut height = size.height;

    let surface = SurfaceTexture::new(width, height, &window);
    let mut pixels = Pixels::new(width, height, surface)
        .expect("Failed to create Pixels instance");
    
    let mut current_url = initial_url.to_string();
    let mut input_buffer = current_url.clone();
    
    let (
        _, 
        mut root_node, 
        mut style_map, 
        mut layout_boxes
    ) = load_page(&current_url, width, height);


    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => *control_flow = ControlFlow::Exit,
                WindowEvent::Resized(new_size) => {
                    width = new_size.width;
                    height = new_size.height;
                    pixels.resize_surface(new_size.width, new_size.height).unwrap();
                    
                    layout_boxes = compute_layout(&root_node, &style_map, width, height);
                }
                
                WindowEvent::ReceivedCharacter(c) => {
                    if c.is_ascii_alphanumeric() || c.is_ascii_punctuation() || c == '/' || c == ':' || c == '.' || c == '-' {
                        input_buffer.push(c);
                        window.request_redraw();
                    }
                }
                WindowEvent::KeyboardInput { input, .. } => {
                    if let Some(keycode) = input.virtual_keycode {
                        match keycode {
                            VirtualKeyCode::Return => {

                                current_url = input_buffer.clone(); 
                                
                                let (
                                    _, 
                                    new_root, 
                                    new_style, 
                                    new_boxes
                                ) = load_page(&current_url, width, height);
                                
                                root_node = new_root;
                                style_map = new_style;
                                layout_boxes = new_boxes;
                                
                                window.request_redraw();
                            }
                            VirtualKeyCode::Back => {
                                input_buffer.pop();
                                window.request_redraw();
                            }
                            _ => {}
                        }
                    }
                }

                WindowEvent::ScaleFactorChanged { new_inner_size, .. } => {
                    width = new_inner_size.width;
                    height = new_inner_size.height;
                    pixels.resize_surface(new_inner_size.width, new_inner_size.height).unwrap();
                    
                    layout_boxes = compute_layout(&root_node, &style_map, width, height);
                }
                _ => {}
            },
            Event::RedrawRequested(_) => {
                let frame = pixels.frame_mut();
                
                paint::draw(frame, &layout_boxes, width, height, URL_BAR_HEIGHT, &input_buffer);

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