// Host-only adapter for the same JSON documents used by the Rust backend.
use crate::sdk::{Kind, Package, revision, validate_image_catalog, validate_plan};
use serde_json::Value;

fn packages(document: &Value) -> Vec<Package> {
    assert_eq!(document["schema"], 1);
    assert_eq!(document["platform"], "macos-arm64");
    document["packages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            let minimum_emulator = match p["dependencies"].as_array().unwrap().as_slice() {
                [] => None,
                [dep] => {
                    assert_eq!(dep["package"], "emulator");
                    let min = &dep["minimum_revision"];
                    Some(
                        ["major", "minor", "micro"]
                            .map(|k| min[k].as_str().unwrap().parse().unwrap()),
                    )
                }
                _ => panic!("unexpected dependencies"),
            };
            Package {
                kind: Kind::parse(p["package"].as_str().unwrap()).unwrap(),
                destination: p["destination"].as_str().unwrap().into(),
                revision: revision(p["revision"].as_str().unwrap()).unwrap(),
                minimum_emulator,
                bytes: p["archive_bytes"].as_u64().unwrap(),
                url: p["url"].as_str().unwrap().into(),
            }
        })
        .collect()
}

#[test]
fn bundled_plan_and_image_catalog_match_ported_rules() {
    let plan: Value = serde_json::from_str(include_str!("sdk-install-plan.json")).unwrap();
    let catalog: Value = serde_json::from_str(include_str!("android-images.json")).unwrap();
    validate_plan(&packages(&plan), plan["download_bytes"].as_u64().unwrap()).unwrap();
    let images = packages(&catalog);
    validate_image_catalog(&images).unwrap();
    for image in &images {
        validate_plan(std::slice::from_ref(image), image.bytes).unwrap();
    }
}
