//! The steps of a path. No interface, and nothing is looked up on a disk.

use std::path::{Component, Path, PathBuf};

use super::Step;

/// The steps of a path of this machine, each with the folder it leads to: the root (`/`, `C:\`,
/// `\\server\share\`), and then one for each folder. The path is read as the system it runs on does
/// it. `..` is a step of its own, because where it leads only the disk knows.
pub fn local(path: &Path) -> Vec<Step<PathBuf>> {
    let mut so_far = PathBuf::new();
    let mut steps: Vec<Step<PathBuf>> = Vec::new();
    for component in path.components() {
        so_far.push(component);
        match component {
            Component::CurDir => {}
            // A drive or a share is shown with the root that follows it.
            Component::Prefix(_) | Component::RootDir => {
                steps.clear();
                steps.push(Step::new(so_far.display().to_string(), so_far.clone()));
            }
            Component::Normal(name) => {
                steps.push(Step::new(name.to_string_lossy(), so_far.clone()));
            }
            Component::ParentDir => steps.push(Step::new("..", so_far.clone())),
        }
    }
    if steps.is_empty() && !so_far.as_os_str().is_empty() {
        steps.push(Step::new(so_far.display().to_string(), so_far));
    }
    steps
}

/// The steps of a path that is written with `/` on every system, such as one on a server. The root
/// shows `place` with a `/` behind it: `sftp://box/`. The keys are the whole paths there, from `/`
/// on and without `place`.
pub fn remote(place: &str, path: &str) -> Vec<Step<String>> {
    let mut so_far = String::from("/");
    let mut steps = vec![Step::new(format!("{place}/"), so_far.clone())];
    for name in names(path) {
        if so_far.len() > 1 {
            so_far.push('/');
        }
        so_far.push_str(name);
        steps.push(Step::new(name, so_far.clone()));
    }
    steps
}

fn names(path: &str) -> impl Iterator<Item = &str> {
    path.split('/').filter(|name| !matches!(*name, "" | "."))
}

/// Where a step of a path through an [`archive`] leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// A folder of this machine, outside of the archive.
    Folder(PathBuf),
    /// A folder in the archive, from `/` on. `/` is the archive itself.
    Inside(String),
}

/// The steps through an archive: the folders to the file, the file, and the folders in it. `name` is
/// what the file shows, so a program can mark it as an archive.
pub fn archive(file: &Path, name: impl Into<String>, inside: &str) -> Vec<Step<Place>> {
    let outside = local(file.parent().unwrap_or(Path::new("")));
    let outside = outside
        .into_iter()
        .map(|step| Step::new(step.name, Place::Folder(step.key)));
    let mut within = remote("", inside).into_iter();
    let root = within.next();
    let root = root.map(|root| Step::new(name, Place::Inside(root.key)));
    let within = within.map(|step| Step::new(step.name, Place::Inside(step.key)));
    outside.chain(root).chain(within).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(path: &str) -> Vec<(String, PathBuf)> {
        let steps = local(Path::new(path)).into_iter();
        steps.map(|step| (step.name, step.key)).collect()
    }

    fn served(place: &str, path: &str) -> Vec<(String, String)> {
        let steps = remote(place, path).into_iter();
        steps.map(|step| (step.name, step.key)).collect()
    }

    fn pairs<Key: From<&'static str>>(all: &[(&str, &'static str)]) -> Vec<(String, Key)> {
        let pair = |(name, key): &(&str, &'static str)| ((*name).to_owned(), Key::from(*key));
        all.iter().map(pair).collect()
    }

    #[cfg(not(windows))]
    #[test]
    fn every_step_leads_to_its_folder() {
        assert_eq!(
            labels("/data/user/docs"),
            pairs(&[
                ("/", "/"),
                ("data", "/data"),
                ("user", "/data/user"),
                ("docs", "/data/user/docs"),
            ])
        );
        assert_eq!(labels("/"), pairs(&[("/", "/")]));
        assert_eq!(labels(r"/a\b"), pairs(&[("/", "/"), (r"a\b", r"/a\b")]));
    }

    #[cfg(windows)]
    #[test]
    fn a_drive_and_a_share_are_one_step_with_their_root() {
        assert_eq!(
            labels(r"C:\Letters\me"),
            pairs(&[
                (r"C:\", r"C:\"),
                ("Letters", r"C:\Letters"),
                ("me", r"C:\Letters\me"),
            ])
        );
        let share = labels(r"\\wsl.localhost\Ubuntu\data");
        assert_eq!(share[0].0, r"\\wsl.localhost\Ubuntu\");
        assert_eq!(share[1].1, PathBuf::from(r"\\wsl.localhost\Ubuntu\data"));
        // Where a drive stands is not its root.
        assert_eq!(labels("C:me"), pairs(&[("C:", "C:"), ("me", "C:me")]));
    }

    #[test]
    fn a_path_without_a_root_keeps_what_leads_out() {
        let labels = |path| {
            let steps = labels(path).into_iter();
            steps.map(|(name, _)| name).collect::<Vec<_>>()
        };
        assert_eq!(labels("one/two"), ["one", "two"]);
        assert_eq!(labels("../two"), ["..", "two"]);
        assert_eq!(labels("one/.."), ["one", ".."]);
        assert_eq!(labels("./one"), ["one"]);
        assert_eq!(labels("."), ["."]);
        assert!(labels("").is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn a_name_that_is_no_text_still_leads_there() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        let path = Path::new("/").join(OsStr::from_bytes(b"a\xff"));
        let steps = local(&path);
        assert_eq!(steps[1].name, "a\u{fffd}");
        assert_eq!(steps[1].key, path);
    }

    #[test]
    fn a_path_on_a_server_starts_with_its_place_on_every_system() {
        assert_eq!(
            served("sftp://box", "/data/tester"),
            pairs(&[
                ("sftp://box/", "/"),
                ("data", "/data"),
                ("tester", "/data/tester"),
            ])
        );
        assert_eq!(served("sftp://box", "/"), pairs(&[("sftp://box/", "/")]));
        // A backslash is a letter there.
        assert_eq!(
            served("", r"//a\b/./.."),
            pairs(&[("/", "/"), (r"a\b", r"/a\b"), ("..", r"/a\b/..")])
        );
    }

    #[test]
    fn a_path_goes_through_an_archive() {
        let folder = |path: &str| Place::Folder(path.into());
        let inside = |path: &str| Place::Inside(path.into());
        let steps = |path| archive(Path::new("letters/old.zip"), "old.zip [zip]", path);
        assert_eq!(
            steps("/2024/May"),
            [
                Step::new("letters", folder("letters")),
                Step::new("old.zip [zip]", inside("/")),
                Step::new("2024", inside("/2024")),
                Step::new("May", inside("/2024/May")),
            ]
        );
        assert_eq!(steps("").len(), 2, "at its root");
        assert_eq!(archive(Path::new("a.zip"), "a.zip", "/").len(), 1);
    }
}
