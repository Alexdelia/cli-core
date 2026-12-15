#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowedList<T> {
	pub hidden: usize,
	pub shown: Vec<T>,
}
