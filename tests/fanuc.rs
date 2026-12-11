use std::collections::{BTreeMap, BTreeSet};
use wros_deployer::agibot::{Route, FANUC_NAMESPACE};
use wros_deployer::guest_imports::{check_host_import, ImportAssessment};
use wros_deployer::import_permissions::assess;
use wros_deployer::manifest::deployment;

#[test]
fn own_version_is_available_before_any_driver_grant() {
    let grants = BTreeMap::new();
    let edges = BTreeSet::new();
    for field in ["version", "profile", "wire.encode", "feedback.take", "command.submit"] {
        let inventory = ImportAssessment::Complete {
            imports: vec![(FANUC_NAMESPACE.to_owned(), field.to_owned())],
        };
        assert_eq!(assess(&inventory, &edges, &grants).blocked.is_empty(), matches!(field, "version" | "profile"));
    }
    assert!(check_host_import(FANUC_NAMESPACE, "set_version").is_err());
}

#[test]
fn stream_motion_attachment_binds_its_route_version_and_peer() {
    let route = Route::find("jazzy@2.5.0:read:/stream_motion/robot_status_packet").unwrap();
    let digest = route.digest.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    let xml = format!(r#"<deployment id="cell">
       <vm id="robot" module="main.wasm" sha256="{hash}" policy="trust.xml" memory-bytes="134217728" pids="8" uid="24001" gid="24001" fanuc-version="jazzy@2.5.0"/>
       <driver id="controller" file="fanuc.elf" sha256="{hash}" kind="executable" vendor-version="1" hardware-id="fanuc" elf-signer="vendor.pem">
         <attachment vm="robot" alias="state" sandbox="driver" uid="24002" gid="24002" contract-sha256="{digest}" memory-bytes="134217728" pids="8" cpu-micros="100000" request-bytes="4096" response-bytes="4096" fanuc-peer-uid="24003" fanuc-frame-bytes="4096" fanuc-route="{key}"/>
       </driver></deployment>"#, key=route.key, hash="a".repeat(64));
    let parsed = deployment(&xml).unwrap();
    assert_eq!(parsed.drivers[0].attachment.as_ref().unwrap().grant(), route.grant("state"));
    for bad in [
        xml.replace(&digest, &"0".repeat(64)),
        xml.replace("fanuc-version=\"jazzy@2.5.0\"", "fanuc-version=\"humble@1.7.0\""),
        xml.replace(":read:/", ":publish:/"),
        xml.replace("fanuc-peer-uid=\"24003\"", ""),
        xml.replace("fanuc-peer-uid=\"24003\"", "fanuc-peer-uid=\"4294967295\""),
    ] { assert!(deployment(&bad).is_err()); }
}
