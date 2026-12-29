//! Conservative references for package installation/removal; caller holds the Hub lock.
use crate::{Backend, err};
use android_hub_domain::{AndroidVersion, Profile};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

fn entries(path: &Path) -> Result<Vec<PathBuf>, String> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(err(e)),
        Ok(meta) if !meta.is_dir() => {
            return Err("Không quét tham chiếu image qua symlink/file".into());
        }
        _ => (),
    }
    let mut result = Vec::new();
    for item in fs::read_dir(path).map_err(err)?.take(10001) {
        result.push(item.map_err(err)?.path());
    }
    if result.len() > 10000 {
        return Err("Quá nhiều tham chiếu image để quét an toàn".into());
    }
    Ok(result)
}

fn read(path: &Path) -> Result<Value, String> {
    let meta = fs::symlink_metadata(path).map_err(err)?;
    if !meta.is_file() || meta.len() > 8 * 1024 * 1024 {
        return Err("Metadata tham chiếu image không hợp lệ".into());
    }
    serde_json::from_slice(&fs::read(path).map_err(err)?).map_err(err)
}

type References = BTreeMap<AndroidVersion, BTreeSet<String>>;

impl Backend {
    pub(crate) fn image_references(&self, version: AndroidVersion) -> Result<Vec<String>, String> {
        Ok(self
            .scan_image_references()?
            .remove(&version)
            .unwrap_or_default()
            .into_iter()
            .collect())
    }

    // Only share a scan within one locked catalog read. Install and removal always rescan.
    pub(super) fn scan_image_references(&self) -> Result<References, String> {
        let mut result = References::new();
        let mut named_avds = BTreeSet::new();
        if self.registry().exists() {
            for p in self.read_profiles()? {
                self.profile_reference(&p, &format!("Device: {}", p.name), &mut result)?;
                if let Some(image) = &p.image {
                    named_avds.insert((image.version, self.data(&p)));
                }
            }
        }
        // Actual retained AVDs also protect old archives/restore payloads whose profile predates binding.
        for path in entries(&self.avds())? {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or("Tên AVD không hợp lệ")?;
            if name.starts_with(".removed-") {
                if self.restored_archive(&path)? {
                    continue;
                }
                for receipt in ["removed.json", "purging.json"] {
                    let receipt = path.join(receipt);
                    if fs::symlink_metadata(&receipt).is_ok() {
                        let value = read(&receipt)?;
                        let profile: Profile =
                            serde_json::from_value(value["profile"].clone()).map_err(err)?;
                        profile.validate()?;
                        let version = match profile.image {
                            Some(image) => image.version,
                            None => self.image_version_at(&path.join("data.avd"))?,
                        };
                        result
                            .entry(version)
                            .or_default()
                            .insert(format!("Archive: {}", profile.name));
                    }
                }
            }
            let data = if name.starts_with(".removed-") {
                path.join("data.avd")
            } else {
                path.clone()
            };
            if name.ends_with(".avd")
                || [".removed-", ".previous-", ".restore-"]
                    .iter()
                    .any(|prefix| name.starts_with(prefix))
            {
                match fs::symlink_metadata(&data) {
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                    Err(e) => return Err(err(e)),
                    Ok(meta) if !meta.is_dir() => {
                        return Err("Dữ liệu AVD không phải thư mục thật".into());
                    }
                    _ => (),
                }
                let version = self.image_version_at(&data)?;
                if !named_avds.contains(&(version, data)) {
                    result
                        .entry(version)
                        .or_default()
                        .insert(format!("AVD: {name}"));
                }
            }
        }
        for backup in entries(&self.runtime().join("backups"))? {
            // Incomplete backups protect references too. Missing/corrupt metadata fails closed.
            let manifest = read(&backup.join("manifest.json"))?;
            let profile: Profile =
                serde_json::from_value(manifest["profile"].clone()).map_err(err)?;
            profile.validate()?;
            let label = format!("Backup: {}", profile.name);
            let version = match (&profile.image, &manifest["image"]["directory"]) {
                (Some(image), _) => image.version,
                (None, Value::Null) => self.image_version_at(&backup.join("payload"))?,
                (None, Value::String(directory)) => AndroidVersion::ALL
                    .into_iter()
                    .find(|v| v.directory() == directory.trim_end_matches('/'))
                    .ok_or("Backup có image chưa xác định; không gỡ")?,
                _ => return Err("Backup có image chưa xác định; không gỡ".into()),
            };
            result.entry(version).or_default().insert(label);
        }
        for path in entries(&self.runtime())? {
            let name = path.file_name().and_then(|p| p.to_str()).unwrap_or("");
            if ["create-pending-", "restore-pending-", "remove-pending-"]
                .iter()
                .any(|prefix| name.starts_with(prefix))
                && (name.ends_with(".json") || name.ends_with(".json.new"))
                && self.journal_references(&read(&path)?, name, &mut result)? == 0
            {
                return Err("Transaction có image chưa xác định; không gỡ".into());
            }
        }
        Ok(result)
    }

    fn profile_reference(
        &self,
        p: &Profile,
        label: &str,
        result: &mut References,
    ) -> Result<(), String> {
        p.validate()?;
        let version = match &p.image {
            Some(image) => image.version,
            None => self.image_version_at(&self.data(p))?,
        };
        result.entry(version).or_default().insert(label.into());
        Ok(())
    }

    fn journal_references(
        &self,
        value: &Value,
        label: &str,
        result: &mut References,
    ) -> Result<usize, String> {
        let mut count = 0;
        match value {
            Value::Object(values) if values.contains_key("id") && values.contains_key("port") => {
                let profile: Profile = serde_json::from_value(value.clone()).map_err(err)?;
                self.profile_reference(&profile, label, result)?;
                count += 1;
            }
            Value::Object(values) => {
                for value in values.values() {
                    count += self.journal_references(value, label, result)?;
                }
            }
            Value::Array(values) => {
                for value in values {
                    count += self.journal_references(value, label, result)?;
                }
            }
            _ => (),
        }
        Ok(count)
    }
}
