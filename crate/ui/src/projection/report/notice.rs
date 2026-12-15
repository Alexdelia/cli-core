use crate::event::Notice;
use crate::fragment_flag::FragmentFlag;

pub(crate) fn diagnostic_standing(notice: &Notice) -> Option<bool> {
	notice.prose.flag_list().find_map(|flag| match flag {
		FragmentFlag::Diagnostic { untouched } => Some(untouched),
		FragmentFlag::None | FragmentFlag::Secret => None,
	})
}
