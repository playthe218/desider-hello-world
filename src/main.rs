//! libdesider window / popup demo.
//!
//! `--type=2` (default) shows the frosted window card with a floating topbar;
//! `--type=3` shows the standalone popup card. `--type=1` is reserved.

use gtk4 as gtk;
use gtk4::prelude::*;

mod options;
mod popup;
mod window;

use options::Options;

fn main() {
    let options = options::parse();
    if options.kind == 1 {
        eprintln!("desider-hello-world: --type=1 预留（未实现）");
        std::process::exit(1);
    }

    let app = gtk::Application::builder()
        .application_id("io.github.playthe218.hello-world")
        .build();

    let options = std::rc::Rc::new(options);
    app.connect_activate(move |app| {
        desider::theme::init();
        dispatch(app, &options);
    });

    app.run_with_args::<&str>(&[]);
}

fn dispatch(app: &gtk::Application, options: &Options) {
    match options.kind {
        2 => window::build(app, options),
        3 => popup::build(app, options),
        _ => {}
    }
}
