//! Shows every building block in every state.

mod app;
mod brand;
#[cfg(test)]
mod checks;
mod looks;
mod pages;
#[cfg(test)]
mod wiki;

fn main() -> iced::Result {
    app::run()
}
