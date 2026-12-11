use std::collections::{BTreeMap, BTreeSet};
use wros_deployer::agibot::{Route, KUKA_NAMESPACE};
use wros_deployer::guest_imports::{check_host_import, ImportAssessment};
use wros_deployer::import_permissions::assess;
use wros_deployer::manifest::deployment;

#[test]
fn own_version_is_available_before_any_driver_grant() {
    let grants = BTreeMap::new();
    let edges = BTreeSet::new();
    for field in ["version", "profile", "wire.encode", "wire.decode", "feedback.submit", "feedback.take", "command.submit", "command.result"] {
        let inventory = ImportAssessment::Complete {
            imports: vec![(KUKA_NAMESPACE.to_owned(), field.to_owned())],
        };
        assert_eq!(assess(&inventory, &edges, &grants).blocked.is_empty(), matches!(field, "version" | "profile"));
    }
    assert!(check_host_import(KUKA_NAMESPACE, "set_version").is_err());
}

#[test]
fn cyclic_feedback_attachment_binds_its_route_version_and_peer() {
    let route = Route::find("fri@2.7.0:read:/fri/FRIMonitoringMessage").unwrap();
    let digest = route.digest.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    let xml = format!(r#"<deployment id="cell">
       <vm id="robot" module="main.wasm" sha256="{hash}" policy="trust.xml" memory-bytes="134217728" pids="8" uid="24001" gid="24001" kuka-version="fri@2.7.0"/>
       <driver id="controller" file="kuka.elf" sha256="{hash}" kind="executable" vendor-version="1" hardware-id="kuka" elf-signer="vendor.pem">
         <attachment vm="robot" alias="state" sandbox="driver" uid="24002" gid="24002" contract-sha256="{digest}" memory-bytes="134217728" pids="8" cpu-micros="100000" request-bytes="4096" response-bytes="4096" kuka-peer-uid="24003" kuka-frame-bytes="4096" kuka-route="{key}"/>
       </driver></deployment>"#, key=route.key, hash="a".repeat(64));
    let parsed = deployment(&xml).unwrap();
    assert_eq!(parsed.drivers[0].attachment.as_ref().unwrap().grant(), route.grant("state"));
    for bad in [
        xml.replace(&digest, &"0".repeat(64)),
        xml.replace("kuka-version=\"fri@2.7.0\"", "kuka-version=\"fri@1.11.0\""),
        xml.replace(":read:/", ":publish:/"),
        xml.replace("kuka-peer-uid=\"24003\"", ""),
        xml.replace("kuka-peer-uid=\"24003\"", "kuka-peer-uid=\"4294967295\""),
    ] { assert!(deployment(&bad).is_err()); }
}


#[test]
fn catalogued_routes_retain_the_selected_profile_and_operation() {
    use wros_deployer::agibot::{KUKA_ROUTES, KUKA_VERSIONS};
    let mut releases = BTreeSet::new();
    let mut contracts = BTreeSet::new();
    for route in KUKA_ROUTES {
        let (profile, operation) = route.key.split_once(':').unwrap();
        let (role, endpoint) = operation.split_once(':').unwrap();
        assert!(endpoint.starts_with('/'));
        assert_eq!(route.operation, format!("kuka.{role}"));
        assert_eq!(Route::find(route.key).unwrap().digest, route.digest);
        assert!(contracts.insert(route.digest));
        releases.insert(profile);
    }
    assert_eq!(releases, KUKA_VERSIONS.iter().copied().collect());
}
