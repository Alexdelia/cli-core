use crate::run_dir::RunScopeName;

pub(crate) const WORKTREE: RunScopeName = RunScopeName {
	any_flag: "--any-worktree",
	noun: "worktree",
};
