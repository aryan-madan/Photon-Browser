use pixels::{Pixels, SurfaceTexture};
use winit::{
    dpi::LogicalSize,
    event::{ElementState, Event, MouseButton, MouseScrollDelta, VirtualKeyCode, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
use std::collections::HashMap;

mod document;
mod html;
mod javascript;
mod layout;
mod network;
mod paint;
mod style;

const URL_BAR_HEIGHT: u32 = 40;

fn compute_layout(
    root: &document::Node,
    style_map: &HashMap<String, HashMap<String, String>>,
    width: u32,
    height: u32,
) -> Vec<layout::LayoutBox> {
    layout::make(root, style_map, width as f32, height as f32, URL_BAR_HEIGHT as f32)
}

// helper to recursively find and execute scripts
fn execute_scripts(node: &document::Node) {
    if node.name == "script" {
        if let Some(text_node) = node.children.iter().find(|c| c.name == "text") {
            println!("Found script! Executing...");
            javascript::run_script(&text_node.value);
        }
    }

    for child in &node.children {
        execute_scripts(child);
    }
}

// helper to find links at cursor position
fn find_link_at_position(
    x: f32,
    y: f32,
    layout_boxes: &[layout::LayoutBox],
    root: &document::Node,
) -> Option<String> {
    for layout_box in layout_boxes {
        if x >= layout_box.x
            && x <= layout_box.x + layout_box.width
            && y >= layout_box.y
            && y <= layout_box.y + layout_box.height
        {
            if let Some(url) = find_href_in_path(root, &layout_box.node_id) {
                return Some(url);
            }
        }
    }
    None
}

// helper to find href in node path
fn find_href_in_path(node: &document::Node, path: &str) -> Option<String> {
    fn search_node(node: &document::Node) -> Option<String> {
        if node.name == "a" {
            if let Some(href) = node.attributes.get("href") {
                return Some(href.clone());
            }
        }
        for child in &node.children {
            if let Some(href) = search_node(child) {
                return Some(href);
            }
        }
        None
    }
    search_node(node)
}

struct PageData {
    html_content: String,
    root_node: document::Node,
    style_map: HashMap<String, HashMap<String, String>>,
    layout_boxes: Vec<layout::LayoutBox>,
}

fn load_page(url: &str, width: u32, height: u32) -> Result<PageData, Box<dyn std::error::Error>> {
    println!("Loading URL: {}", url);
    let html_content = network::pull(url)?;

    let tokens = html::tokenize(&html_content);
    let root_node = document::build(tokens);

    execute_scripts(&root_node);

    let style_map = style::compute(&root_node);
    let layout_boxes = compute_layout(&root_node, &style_map, width, height);

    Ok(PageData {
        html_content,
        root_node,
        style_map,
        layout_boxes,
    })
}

fn main() {
    let initial_url = "https://example.com";
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Photon Browser")
        .with_inner_size(LogicalSize::new(1024.0, 768.0))
        .build(&event_loop)
        .expect("Failed to create window");

    let mut width = window.inner_size().width;
    let mut height = window.inner_size().height;
    let surface = SurfaceTexture::new(width, height, &window);
    let mut pixels = Pixels::new(width, height, surface).expect("Failed to create Pixels");

    let mut current_url = initial_url.to_string();
    let mut input_buffer = current_url.clone();
    let mut scroll_y = 0.0;
    let mut mouse_x = 0.0;
    let mut mouse_y = 0.0;

    //load initial page
    let page_data = match load_page(&current_url, width, height) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Failed to load initial page: {}", e);
            std::process::exit(1);
        }
    };

    let mut root_node = page_data.root_node;
    let mut style_map = page_data.style_map;
    let mut layout_boxes = page_data.layout_boxes;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => *control_flow = ControlFlow::Exit,
                WindowEvent::Resized(new_size) => {
                    width = new_size.width;
                    height = new_size.height;
                    if let Err(e) = pixels.resize_surface(width, height) {
                        eprintln!("Failed to resize surface: {}", e);
                        *control_flow = ControlFlow::Exit;
                        return;
                    }
                    layout_boxes = compute_layout(&root_node, &style_map, width, height);
                    window.request_redraw();
                }
                WindowEvent::CursorMoved { position, .. } => {
                    mouse_x = position.x as f32;
                    mouse_y = position.y as f32;
                }
                WindowEvent::MouseInput {
                    state: ElementState::Pressed,
                    button: MouseButton::Left,
                    ..
                } => {
                    // check if click is in URL bar
                    if mouse_y < URL_BAR_HEIGHT as f32 {
                        // could implement focus/selection here
                    } else {
                        let adjusted_y = mouse_y + scroll_y;
                        if let Some(href) =
                            find_link_at_position(mouse_x, adjusted_y, &layout_boxes, &root_node)
                        {
                            println!("Clicked link: {}", href);
                            
                            // handle relative URLs
                            let new_url = if href.starts_with("http://") || href.starts_with("https://") {
                                href
                            } else if href.starts_with('/') {
                                if let Some(base) = current_url.split('/').take(3).collect::<Vec<_>>().join("/").into() {
                                    format!("{}{}", base, href)
                                } else {
                                    href
                                }
                            } else {
                                if let Some(last_slash) = current_url.rfind('/') {
                                    format!("{}/{}", &current_url[..last_slash], href)
                                } else {
                                    href
                                }
                            };
                            
                            input_buffer = new_url.clone();
                            current_url = new_url;
                            
                            match load_page(&current_url, width, height) {
                                Ok(page_data) => {
                                    root_node = page_data.root_node;
                                    style_map = page_data.style_map;
                                    layout_boxes = page_data.layout_boxes;
                                    scroll_y = 0.0;
                                    window.request_redraw();
                                }
                                Err(e) => {
                                    eprintln!("Failed to load page: {}", e);
                                }
                            }
                        }
                    }
                }
                WindowEvent::ReceivedCharacter(c) => {
                    if !c.is_control() {
                        input_buffer.push(c);
                        window.request_redraw();
                    }
                }
                WindowEvent::KeyboardInput { input, .. } => {
                    if let Some(keycode) = input.virtual_keycode {
                        match keycode {
                            VirtualKeyCode::Return => {
                                current_url = input_buffer.clone();
                                match load_page(&current_url, width, height) {
                                    Ok(page_data) => {
                                        root_node = page_data.root_node;
                                        style_map = page_data.style_map;
                                        layout_boxes = page_data.layout_boxes;
                                        scroll_y = 0.0;
                                        window.request_redraw();
                                    }
                                    Err(e) => {
                                        eprintln!("Failed to load page: {}", e);
                                    }
                                }
                            }
                            VirtualKeyCode::Back => {
                                input_buffer.pop();
                                window.request_redraw();
                            }
                            _ => {}
                        }
                    }
                }
                WindowEvent::MouseWheel { delta, .. } => {
                    let y_delta = match delta {
                        MouseScrollDelta::LineDelta(_, y) => y * 30.0,
                        MouseScrollDelta::PixelDelta(pos) => pos.y as f32,
                    };
                    scroll_y -= y_delta;
                    if scroll_y < 0.0 {
                        scroll_y = 0.0;
                    }
                    window.request_redraw();
                }
                _ => {}
            },
            Event::RedrawRequested(_) => {
                let frame = pixels.frame_mut();
                paint::draw(
                    frame,
                    &layout_boxes,
                    width,
                    height,
                    URL_BAR_HEIGHT,
                    &input_buffer,
                    scroll_y,
                );
                if pixels.render().is_err() {
                    *control_flow = ControlFlow::Exit;
                }
            }
            _ => {}
        }
    });
}