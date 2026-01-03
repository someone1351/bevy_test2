use bevy::{ecs::prelude::*, reflect::Reflect, text::{ComputedTextBlock, TextLayoutInfo}};

#[derive(Component, Clone, Debug, Default, bevy::prelude::Deref, bevy::prelude::DerefMut, Reflect)]
#[reflect(Component,  Debug, Clone)]

#[require(TextLayoutInfo,ComputedTextBlock)]
pub struct MyText(pub String);

pub type MyTextReader<'w, 's> = bevy::text::TextReader<'w, 's, MyText>;
// pub type MyTextWriter<'w, 's> = bevy::text::TextWriter<'w, 's, MyText>;

impl MyText {
    pub fn new(text: impl Into<String>) -> Self {
        Self(text.into())
    }
}

impl bevy::text::TextRoot for MyText {}

impl bevy::text::TextSpanAccess for MyText {
    fn read_span(&self) -> &str {
        self.as_str()
    }
    fn write_span(&mut self) -> &mut String {
        &mut *self
    }
}

impl From<&str> for MyText {
    fn from(value: &str) -> Self {
        Self(String::from(value))
    }
}

impl From<String> for MyText {
    fn from(value: String) -> Self {
        Self(value)
    }
}
