//! Shows every building block in every state.

mod app;
#[cfg(test)]
mod checks;
mod pages;

fn main() -> iced::Result {
    app::run()
}
