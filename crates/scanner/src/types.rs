//! What kinds of files a scan holds, by extension, and how old the old
//! files are.

use crate::event::NodeKind;
use crate::size::SizeMode;
use crate::tree::{NodeId, Tree};

/// A kind of file, told from its extension.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Category {
    Video,
    Audio,
    Images,
    Documents,
    Archives,
    DiskImages,
    Packages,
    Code,
    Models,
    Print3d,
    BuildOutput,
    VersionControl,
    Other,
}

impl Category {
    pub const ALL: [Category; 13] = [
        Category::Video,
        Category::Audio,
        Category::Images,
        Category::Documents,
        Category::Archives,
        Category::DiskImages,
        Category::Packages,
        Category::Code,
        Category::Models,
        Category::Print3d,
        Category::BuildOutput,
        Category::VersionControl,
        Category::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Category::Video => "Video",
            Category::Audio => "Audio",
            Category::Images => "Images",
            Category::Documents => "Documents",
            Category::Archives => "Archives",
            Category::DiskImages => "Disk images",
            Category::Packages => "Packages",
            Category::Code => "Code",
            Category::Models => "AI models",
            Category::Print3d => "3D and print",
            Category::BuildOutput => "Build output",
            Category::VersionControl => "Version control",
            Category::Other => "Other",
        }
    }
}

/// The category of a file name. Case is ignored; a name with no extension,
/// or only a leading dot, is `Other`.
pub fn classify(name: &str) -> Category {
    let Some((stem, ext)) = name.rsplit_once('.') else {
        return Category::Other;
    };
    if stem.is_empty() {
        return Category::Other;
    }
    let ext = ext.to_ascii_lowercase();
    match ext.as_str() {
        "mkv" | "mp4" | "m4v" | "mov" | "avi" | "webm" | "wmv" | "flv" | "mpg" | "mpeg"
        | "m2ts" | "ogv" => Category::Video,
        "mp3" | "flac" | "wav" | "ogg" | "oga" | "opus" | "m4a" | "aac" | "wma" | "aiff" => {
            Category::Audio
        }
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "tif" | "tiff" | "svg" | "heic"
        | "heif" | "avif" | "psd" | "xcf" | "ico" => Category::Images,
        "pdf" | "doc" | "docx" | "odt" | "xls" | "xlsx" | "ods" | "ppt" | "pptx" | "odp"
        | "txt" | "md" | "rtf" | "epub" | "csv" => Category::Documents,
        "zip" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "zst" | "7z" | "rar" | "lz4" | "lzma" => {
            Category::Archives
        }
        "iso" | "img" | "qcow2" | "vdi" | "vmdk" | "vhd" | "vhdx" | "raw" => Category::DiskImages,
        "deb" | "rpm" | "appimage" | "flatpak" | "snap" | "apk" | "ipk" | "whl" | "exe" | "msi" => {
            Category::Packages
        }
        "gguf" | "safetensors" | "ckpt" | "pt" | "pth" | "onnx" | "tflite" => Category::Models,
        "stl" | "3mf" | "step" | "stp" | "gcode" | "bgcode" | "glb" | "gltf" | "blend" | "f3d" => {
            Category::Print3d
        }
        "o" | "a" | "so" | "rlib" | "rmeta" | "pch" | "gch" | "pcm" | "bc" | "elf" | "pdb"
        | "class" | "pyc" | "wasm" | "dll" | "lib" | "dylib" => Category::BuildOutput,
        "rs" | "c" | "h" | "cc" | "cpp" | "hpp" | "py" | "js" | "mjs" | "jsx" | "tsx" | "java"
        | "kt" | "go" | "rb" | "php" | "cs" | "swift" | "sh" | "lua" | "pl" | "html" | "css"
        | "scss" | "json" | "toml" | "yaml" | "yml" | "xml" | "sql" | "vue" | "svelte" => {
            Category::Code
        }
        _ => Category::Other,
    }
}

/// Folders whose files are build output when their names say nothing else.
const BUILD_DIRS: [&str; 6] = [
    "target",
    "build",
    "_build",
    "node_modules",
    ".gradle",
    "dist",
];

/// The category of file `id`: its extension first, then, for a name that
/// says nothing, the folder it sits in (inside `.git`, or a build folder).
pub fn category_of(tree: &Tree, id: NodeId) -> Category {
    let by_name = classify(&tree.name(id).to_string_lossy());
    if by_name != Category::Other {
        return by_name;
    }
    let mut built = false;
    for a in tree.ancestors(id) {
        let name = tree.name(a);
        if name == ".git" {
            return Category::VersionControl;
        }
        // The folder that was scanned says nothing about its own files.
        built |= a != crate::ROOT && BUILD_DIRS.iter().any(|b| name == *b);
    }
    if built {
        Category::BuildOutput
    } else {
        Category::Other
    }
}

/// How much of a scan one category holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeShare {
    pub category: Category,
    pub bytes: u64,
    pub files: u64,
}

/// Calls `f` for every file below `root` that has not been removed.
pub fn for_each_file(tree: &Tree, root: NodeId, mut f: impl FnMut(NodeId)) {
    let mut dirs = vec![root];
    while let Some(dir) = dirs.pop() {
        for id in tree.children(dir) {
            match tree.kind(id) {
                NodeKind::Dir => dirs.push(id),
                NodeKind::File => f(id),
                _ => {}
            }
        }
    }
}

/// The files below `root` by category, biggest first. Categories with no
/// files are left out; equal sizes keep the order of [`Category::ALL`].
pub fn breakdown(tree: &Tree, root: NodeId, mode: SizeMode) -> Vec<TypeShare> {
    let mut totals = [(0u64, 0u64); Category::ALL.len()];
    for_each_file(tree, root, |id| {
        let slot = &mut totals[category_of(tree, id) as usize];
        slot.0 += tree.size(id, mode);
        slot.1 += 1;
    });
    let mut shares: Vec<TypeShare> = Category::ALL
        .iter()
        .zip(totals)
        .filter(|(_, (_, files))| *files > 0)
        .map(|(&category, (bytes, files))| TypeShare {
            category,
            bytes,
            files,
        })
        .collect();
    shares.sort_by_key(|s| std::cmp::Reverse(s.bytes));
    shares
}

/// Old files that fall in one age band.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AgeBand {
    pub bytes: u64,
    pub files: u64,
}

/// The band of a file last changed at `mtime`: the number of `edges` (ascending
/// ages in seconds) it is older than, less one. `None` when it is not older
/// than the first edge.
pub fn age_band(mtime: u64, now: u64, edges: &[u64]) -> Option<usize> {
    let age = now.saturating_sub(mtime);
    edges
        .iter()
        .take_while(|&&e| age > e)
        .count()
        .checked_sub(1)
}

/// The files at least `min_size` big, older than `edges[0]`, summed per band.
/// Band `i` runs from `edges[i]` to `edges[i + 1]`; the last has no end.
pub fn age_histogram(
    tree: &Tree,
    root: NodeId,
    mode: SizeMode,
    now: u64,
    edges: &[u64],
    min_size: u64,
) -> Vec<AgeBand> {
    let mut bands = vec![AgeBand::default(); edges.len()];
    for_each_file(tree, root, |id| {
        let size = tree.size(id, mode);
        if size < min_size {
            return;
        }
        if let Some(i) = age_band(tree.mtime(id), now, edges) {
            bands[i].bytes += size;
            bands[i].files += 1;
        }
    });
    bands
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extensions_map_to_categories_without_regard_to_case() {
        let cases = [
            ("Movie.MKV", Category::Video),
            ("song.flac", Category::Audio),
            ("a.b.png", Category::Images),
            ("notes.PDF", Category::Documents),
            ("backup.tar.gz", Category::Archives),
            ("disk.QCOW2", Category::DiskImages),
            ("disk.raw", Category::DiskImages),
            ("app.AppImage", Category::Packages),
            ("x.deb", Category::Packages),
            ("main.rs", Category::Code),
            ("app.ts", Category::Other),
            ("clip.M2TS", Category::Video),
            ("model.gguf", Category::Models),
            ("part.3MF", Category::Print3d),
            ("libfoo.rlib", Category::BuildOutput),
            ("README", Category::Other),
            (".bashrc", Category::Other),
            ("weird.xyz", Category::Other),
        ];
        for (name, want) in cases {
            assert_eq!(classify(name), want, "{name}");
        }
    }
}
