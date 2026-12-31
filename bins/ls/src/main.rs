use std::cmp::Ordering;
use std::env;
use std::fs::{self, Metadata};
use std::os::unix::fs::{FileTypeExt, MetadataExt};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Local};
use users::{get_group_by_gid, get_user_by_uid};

const S_IFMT: u32 = 0o170000;
const S_IFSOCK: u32 = 0o140000;
const S_IFLNK: u32 = 0o120000;
const S_IFREG: u32 = 0o100000;
const S_IFBLK: u32 = 0o060000;
const S_IFDIR: u32 = 0o040000;
const S_IFCHR: u32 = 0o020000;
const S_IFIFO: u32 = 0o010000;

fn main() {
    let args = env::args().skip(1).collect::<Vec<String>>();
    print!("{}", ls(&args));
}

fn strip_dot(name: &str) -> &str {
    name.trim_start_matches('.')
}

fn ls_cmp(left: &str, right: &str) -> Ordering {
    strip_dot(left)
        .to_lowercase()
        .cmp(&strip_dot(right).to_lowercase())
}

fn file_type_char(meta: &Metadata) -> char {
    match meta.mode() & S_IFMT {
        S_IFDIR => 'd',
        S_IFREG => '-',
        S_IFLNK => 'l',
        S_IFBLK => 'b',
        S_IFCHR => 'c',
        S_IFIFO => 'p',
        S_IFSOCK => 's',
        _ => '?',
    }
}

fn classify_suffix(meta: &Metadata) -> Option<char> {
    let mode = meta.mode();
    match mode & S_IFMT {
        S_IFDIR => Some('/'),
        S_IFLNK => Some('@'),
        S_IFIFO => Some('|'),
        S_IFSOCK => Some('='),
        S_IFREG if mode & 0o111 != 0 => Some('*'),
        _ => None,
    }
}

fn classified_name(name: &str, meta: &Metadata, classify: bool) -> String {
    if !classify {
        return name.to_string();
    }

    match classify_suffix(meta) {
        Some(suffix) => format!("{}{}", name, suffix),
        None => name.to_string(),
    }
}

fn permissions_string(meta: &Metadata, _path: &Path) -> String {
    let mode = meta.mode();
    let mut permissions = String::with_capacity(9);

    for (read, write, execute) in [
        (0o400, 0o200, 0o100),
        (0o040, 0o020, 0o010),
        (0o004, 0o002, 0o001),
    ] {
        permissions.push(if mode & read != 0 { 'r' } else { '-' });
        permissions.push(if mode & write != 0 { 'w' } else { '-' });
        permissions.push(if mode & execute != 0 { 'x' } else { '-' });
    }

    permissions
}

fn user_name(meta: &Metadata) -> String {
    get_user_by_uid(meta.uid())
        .map(|user| user.name().to_string_lossy().into_owned())
        .unwrap_or_else(|| meta.uid().to_string())
}

fn group_name(meta: &Metadata) -> String {
    get_group_by_gid(meta.gid())
        .map(|group| group.name().to_string_lossy().into_owned())
        .unwrap_or_else(|| meta.gid().to_string())
}

fn format_mtime(meta: &Metadata) -> String {
    match meta.modified() {
        Ok(modified) => DateTime::<Local>::from(modified)
            .format("%b %e %H:%M")
            .to_string(),
        Err(_) => "-".to_string(),
    }
}

fn device_major(device: u64) -> u64 {
    ((device >> 8) & 0xfff) | ((device >> 32) & 0xfffff000)
}

fn device_minor(device: u64) -> u64 {
    (device & 0xff) | ((device >> 12) & 0xffffff00)
}

fn size_or_rdev(meta: &Metadata) -> String {
    let file_type = meta.file_type();
    if file_type.is_block_device() || file_type.is_char_device() {
        format!(
            "{}, {}",
            device_major(meta.rdev()),
            device_minor(meta.rdev())
        )
    } else {
        meta.size().to_string()
    }
}

fn long_format_line(name: &str, meta: &Metadata, path: &Path, classify: bool) -> String {
    let permissions = format!("{}{}", file_type_char(meta), permissions_string(meta, path));
    let display_name = if meta.file_type().is_symlink() {
        name.to_string()
    } else {
        classified_name(name, meta, classify)
    };
    let link_target = if meta.file_type().is_symlink() {
        fs::read_link(path)
            .map(|target| {
                let suffix = if classify {
                    fs::metadata(path)
                        .ok()
                        .and_then(|target_meta| classify_suffix(&target_meta))
                        .map(|kind| kind.to_string())
                        .unwrap_or_default()
                } else {
                    String::new()
                };
                format!(" -> {}{}", target.display(), suffix)
            })
            .unwrap_or_default()
    } else {
        String::new()
    };

    format!(
        "{} {:>2} {} {} {:>6} {} {}{}\n",
        permissions,
        meta.nlink(),
        user_name(meta),
        group_name(meta),
        size_or_rdev(meta),
        format_mtime(meta),
        display_name,
        link_target
    )
}

fn ls(args: &[String]) -> String {
    let mut output = String::new();
    let mut show_all = false;
    let mut long_format = false;
    let mut classify = false;
    let mut targets = Vec::new();

    for arg in args {
        if arg.starts_with('-') {
            for option in arg.chars().skip(1) {
                match option {
                    'a' => show_all = true,
                    'l' => long_format = true,
                    'F' => classify = true,
                    _ => {
                        eprintln!("ls: invalid option -- '{}'", option);
                        return output;
                    }
                }
            }
        } else {
            targets.push(arg.as_str());
        }
    }

    if targets.is_empty() {
        targets.push(".");
    }

    let show_headers = targets.len() > 1;

    for target in targets {
        let target_path = Path::new(target);

        if target_path.is_file() || target_path.is_symlink() {
            match fs::symlink_metadata(target_path) {
                Ok(metadata) => {
                    if show_headers {
                        output.push_str(&format!("{}:\n", target));
                    }
                    if long_format {
                        output.push_str(&long_format_line(target, &metadata, target_path, classify));
                    } else {
                        output.push_str(&classified_name(target, &metadata, classify));
                        output.push('\n');
                    }
                }
                Err(error) => {
                    eprintln!("ls: {}: {}", target, error);
                }
            }
            continue;
        }

        let entries = match fs::read_dir(target) {
            Ok(entries) => entries,
            Err(error) => {
                eprintln!("ls: {}: {}", target, error);
                continue;
            }
        };

        if show_headers {
            output.push_str(&format!("{}:\n", target));
        }

        let mut collected_entries: Vec<(String, PathBuf, fs::Metadata)> = Vec::new();

        if show_all {
            for name in [".", ".."] {
                let path = target_path.join(name);
                match fs::symlink_metadata(&path) {
                    Ok(metadata) => collected_entries.push((name.to_string(), path, metadata)),
                    Err(error) => {
                        eprintln!("ls: {}: {}", target, error);
                    }
                }
            }
        }

        for entry in entries {
            match entry {
                Ok(entry) => {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    if !show_all && name.starts_with('.') {
                        continue;
                    }

                    let path = entry.path();
                    match fs::symlink_metadata(&path) {
                        Ok(metadata) => collected_entries.push((name, path, metadata)),
                        Err(error) => {
                            eprintln!("ls: {}: {}", path.display(), error);
                        }
                    }
                }
                Err(error) => {
                    eprintln!("ls: {}: {}", target, error);
                }
            }
        }

        collected_entries.sort_by(|left, right| ls_cmp(&left.0, &right.0));

        if long_format {
            let total_blocks: u64 = collected_entries
                .iter()
                .map(|(_, _, metadata)| metadata.blocks())
                .sum();
            output.push_str(&format!("total {}\n", total_blocks));

            for (name, path, metadata) in collected_entries {
                output.push_str(&long_format_line(&name, &metadata, &path, classify));
            }
        } else {
            for (name, _, metadata) in collected_entries {
                output.push_str(&classified_name(&name, &metadata, classify));
                output.push('\n');
            }
        }
    }

    output.trim_end_matches('\n').to_string()
}
