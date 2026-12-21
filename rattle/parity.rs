use crate::{AndroidVersion, Profile};
use android_hub_domain as reference;

#[test]
fn every_port_matches_the_original_validator() {
    let mut original = reference::Profile::standard("hub-test".into(), "Test".into(), 5580);
    let mut ported = Profile::standard("hub-test".into(), "Test".into(), 5580);
    for port in 0..=u16::MAX {
        original.port = port;
        ported.port = port;
        assert_eq!(ported.validate(), original.validate(), "port {port}");
    }
}

#[test]
fn image_packages_match_the_original_catalog() {
    assert_eq!(
        AndroidVersion::ALL.len(),
        reference::AndroidVersion::ALL.len()
    );
    for (new, old) in AndroidVersion::ALL
        .into_iter()
        .zip(reference::AndroidVersion::ALL)
    {
        assert_eq!(new.release(), old.release());
        assert_eq!(new.api(), old.api());
        assert_eq!(new.package(), old.package());
    }
}
