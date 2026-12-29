use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use uefi::{
    prelude::*,
    proto::{
        device_path::{
            build::{media::FilePath, DevicePathBuilder},
            DevicePath,
        },
        loaded_image::LoadedImage,
        media::{
            file::{Directory, File, FileAttribute, FileMode},
            fs::SimpleFileSystem,
        },
        BootPolicy,
    },
    CString16,
};

// Identify renamed copies of this application before offering them as children.
// This is a recursion guard only. Firmware remains responsible for image trust.
#[used]
#[link_section = ".luma"]
static MARKER: [u8; 8] = *b"LumaBoot";

pub struct Entry {
    pub label: String,
    pub volume_number: usize,
    pub detail: String,
    volume: Handle,
    path: CString16,
}

#[cfg(target_arch = "x86_64")]
const ARCH: &str = "x64";
#[cfg(target_arch = "x86")]
const ARCH: &str = "ia32";
#[cfg(target_arch = "aarch64")]
const ARCH: &str = "aa64";

fn names(root: &mut Directory, path: &str, dirs: bool) -> Vec<String> {
    let mut names = Vec::new();
    let Ok(path) = CString16::try_from(path) else {
        return names;
    };
    let Some(mut dir) = root
        .open(&path, FileMode::Read, FileAttribute::empty())
        .ok()
        .and_then(|f| f.into_directory())
    else {
        return names;
    };
    for _ in 0..512 {
        let Ok(Some(info)) = dir.read_entry_boxed() else {
            break;
        };
        let s = info.file_name().to_string();
        if info.is_directory() == dirs
            && !s.starts_with('.')
            && s.len() <= 128
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.+ ".contains(&b))
        {
            names.push(s)
        }
    }
    names.sort();
    names
}

fn compatible(root: &mut Directory, path: &CString16) -> Option<()> {
    let mut file = root
        .open(path, FileMode::Read, FileAttribute::empty())
        .ok()?
        .into_regular_file()?;
    let mut dos = [0; 64];
    if file.read(&mut dos).ok()? != 64 || &dos[..2] != b"MZ" {
        return None;
    }
    file.set_position(u32::from_le_bytes(dos[60..].try_into().ok()?) as u64)
        .ok()?;
    let mut pe = [0; 94];
    if file.read(&mut pe).ok()? != pe.len() {
        return None;
    }
    let machine = match ARCH {
        "x64" => 0x8664,
        "ia32" => 0x14c,
        _ => 0xaa64,
    };
    let word = |offset: usize| u16::from_le_bytes([pe[offset], pe[offset + 1]]);
    let sections = word(6);
    let optional = word(20);
    if &pe[..4] != b"PE\0\0"
        || word(4) != machine
        || word(92) != 10
        || !(1..=96).contains(&sections)
        || optional < 70
        || word(24) != if ARCH == "ia32" { 0x10b } else { 0x20b }
    {
        return None;
    }
    let offset = u32::from_le_bytes(dos[60..].try_into().ok()?) as u64;
    file.set_position(offset + 24 + u64::from(optional)).ok()?;
    for _ in 0..sections {
        let mut section = [0; 40];
        if file.read(&mut section).ok()? != 40 || &section[..8] == b".luma\0\0\0" {
            return None;
        }
    }
    Some(())
}

pub fn discover() -> Vec<Entry> {
    let mut entries = Vec::new();
    let own = boot::open_protocol_exclusive::<LoadedImage>(boot::image_handle())
        .ok()
        .and_then(|img| img.device());
    for (idx, volume) in boot::find_handles::<SimpleFileSystem>()
        .unwrap_or_default()
        .into_iter()
        .enumerate()
    {
        let Ok(mut fs) = boot::open_protocol_exclusive::<SimpleFileSystem>(volume) else {
            continue;
        };
        let Ok(mut root) = fs.open_volume() else {
            continue;
        };
        let mut candidates = alloc::vec![(
            "Windows".to_string(),
            r"\EFI\Microsoft\Boot\bootmgfw.efi".to_string()
        )];
        for vendor in names(&mut root, r"\EFI", true) {
            let dir = format!(r"\EFI\{vendor}");
            match vendor.to_ascii_lowercase().as_str() {
                "lumaboot" | "microsoft" => continue,
                "boot" => {
                    if own.is_some() && own != Some(volume) {
                        candidates.push(("EFI boot".into(), format!(r"{dir}\boot{ARCH}.efi")))
                    }
                }
                "linux" => {
                    for name in names(&mut root, &dir, false) {
                        if name.to_ascii_lowercase().ends_with(".efi") {
                            candidates
                                .push((name[..name.len() - 4].into(), format!(r"{dir}\{name}")))
                        }
                    }
                }
                "systemd" => {
                    candidates.push(("Boot menu".into(), format!(r"{dir}\systemd-boot{ARCH}.efi")))
                }
                _ => {
                    for prefix in ["shim", "grub"] {
                        let path = format!(r"{dir}\{prefix}{ARCH}.efi");
                        if let Ok(p) = CString16::try_from(path.as_str()) {
                            if compatible(&mut root, &p).is_some() {
                                candidates.push((vendor.clone(), path));
                                break;
                            }
                        }
                    }
                }
            }
        }
        for (label, path) in candidates {
            let Ok(p) = CString16::try_from(path.as_str()) else {
                continue;
            };
            if compatible(&mut root, &p).is_none() {
                continue;
            }
            entries.push(Entry {
                volume_number: idx + 1,
                label: if label.len() > 12 {
                    format!("{:.9}...", label)
                } else {
                    label
                },
                detail: format!("Vol {}  {}", idx + 1, path),
                volume,
                path: p,
            });
        }
    }
    entries
}

impl Entry {
    pub fn start(&self) -> uefi::Result {
        let mut bytes = Vec::new();
        let base = boot::open_protocol_exclusive::<DevicePath>(self.volume)?;
        let mut builder = DevicePathBuilder::with_vec(&mut bytes);
        for node in base.node_iter() {
            builder = builder.push(&node).map_err(|_| Status::INVALID_PARAMETER)?;
        }
        drop(base);
        let path = builder
            .push(&FilePath {
                path_name: &self.path,
            })
            .and_then(|b| b.finalize())
            .map_err(|_| Status::INVALID_PARAMETER)?;
        let image = boot::load_image(
            boot::image_handle(),
            boot::LoadImageSource::FromDevicePath {
                device_path: path,
                boot_policy: BootPolicy::ExactMatch,
            },
        )?;
        boot::start_image(image)
    }
}
