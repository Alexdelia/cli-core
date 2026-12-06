use serde::{Deserialize, Serialize};

use super::pick::GAP;
use crate::layout::{run_column_list, run_lead, run_name};
use crate::leaf::Leaf;
use crate::run_dir::RunSummary;
use crate::span::Span;

const COLUMN_GAP: &str = "\t";
const LEAD_GAP: &str = " ";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PickRun(pub RunSummary);

impl Leaf for PickRun {
	const PATH: &'static str = "pick.run";

	fn span_list(&self) -> Vec<Span> {
		let lead = run_lead(&self.0).style();
		let mut span_list = vec![
			Span::Mark {
				style: lead.clone(),
			},
			Span::Pad { style: lead },
			Span::text(GAP, LEAD_GAP),
		];
		span_list.extend(run_name(&self.0).into_span_list());
		for column in run_column_list(&self.0) {
			span_list.push(Span::text(GAP, COLUMN_GAP));
			span_list.extend(column.into_span_list());
		}
		span_list
	}
}
