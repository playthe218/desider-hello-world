//! `--type=2`: the frosted window card with a floating topbar and window
//! controls.

use gtk4 as gtk;
use gtk4::prelude::*;

use crate::options::{ButtonMode, Options};

pub fn build(app: &gtk::Application, options: &Options) {
    let (window, content) = desider::window::make_window(app, &options.title);
    window.set_default_size(320, 210);
    if !options.maximize {
        desider::window::set_maximize_enabled(&window, false);
    }
    if !options.minimize {
        desider::window::set_minimize_enabled(&window, false);
    }
    content.add_css_class("settings-panel");

    let message = gtk::Label::new(Some(&options.text));
    message.add_css_class("desider-dialog-text");
    message.set_halign(gtk::Align::Start);
    message.set_wrap(true);
    message.set_wrap_mode(gtk::pango::WrapMode::WordChar);
    message.set_max_width_chars(42);
    content.append(&message);

    let mut buttons: Vec<gtk::Button> = Vec::new();
    match &options.buttons {
        ButtonMode::Default => {
            buttons.push(action_button("关闭"));
            buttons.push(action_button("确定"));
        }
        ButtonMode::One(label) => buttons.push(action_button(label)),
        ButtonMode::None => {}
    }

    if !buttons.is_empty() {
        let actions = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        actions.add_css_class("desider-dialog-actions");
        actions.set_halign(gtk::Align::End);
        actions.set_valign(gtk::Align::End);
        actions.set_vexpand(true);
        for button in &buttons {
            actions.append(button);
        }
        content.append(&actions);

        for button in buttons {
            let window = window.clone();
            button.connect_clicked(move |_| window.close());
        }
    }

    let escape = gtk::EventControllerKey::new();
    let window_esc = window.clone();
    escape.connect_key_pressed(move |_, keyval, _, _| {
        if keyval == gtk::gdk::Key::Escape {
            window_esc.close();
            gtk::glib::Propagation::Stop
        } else {
            gtk::glib::Propagation::Proceed
        }
    });
    window.add_controller(escape);

    window.present();
}

fn action_button(label: &str) -> gtk::Button {
    let button = gtk::Button::with_label(label);
    button.add_css_class("desider-dialog-button");
    button
}
