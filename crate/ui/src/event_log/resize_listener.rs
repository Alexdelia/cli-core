use crate::event::TerminalSize;

pub type ResizeListener = Box<dyn FnMut(TerminalSize) + Send>;
