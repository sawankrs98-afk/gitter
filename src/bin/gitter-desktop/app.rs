use std::{path::PathBuf, sync::Arc};

use gitter::{
    diff,
    repository::{self, ChangedFile, CommitInfo},
};
use gix::bstr::ByteSlice;
use gpui::{
    Context, FocusHandle, PathPromptOptions, SharedString, UniformListScrollHandle, Window,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Comparison {
    StagedToDisk,
    CommittedToStaged,
    CommittedToDisk,
}

impl Comparison {
    pub fn label(self) -> &'static str {
        match self {
            Self::StagedToDisk => "Staged → disk",
            Self::CommittedToStaged => "Committed → staged",
            Self::CommittedToDisk => "Committed → disk",
        }
    }
}

pub struct DiffLine {
    pub sign: char,
    pub number: u32,
    pub text: SharedString,
}

pub struct Viewer {
    pub directory: PathBuf,
    pub comparison: Comparison,
    pub history: bool,
    pub commits: Arc<Vec<CommitInfo>>,
    pub commit: Option<usize>,
    pub commit_url: Option<String>,
    pub files: Vec<ChangedFile>,
    pub file: Option<usize>,
    pub lines: Vec<DiffLine>,
    pub pending: bool,
    pub error: Option<String>,
    pub focus: FocusHandle,
    pub file_scroll: UniformListScrollHandle,
    pub commit_scroll: UniformListScrollHandle,
    pub diff_scroll: UniformListScrollHandle,
    request: u64,
    picking_folder: bool,
}

impl Viewer {
    pub fn new(directory: PathBuf, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus);
        let mut viewer = Self {
            directory,
            comparison: Comparison::StagedToDisk,
            history: false,
            commits: Arc::new(Vec::new()),
            commit: None,
            commit_url: None,
            files: Vec::new(),
            file: None,
            lines: Vec::new(),
            pending: false,
            error: None,
            focus,
            file_scroll: UniformListScrollHandle::new(),
            commit_scroll: UniformListScrollHandle::new(),
            diff_scroll: UniformListScrollHandle::new(),
            request: 0,
            picking_folder: false,
        };
        viewer.refresh(cx);
        viewer
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.load(false, cx);
    }

    pub fn show_history(&mut self, history: bool, cx: &mut Context<Self>) {
        if self.history != history {
            self.history = history;
            self.load(history, cx);
        }
    }

    pub fn set_comparison(&mut self, comparison: Comparison, cx: &mut Context<Self>) {
        if self.comparison != comparison {
            self.comparison = comparison;
            self.refresh(cx);
        }
    }

    pub fn select_commit(&mut self, index: usize, cx: &mut Context<Self>) {
        if index < self.commits.len() && self.commit != Some(index) {
            self.commit = Some(index);
            self.load(true, cx);
        }
    }

    pub fn select_file(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(file) = self.files.get(index) {
            self.file = Some(index);
            self.lines.clear();
            self.diff_scroll = UniformListScrollHandle::new();
            if let Some((old, new)) = diff::text_versions(&file.old, &file.new) {
                diff::for_each_changed_line(old, new, |sign, number, text| {
                    self.lines.push(DiffLine {
                        sign,
                        number,
                        text: text.to_owned().into(),
                    });
                });
            }
            cx.notify();
        }
    }

    fn load(&mut self, reuse_history: bool, cx: &mut Context<Self>) {
        self.request += 1;
        let request = self.request;
        self.pending = true;
        self.error = None;
        self.files.clear();
        self.file = None;
        self.lines.clear();
        self.commit_url = None;
        self.file_scroll = UniformListScrollHandle::new();

        let directory = self.directory.clone();
        let comparison = self.comparison;
        let history = self.history;
        let cached = if reuse_history && !self.commits.is_empty() {
            Some(self.commits.clone())
        } else {
            None
        };
        let selected = self
            .commit
            .and_then(|index| self.commits.get(index))
            .map(|commit| commit.id.clone());

        let job = cx
            .background_executor()
            .spawn(async move { scan(directory, comparison, history, selected, cached) });

        cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |viewer, cx| {
                if viewer.request != request {
                    return;
                }
                viewer.pending = false;
                match result {
                    Ok(scan) => {
                        viewer.directory = scan.directory;
                        if history {
                            viewer.commits = scan.commits;
                            viewer.commit = scan.commit;
                            viewer.commit_url = scan.commit_url;
                        }
                        viewer.files = scan.files.unwrap_or_else(|error| {
                            viewer.error = Some(error);
                            Vec::new()
                        });
                        viewer.select_file(0, cx);
                    }
                    Err(error) => viewer.error = Some(error),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub fn open_folder(&mut self, cx: &mut Context<Self>) {
        if self.picking_folder {
            return;
        }
        self.picking_folder = true;
        let choice = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Open a Git repository".into()),
        });
        cx.spawn(async move |this, cx| {
            let result = choice.await;
            let _ = this.update(cx, |viewer, cx| {
                viewer.picking_folder = false;
                match result {
                    Ok(Ok(Some(paths))) => {
                        if let Some(directory) = paths.into_iter().next() {
                            viewer.directory = directory;
                            viewer.commits = Arc::new(Vec::new());
                            viewer.commit = None;
                            viewer.commit_scroll = UniformListScrollHandle::new();
                            viewer.refresh(cx);
                        }
                    }
                    Ok(Ok(None)) => {}
                    _ => viewer.error = Some("Could not open the folder picker.".into()),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

struct Scan {
    directory: PathBuf,
    commits: Arc<Vec<CommitInfo>>,
    commit: Option<usize>,
    commit_url: Option<String>,
    files: Result<Vec<ChangedFile>, String>,
}

fn scan(
    directory: PathBuf,
    comparison: Comparison,
    history: bool,
    selected: Option<String>,
    cached: Option<Arc<Vec<CommitInfo>>>,
) -> Result<Scan, String> {
    let repo = gix::discover(&directory).map_err(|error| error.to_string())?;
    let directory = repo
        .workdir()
        .unwrap_or_else(|| repo.git_dir())
        .to_path_buf();
    let mut result = Scan {
        directory,
        commits: Arc::new(Vec::new()),
        commit: None,
        commit_url: None,
        files: Ok(Vec::new()),
    };

    if history {
        result.commits = match cached {
            Some(commits) => commits,
            None => Arc::new(
                repository::read_history(&result.directory).map_err(|error| error.to_string())?,
            ),
        };
        if !result.commits.is_empty() {
            let index = result
                .commits
                .iter()
                .position(|commit| selected.as_ref() == Some(&commit.id))
                .unwrap_or(0);
            result.commit = Some(index);
            let id = &result.commits[index].id;
            result.commit_url = github_commit_url(&repo, id);
            result.files = repository::read_commit_changes(&result.directory, id)
                .map_err(|error| error.to_string());
        }
    } else {
        let files = match comparison {
            Comparison::StagedToDisk => repository::read_changed_files(&result.directory),
            Comparison::CommittedToStaged => repository::read_staged_file(&result.directory),
            Comparison::CommittedToDisk => repository::read_head_worktree(&result.directory),
        };
        result.files = files.map_err(|error| error.to_string());
    }
    if let Ok(files) = &mut result.files {
        files.sort_unstable_by(|left, right| left.path.cmp(&right.path));
    }
    Ok(result)
}

fn github_commit_url(repo: &gix::Repository, id: &str) -> Option<String> {
    let remote = repo.config_snapshot().string("remote.origin.url")?;
    let remote = remote.to_str().ok()?.trim_end_matches('/');
    let path = remote
        .strip_prefix("https://github.com/")
        .or_else(|| remote.strip_prefix("git@github.com:"))
        .or_else(|| remote.strip_prefix("ssh://git@github.com/"))?;
    let path = path.strip_suffix(".git").unwrap_or(path);
    let (owner, name) = path.split_once('/')?;
    for part in [owner, name] {
        if part.is_empty()
            || part == "."
            || part == ".."
            || !part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
        {
            return None;
        }
    }
    Some(format!("https://github.com/{owner}/{name}/commit/{id}"))
}
