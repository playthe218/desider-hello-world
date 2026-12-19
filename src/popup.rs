//! `--type=3`: the standalone popup card (no topbar, only the card is visible).

use gtk4 as gtk;
use gtk4::prelude::*;

use crate::options::{ButtonMode, Options};

pub fn build(app: &gtk::Application, options: &Options) {
    let window = gtk::ApplicationWindow::new(app);
    window.set_title(Some(&options.title));
    window.set_default_size(320, 200);
    window.set_resizable(false);
    window.set_decorated(false);
    window.add_css_class("desider-popup-window");

    let dialog = desider::dialog::ConfirmDialog::new();
    match &options.buttons {
        ButtonMode::Default => dialog.set_cancel_label("关闭"),
        ButtonMode::One(label) => {
            dialog.set_confirm_label(label);
            dialog.set_cancel_visible(false);
        }
        ButtonMode::None => {
            dialog.set_cancel_visible(false);
            dialog.set_confirm_visible(false);
        }
    }

    {
        let window = window.clone();
        dialog.connect_confirmed(move || window.close());
    }
    {
        let window = window.clone();
        dialog.connect_cancelled(move || window.close());
    }

    let overlay = gtk::Overlay::new();
    overlay.set_hexpand(true);
    overlay.set_vexpand(true);
    overlay.add_overlay(dialog.widget());
    window.set_child(Some(&overlay));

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

    dialog.show(&options.text);
    window.present();
}
