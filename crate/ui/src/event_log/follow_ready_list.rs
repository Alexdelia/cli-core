use std::path::PathBuf;

use clock::Clock;

use super::follow_run::FOLLOW_SLICE;
use super::ready_slot::{ReadySlot, hold_live, release_live};
use super::render_error::RenderError;
use crate::console::{Mode, Stdio};
use crate::event::ReadyEnd;

fn first_following(slot_list: &[ReadySlot]) -> Option<usize> {
	slot_list.iter().position(ReadySlot::is_following)
}

fn slot_at(slot_list: &mut [ReadySlot], index: usize) -> impl Iterator<Item = &mut ReadySlot> {
	slot_list.iter_mut().skip(index).take(1)
}

fn drain_round(slot_list: &mut [ReadySlot], current: usize, stdio: &mut Stdio) {
	let released_list: Vec<bool> = slot_list.iter().map(ReadySlot::is_released_now).collect();
	for focused in slot_at(slot_list, current) {
		focused.drained(stdio);
		focused.stepped(stdio, hold_live);
	}
	for (index, slot) in slot_list.iter_mut().enumerate() {
		if index != current {
			slot.drained(stdio);
		}
	}
	for focused in slot_at(slot_list, current) {
		focused.stepped(stdio, release_live);
	}
	for (slot, released_now) in slot_list.iter_mut().zip(released_list) {
		slot.settled(stdio, released_now);
	}
}

pub async fn follow_list_until_ready(
	dir_list: &[PathBuf],
	stdio: &mut Stdio,
	mode: Mode,
	show_debug: bool,
	clock: &dyn Clock,
) -> Vec<Result<ReadyEnd, RenderError>> {
	let mut slot_list: Vec<ReadySlot> = dir_list
		.iter()
		.map(|dir| ReadySlot::open(dir, mode, show_debug))
		.collect();
	let mut focus = first_following(&slot_list);
	for (index, slot) in slot_list.iter_mut().enumerate() {
		if Some(index) != focus {
			slot.stepped(stdio, hold_live);
		}
	}
	while let Some(current) = focus {
		drain_round(&mut slot_list, current, stdio);
		focus = first_following(&slot_list);
		match focus {
			Some(next) if next != current => {
				for next_focus in slot_at(&mut slot_list, next) {
					next_focus.stepped(stdio, release_live);
				}
			}
			Some(_) => clock.sleep(FOLLOW_SLICE).await,
			None => {}
		}
	}
	slot_list.into_iter().filter_map(ReadySlot::end).collect()
}
