//! Shows every building block in every state.

mod app;
#[cfg(test)]
mod checks;
mod pages;
#[cfg(test)]
mod wiki;

fn main() -> iced::Result {
    app::run()
}
