use wros_deployer::agibot;
use wros_deployer::guest_imports::{check_host_import,ImportAssessment};
use wros_deployer::import_permissions::assess;
use wros_deployer::manifest::{deployment,Permission};
use std::collections::{BTreeMap,BTreeSet};

#[test]
fn public_child_requires_exact_review() {
    let inventory=|field:&str| ImportAssessment::Complete{imports:vec![(agibot::AGILEX_NAMESPACE.into(),field.into())]};
    let empty=BTreeMap::new();
    let edges=BTreeSet::new();
    assert!(assess(&inventory("version"),&edges,&empty).blocked.is_empty());
    assert!(!assess(&inventory("wire.encode"),&edges,&empty).blocked.is_empty());
    assert!(!assess(&inventory("command.submit"),&edges,&empty).blocked.is_empty());
    assert!(check_host_import(agibot::AGILEX_NAMESPACE,"set_version").is_err());
    assert!(check_host_import(agibot::AGILEX_NAMESPACE,"driver.connect").is_err());
    let read=agibot::Route::find("scout_ros@0.3.3:read:/scout_status").unwrap();
    assert!(matches!(Permission::from_key(&read.grant("sample")),Some(Permission::AimdkDriver("sample",_))));
    assert!(Permission::from_key("driver/sample/scout_ros@0.3.3:publish:/scout_status").is_none());
    assert!(Permission::from_key("driver/sample/scout_ros@0.3.3:read:/*").is_none());
}

#[test]
fn attachment_pins_release_operation_and_digest() {
    let route=agibot::Route::find("scout_ros@0.3.3:read:/scout_status").unwrap();
    let digest=route.digest.iter().map(|v|format!("{v:02x}")).collect::<String>();
    let xml=format!(r#"<deployment id="cell"><vm id="body" module="main.wasm" sha256="{hash}" policy="trust.xml" memory-bytes="134217728" pids="8" uid="24001" gid="24001" agilex-version="scout_ros@0.3.3"/><driver id="driver1" file="native.elf" sha256="{hash}" kind="executable" vendor-version="1" hardware-id="x2" elf-signer="vendor.pem"><attachment vm="body" alias="sample" sandbox="driver" uid="24002" gid="24002" contract-sha256="{digest}" memory-bytes="134217728" pids="8" cpu-micros="100000" request-bytes="4096" response-bytes="4096" agilex-peer-uid="24003" agilex-frame-bytes="2097152" agilex-route="{}"/></driver></deployment>"#,route.key,hash="a".repeat(64));
    let parsed=deployment(&xml).unwrap();
    let attachment=parsed.drivers[0].attachment.as_ref().unwrap();
    assert_eq!(attachment.grant(),route.grant("sample"));
    for bad in [xml.replace(&digest,&"b".repeat(64)),xml.replace("agilex-version=\"scout_ros@0.3.3\"","agilex-version=\"scout_ros2@0.1.0\""),
                xml.replace(route.key,"scout_ros@0.3.3:read:/odom"),xml.replace("2097152","4294967295"),xml.replace("agilex-route=","aimdk-route="),xml.replace("agilex-peer-uid=\"24003\"",""),xml.replace("agilex-frame-bytes=","aimdk-frame-bytes=")] {
        assert!(deployment(&bad).is_err());
    }
}
