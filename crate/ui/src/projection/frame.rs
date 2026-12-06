use super::Sink;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Frame(pub Vec<(Sink, String)>);
