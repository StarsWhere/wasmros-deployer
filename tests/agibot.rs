use wros_deployer::agibot;
use wros_deployer::guest_imports::{check_host_import,ImportAssessment};
use wros_deployer::import_permissions::assess;
use wros_deployer::manifest::{deployment,Permission};
use std::collections::{BTreeMap,BTreeSet};

#[test]
fn public_child_requires_exact_review() {
    let inventory=|field:&str| ImportAssessment::Complete{imports:vec![(agibot::NAMESPACE.into(),field.into())]};
    let empty=BTreeMap::new();
    let edges=BTreeSet::new();
    assert!(assess(&inventory("version"),&edges,&empty).blocked.is_empty());
    assert!(!assess(&inventory("cdr.encode"),&edges,&empty).blocked.is_empty());
    assert!(!assess(&inventory("command.submit"),&edges,&empty).blocked.is_empty());
    assert!(check_host_import(agibot::NAMESPACE,"set_version").is_err());
    assert!(check_host_import(agibot::NAMESPACE,"driver.connect").is_err());
    let read=agibot::Route::find("1.1.0:read:/aima/hal/imu/chest/state").unwrap();
    assert!(matches!(Permission::from_key(&read.grant("sample")),Some(Permission::AimdkDriver("sample",_))));
    assert!(Permission::from_key("driver/sample/1.1.0:publish:/aima/hal/imu/chest/state").is_none());
    assert!(Permission::from_key("driver/sample/1.1.0:read:/aima/*").is_none());
}

#[test]
fn attachment_pins_release_operation_and_digest() {
    let route=agibot::Route::find("1.1.0:read:/aima/hal/imu/chest/state").unwrap();
    let digest=route.digest.iter().map(|v|format!("{v:02x}")).collect::<String>();
    let xml=format!(r#"<deployment id="cell"><vm id="body" module="main.wasm" sha256="{hash}" policy="trust.xml" memory-bytes="134217728" pids="8" uid="24001" gid="24001" aimdk-version="1.1.0"/><driver id="driver1" file="native.elf" sha256="{hash}" kind="executable" vendor-version="1" hardware-id="x2" elf-signer="vendor.pem"><attachment vm="body" alias="sample" sandbox="driver" uid="24002" gid="24002" contract-sha256="{digest}" memory-bytes="134217728" pids="8" cpu-micros="100000" request-bytes="4096" response-bytes="4096" aimdk-peer-uid="24003" aimdk-frame-bytes="2097152" aimdk-route="{}"/></driver></deployment>"#,route.key,hash="a".repeat(64));
    let parsed=deployment(&xml).unwrap();
    let attachment=parsed.drivers[0].attachment.as_ref().unwrap();
    assert_eq!(attachment.grant(),route.grant("sample"));
    for bad in [xml.replace(&digest,&"b".repeat(64)),xml.replace("aimdk-version=\"1.1.0\"","aimdk-version=\"1.0.0\""),
                xml.replace(route.key,"1.1.0:read:/aima/hal/imu/torso/state"),xml.replace("2097152","4294967295")] {
        assert!(deployment(&bad).is_err());
    }
}
