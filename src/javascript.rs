use boa_engine::{Context, Source, JsValue, NativeFunction};
use boa_engine::property::Attribute;
use boa_engine::object::ObjectInitializer;
use boa_engine::js_string;

// a helper to create the console object with console.log
fn create_console(context: &mut Context) -> JsValue {
    let console = ObjectInitializer::new(context)
        .function(
            NativeFunction::from_fn_ptr(|_this, args, context| {
                let msg = args
                    .iter()
                    .map(|arg| {
                        arg.to_string(context)
                            .unwrap_or_default()
                            .to_std_string_escaped()
                    })
                    .collect::<Vec<String>>()
                    .join(" ");
                println!("[JS Console]: {}", msg);
                Ok(JsValue::undefined())
            }),
            js_string!("log"),
            1,
        )
        .build();

    console.into()
}

fn create_document_object(context: &mut Context) -> JsValue {
    let document_obj = ObjectInitializer::new(context)
        .function(
            NativeFunction::from_fn_ptr(|_this, args, context| {
                let html_content = args
                    .get(0)
                    .and_then(|v| v.to_string(context).ok())
                    .unwrap_or_default()
                    .to_std_string_escaped();

                println!(
                    "[JS DOM WRITE]: Script called document.write() with: {}",
                    html_content
                );

                Ok(JsValue::undefined())
            }),
            js_string!("write"),
            1,
        )
        .function(
            NativeFunction::from_fn_ptr(|_this, _args, _context| Ok(JsValue::Null)),
            js_string!("getElementById"),
            1,
        )
        .function(
            NativeFunction::from_fn_ptr(|_this, _args, _context| {
                // a simplified element object placeholder
                let element_placeholder = ObjectInitializer::new(_context).build();
                Ok(element_placeholder.into())
            }),
            js_string!("createElement"),
            1,
        )
        .build();

    document_obj.into()
}

pub fn run_script(script_content: &str) {
    let mut context = Context::default();

    // 1. setup console
    let console = create_console(&mut context);
    context
        .register_global_property(js_string!("console"), console, Attribute::all())
        .unwrap();

    // 2. setup document
    let document_obj = create_document_object(&mut context);
    context
        .register_global_property(js_string!("document"), document_obj, Attribute::all())
        .unwrap();

    // 3. setup window object
    let window_obj = ObjectInitializer::new(&mut context).build();
    context
        .register_global_property(js_string!("window"), window_obj, Attribute::all())
        .unwrap();

    match context.eval(Source::from_bytes(script_content)) {
        Ok(res) => {
            let result_str = res
                .to_string(&mut context)
                .unwrap_or_default()
                .to_std_string_escaped();
            println!("[JS Result]: {}", result_str);
        }
        Err(e) => {
            println!("[JS Error]: {}", e);
        }
    }
}