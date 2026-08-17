use serde_json::json;

use super::openfga::{
    canonical_resource, check_request, relation_for_action, workspace_write_request,
};

#[test]
fn workspace_write_request_omits_empty_deletes() {
    assert_eq!(
        workspace_write_request("model-1", &[("auth0|user", "owner", "workspace_1")], &[],),
        json!({
            "authorization_model_id": "model-1",
            "writes": {
                "on_duplicate": "ignore",
                "tuple_keys": [{
                    "user": "user:61757468307c75736572",
                    "relation": "owner",
                    "object": "workspace:776f726b73706163655f31"
                }]
            }
        })
    );
}

#[test]
fn canonical_resource_encodes_type_and_id_without_openfga_delimiters() {
    assert_eq!(
        canonical_resource("system", "google:production#1"),
        "resource:73797374656d-676f6f676c653a70726f64756374696f6e2331"
    );
}

#[test]
fn check_request_pins_the_model_and_uses_the_canonical_subject_and_resource() {
    assert_eq!(
        check_request(
            "model-1",
            "user_123",
            "system",
            "google",
            "workspace_1",
            "view",
        ),
        Some(json!({
            "authorization_model_id": "model-1",
            "consistency": "HIGHER_CONSISTENCY",
            "tuple_key": {
                "user": "user:757365725f313233",
                "relation": "viewer",
                "object": "resource:73797374656d-676f6f676c65"
            }
        }))
    );
}

#[test]
fn workspace_prompt_library_check_uses_a_contextual_workspace_tuple() {
    assert_eq!(
        check_request(
            "model-1",
            "user_123",
            "environment_prompt_library",
            "workspace_1",
            "workspace_1",
            "write",
        ),
        Some(json!({
            "authorization_model_id": "model-1",
            "consistency": "HIGHER_CONSISTENCY",
            "tuple_key": {
                "user": "user:757365725f313233",
                "relation": "write",
                "object": "environment_prompt_library:776f726b73706163655f31"
            },
            "contextual_tuples": {
                "tuple_keys": [{
                    "user": "environment_prompt_library:776f726b73706163655f31",
                    "relation": "workspace",
                    "object": "workspace:776f726b73706163655f31"
                }]
            }
        }))
    );
}

#[test]
fn relationship_actions_are_mapped_to_closed_relations() {
    assert_eq!(relation_for_action("system", "view"), Some("viewer"));
    assert_eq!(
        relation_for_action("environment_prompt_library", "read"),
        Some("read")
    );
    assert_eq!(
        relation_for_action("environment_prompt_library", "write"),
        Some("write")
    );
    assert_eq!(
        relation_for_action("environment_prompt_library", "run"),
        None
    );
    assert_eq!(relation_for_action("system", "arbitrary_relation"), None);
}
