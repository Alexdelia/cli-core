pub trait PortProbe {
	fn is_free(&self, port: u16) -> bool;
}
