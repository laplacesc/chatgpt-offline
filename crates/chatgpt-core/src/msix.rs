use crate::constants::{APP_PACKAGE_NAME, APP_PUBLISHER, MIN_MSIX_SIZE_BYTES};
use crate::error::AppError;
use quick_xml::events::Event;
use quick_xml::Reader;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use zip::ZipArchive;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MsixManifestInfo {
    pub name: String,
    pub version: String,
    pub processor_architecture: String,
    pub publisher: String,
    pub display_name: Option<String>,
    pub requires_service_privilege: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SignatureInfo {
    pub valid: bool,
    pub status: String,
    pub signer_subject: Option<String>,
    pub reason: Option<String>,
}

pub fn normalize_arch(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "amd64" | "x64" | "x86_64" => "x64".to_string(),
        "arm64" | "aarch64" => "arm64".to_string(),
        "x86" | "i686" => "x86".to_string(),
        "neutral" => "neutral".to_string(),
        other => other.to_string(),
    }
}

pub fn parse_msix_manifest_xml(xml: &str) -> Result<MsixManifestInfo, AppError> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut name: Option<String> = None;
    let mut version: Option<String> = None;
    let mut arch: Option<String> = None;
    let mut publisher: Option<String> = None;
    let mut display_name: Option<String> = None;
    let mut requires_service_privilege = false;
    let mut in_display_name = false;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let qname = e.name();
                let local = local_name(qname.as_ref());
                if local.eq_ignore_ascii_case("Identity") {
                    for attr in e.attributes().flatten() {
                        let key = local_name(attr.key.as_ref());
                        let val = attr
                            .decode_and_unescape_value(reader.decoder())
                            .map_err(|err| AppError::ManifestInvalid {
                                reason: err.to_string(),
                            })?
                            .into_owned();
                        match key.as_str() {
                            "Name" => name = Some(val),
                            "Version" => version = Some(val),
                            "ProcessorArchitecture" => arch = Some(normalize_arch(&val)),
                            "Publisher" => publisher = Some(val),
                            _ => {}
                        }
                    }
                } else if local.eq_ignore_ascii_case("Extension") {
                    for attr in e.attributes().flatten() {
                        let key = local_name(attr.key.as_ref());
                        if key == "Category" {
                            if let Ok(val) = attr.decode_and_unescape_value(reader.decoder()) {
                                if val.eq_ignore_ascii_case("windows.service") {
                                    requires_service_privilege = true;
                                }
                            }
                        }
                    }
                } else if local.eq_ignore_ascii_case("DisplayName") {
                    in_display_name = true;
                }
            }
            Ok(Event::Text(t)) if in_display_name => {
                if let Ok(text) = t.unescape() {
                    let trimmed = text.trim();
                    if !trimmed.is_empty() {
                        display_name = Some(trimmed.to_string());
                    }
                }
            }
            Ok(Event::End(e)) => {
                let qname = e.name();
                if local_name(qname.as_ref()).eq_ignore_ascii_case("DisplayName") {
                    in_display_name = false;
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => {
                return Err(AppError::ManifestInvalid {
                    reason: format!("XML parse error: {err}"),
                })
            }
            _ => {}
        }
    }

    Ok(MsixManifestInfo {
        name: name.ok_or_else(|| AppError::ManifestInvalid {
            reason: "Missing Identity/@Name".to_string(),
        })?,
        version: version.ok_or_else(|| AppError::ManifestInvalid {
            reason: "Missing Identity/@Version".to_string(),
        })?,
        processor_architecture: arch.unwrap_or_else(|| "neutral".to_string()),
        publisher: publisher.ok_or_else(|| AppError::ManifestInvalid {
            reason: "Missing Identity/@Publisher".to_string(),
        })?,
        display_name,
        requires_service_privilege,
    })
}

fn local_name(raw: &[u8]) -> String {
    let s = std::str::from_utf8(raw).unwrap_or("");
    match s.rsplit_once(':') {
        Some((_, local)) => local.to_string(),
        None => s.to_string(),
    }
}

pub fn read_msix_manifest(path: &Path) -> Result<MsixManifestInfo, AppError> {
    let file = File::open(path)?;
    let mut archive = ZipArchive::new(file).map_err(|e| AppError::ManifestInvalid {
        reason: format!("Invalid MSIX archive: {e}"),
    })?;
    let mut entry = archive
        .by_name("AppxManifest.xml")
        .map_err(|_| AppError::ManifestInvalid {
            reason: "AppxManifest.xml not found inside MSIX".to_string(),
        })?;
    let mut xml = String::new();
    entry
        .read_to_string(&mut xml)
        .map_err(|e| AppError::ManifestInvalid {
            reason: format!("Cannot read AppxManifest.xml: {e}"),
        })?;
    parse_msix_manifest_xml(&xml)
}

pub fn validate_license_xml(path: &Path) -> Result<(), AppError> {
    let raw = fs::read_to_string(path).map_err(|e| AppError::LicenseInvalid {
        reason: e.to_string(),
    })?;
    validate_license_xml_str(&raw)
}

pub fn validate_license_xml_str(xml: &str) -> Result<(), AppError> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let qname = e.name();
                let root = local_name(qname.as_ref());
                if root == "License" {
                    return Ok(());
                }
                return Err(AppError::LicenseInvalid {
                    reason: format!("Expected <License> root element, found <{root}>"),
                });
            }
            Ok(Event::Decl(_)) | Ok(Event::Comment(_)) | Ok(Event::Text(_)) => continue,
            Ok(Event::Eof) => {
                return Err(AppError::LicenseInvalid {
                    reason: "Empty license XML".to_string(),
                })
            }
            Err(e) => {
                return Err(AppError::LicenseInvalid {
                    reason: format!("Malformed XML: {e}"),
                })
            }
            _ => {}
        }
    }
}

pub fn discover_local_package(pkg_dir: &Path, host_arch: &str) -> Result<PathBuf, AppError> {
    discover_local_package_with_min(pkg_dir, host_arch, MIN_MSIX_SIZE_BYTES)
}

pub fn discover_local_package_with_min(
    pkg_dir: &Path,
    host_arch: &str,
    min_size_bytes: u64,
) -> Result<PathBuf, AppError> {
    let arch = normalize_arch(host_arch);
    let preferred = pkg_dir.join(format!("ChatGPT-{arch}.msix"));
    if preferred.is_file() {
        let len = fs::metadata(&preferred)?.len();
        if len < min_size_bytes {
            return Err(AppError::InvalidPackageFile {
                path: preferred.display().to_string(),
                size: len,
            });
        }
        return Ok(preferred);
    }

    let entries = fs::read_dir(pkg_dir).map_err(|_| AppError::PackageNotFound {
        dir: pkg_dir.display().to_string(),
    })?;

    let mut candidates: Vec<(std::time::SystemTime, PathBuf, u64)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let is_msix = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|e| e.eq_ignore_ascii_case("msix"))
            .unwrap_or(false);
        if !is_msix {
            continue;
        }
        let meta = entry.metadata()?;
        let modified = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
        candidates.push((modified, path, meta.len()));
    }

    candidates.sort_by_key(|item| std::cmp::Reverse(item.0));
    let Some((_, newest, size)) = candidates.into_iter().next() else {
        return Err(AppError::PackageNotFound {
            dir: pkg_dir.display().to_string(),
        });
    };

    if size < min_size_bytes {
        return Err(AppError::InvalidPackageFile {
            path: newest.display().to_string(),
            size,
        });
    }

    Ok(newest)
}

/// Validates manifest identity, publisher pinning, architecture compatibility, and Authenticode signer.
/// No caller option (including force) can bypass these checks.
pub fn verify_package_contract(
    manifest: &MsixManifestInfo,
    signature: &SignatureInfo,
    host_arch: &str,
) -> Result<(), AppError> {
    if manifest.name != APP_PACKAGE_NAME {
        return Err(AppError::PublisherMismatch {
            expected: APP_PACKAGE_NAME.to_string(),
            actual: manifest.name.clone(),
        });
    }

    if !manifest.publisher.eq_ignore_ascii_case(APP_PUBLISHER) {
        return Err(AppError::PublisherMismatch {
            expected: APP_PUBLISHER.to_string(),
            actual: manifest.publisher.clone(),
        });
    }

    let pkg_arch = normalize_arch(&manifest.processor_architecture);
    let host_arch = normalize_arch(host_arch);
    if pkg_arch != "neutral" && pkg_arch != host_arch {
        return Err(AppError::ArchitectureMismatch {
            package: pkg_arch,
            host: host_arch,
        });
    }

    if !signature.valid {
        return Err(AppError::SignatureInvalid {
            status: signature.status.clone(),
            reason: signature
                .reason
                .clone()
                .unwrap_or_else(|| "Authenticode verification failed".to_string()),
        });
    }

    let subject = signature.signer_subject.as_deref().unwrap_or("");
    let pinned_cn = parse_x500_rdns(APP_PUBLISHER).remove("CN");
    let signer_cn = parse_x500_rdns(subject).remove("CN");
    if pinned_cn.is_none() || signer_cn != pinned_cn {
        return Err(AppError::PublisherMismatch {
            expected: APP_PUBLISHER.to_string(),
            actual: subject.to_string(),
        });
    }

    Ok(())
}

pub fn compare_msix_versions(a: &str, b: &str) -> Ordering {
    let parse = |v: &str| -> [u64; 4] {
        let mut out = [0u64; 4];
        for (idx, part) in v.trim().split('.').take(4).enumerate() {
            out[idx] = part.parse::<u64>().unwrap_or(0);
        }
        out
    };
    parse(a).cmp(&parse(b))
}

/// Parses an X.500 distinguished name (`CertNameToStrW` / RFC 2253 style) into
/// normalized `KEY -> VALUE` pairs. Handles quoted values with embedded commas,
/// backslash escapes, `ST`/OID key synonyms and unquoted values containing commas.
pub fn parse_x500_rdns(dn: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    let chars: Vec<char> = dn.chars().collect();
    let n = chars.len();
    let mut i = 0;

    while i < n {
        while i < n && (chars[i].is_whitespace() || chars[i] == ',' || chars[i] == ';') {
            i += 1;
        }
        let key_start = i;
        while i < n && chars[i] != '=' {
            i += 1;
        }
        if i >= n {
            break;
        }
        let raw_key: String = chars[key_start..i].iter().collect();
        i += 1;
        while i < n && chars[i].is_whitespace() {
            i += 1;
        }

        let mut value = String::new();
        if i < n && chars[i] == '"' {
            i += 1;
            while i < n {
                match chars[i] {
                    '"' if i + 1 < n && chars[i + 1] == '"' => {
                        value.push('"');
                        i += 2;
                    }
                    '"' => {
                        i += 1;
                        break;
                    }
                    '\\' if i + 1 < n => {
                        value.push(chars[i + 1]);
                        i += 2;
                    }
                    c => {
                        value.push(c);
                        i += 1;
                    }
                }
            }
            while i < n && chars[i] != ',' && chars[i] != ';' {
                i += 1;
            }
        } else {
            while i < n {
                match chars[i] {
                    ',' | ';' => {
                        // A following segment without '=' still belongs to this value
                        // (e.g. unquoted `O=OpenAI, L.L.C., CN=...`).
                        let next_has_eq = chars[i + 1..]
                            .iter()
                            .take_while(|c| **c != ',' && **c != ';')
                            .any(|c| *c == '=');
                        if next_has_eq {
                            break;
                        }
                        value.push(chars[i]);
                        i += 1;
                    }
                    '\\' if i + 1 < n => {
                        value.push(chars[i + 1]);
                        i += 2;
                    }
                    c => {
                        value.push(c);
                        i += 1;
                    }
                }
            }
        }

        let key = normalize_rdn_key(&raw_key);
        let value = value.trim();
        if !key.is_empty() && !value.is_empty() {
            map.insert(key, value.to_string());
        }
    }
    map
}

fn normalize_rdn_key(raw: &str) -> String {
    let upper = raw.trim().to_ascii_uppercase();
    let upper = upper.strip_prefix("OID.").unwrap_or(&upper);
    match upper {
        "CN" | "2.5.4.3" => "CN",
        "O" | "2.5.4.10" => "O",
        "OU" | "2.5.4.11" => "OU",
        "L" | "2.5.4.7" => "L",
        "S" | "ST" | "2.5.4.8" => "S",
        "C" | "2.5.4.6" => "C",
        "SERIALNUMBER" | "2.5.4.5" => "SERIALNUMBER",
        other => other,
    }
    .to_string()
}
