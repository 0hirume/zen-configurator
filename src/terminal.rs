use owo_colors::{OwoColorize as _, Stream};

pub(crate) fn bold(text: &str) -> String {
    text.if_supports_color(Stream::Stdout, |text| text.bold())
        .to_string()
}

pub(crate) fn dim(text: &str) -> String {
    text.if_supports_color(Stream::Stdout, |text| text.dimmed())
        .to_string()
}

pub(crate) fn red(text: &str) -> String {
    text.if_supports_color(Stream::Stdout, |text| text.red())
        .to_string()
}

pub(crate) fn green(text: &str) -> String {
    text.if_supports_color(Stream::Stdout, |text| text.green())
        .to_string()
}

pub(crate) fn yellow(text: &str) -> String {
    text.if_supports_color(Stream::Stdout, |text| text.yellow())
        .to_string()
}

pub(crate) fn failure(text: &str) -> String {
    text.if_supports_color(Stream::Stderr, |text| text.red())
        .to_string()
}
