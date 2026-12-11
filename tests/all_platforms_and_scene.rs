use std::collections::{BTreeMap, BTreeSet};
use wros_deployer::agibot::{Route, EXTRA_PLATFORMS};
use wros_deployer::guest_imports::{check_host_import, ImportAssessment};
use wros_deployer::import_permissions::assess;
use wros_deployer::manifest::{deployment, recommendations, reviewed_grants, Permission};

#[test]
fn all_twenty_remaining_platforms_enforce_version_codec_and_route_contracts() {
    assert_eq!(EXTRA_PLATFORMS.len(), 20);
    let edges = BTreeSet::new();
    for spec in EXTRA_PLATFORMS {
        let empty = BTreeMap::new();
        for field in [
            "version",
            "profile",
            "wire.encode",
            "wire.decode",
            "feedback.submit",
            "feedback.take",
            "command.submit",
            "command.result",
        ] {
            check_host_import(spec.namespace, field).unwrap();
            let inventory = ImportAssessment::Complete {
                imports: vec![(spec.namespace.to_owned(), field.to_owned())],
            };
            assert_eq!(
                assess(&inventory, &edges, &empty).blocked.is_empty(),
                matches!(field, "version" | "profile"),
                "platform {} field {}",
                spec.id,
                field
            );
        }
        assert!(check_host_import(spec.namespace, "unregistered.op").is_err());

        let mut codec_rights = BTreeMap::new();
        codec_rights.insert(spec.codec.to_owned(), true);
        let codec_inv = ImportAssessment::Complete {
            imports: vec![
                (spec.namespace.to_owned(), "wire.encode".to_owned()),
                (spec.namespace.to_owned(), "wire.decode".to_owned()),
            ],
        };
        assert!(assess(&codec_inv, &edges, &codec_rights).blocked.is_empty());

        let route = spec
            .routes
            .iter()
            .find(|r| r.release() == spec.default_release && r.operation.ends_with(".read"))
            .unwrap();
        assert_eq!(Route::find(route.key).unwrap().digest, route.digest);
        let digest_hex = route.digest.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let xml = format!(
            r#"<deployment id="cell">
               <vm id="robot" module="main.wasm" sha256="{hash}" policy="trust.xml" memory-bytes="134217728" pids="8" uid="24001" gid="24001" {vattr}="{ver}"/>
               <driver id="controller" file="drv.elf" sha256="{hash}" kind="executable" vendor-version="1" hardware-id="hw" elf-signer="vendor.pem">
                 <attachment vm="robot" alias="state" sandbox="driver" uid="24002" gid="24002" contract-sha256="{digest}" memory-bytes="134217728" pids="8" cpu-micros="100000" request-bytes="4096" response-bytes="4096" {pattr}="24003" {fattr}="4096" {rattr}="{key}"/>
               </driver></deployment>"#,
            hash = "a".repeat(64),
            vattr = spec.version_attr,
            ver = spec.default_release,
            digest = digest_hex,
            pattr = spec.peer_attr,
            fattr = spec.frame_attr,
            rattr = spec.route_attr,
            key = route.key
        );
        let parsed = deployment(&xml).unwrap();
        assert_eq!(parsed.drivers[0].attachment.as_ref().unwrap().grant(), route.grant("state"));
        assert!(deployment(&xml.replace(&digest_hex, &"0".repeat(64))).is_err());
    }
}

#[test]
fn universal_scene_resources_and_codecs_roundtrip_through_recommendations() {
    let rec_xml = r#"<recommendations>
        <interface name="capability.open" expose="allow"/>
        <interface name="topic.open" expose="allow"/>
        <interface name="topic.publish" expose="allow"/>
        <interface name="abb.codec" expose="allow"/>
        <interface name="unitree.codec" expose="allow"/>
        <interface name="yaskawa.codec" expose="allow"/>
        <scene-resource type="topic" alias="chatter_pub" target="/chatter" binding="ros-topic" operation="topic.open" access="allow"/>
        <scene-resource type="topic" alias="chatter_pub" target="/chatter" binding="ros-topic" operation="topic.publish" access="allow"/>
        <scene-resource type="service" alias="add_srv" target="/add_two_ints" binding="ros-service" operation="service.submit" access="allow"/>
    </recommendations>"#;
    let rights = recommendations(rec_xml).unwrap();
    assert!(matches!(
        Permission::from_key("scene/topic/chatter_pub//chatter/ros-topic/topic.publish"),
        Some(Permission::SceneOperation { kind: "topic", alias: "chatter_pub", target: "/chatter", binding: "ros-topic", operation: "topic.publish" })
    ));
    let grants = reviewed_grants(&rights).unwrap();
    let chatter = grants.get("chatter_pub").unwrap();
    assert_eq!((chatter.kind, chatter.target, chatter.binding), ("topic", "/chatter", "ros-topic"));
    assert_eq!(chatter.operations, vec!["topic.open", "topic.publish"]);
}
