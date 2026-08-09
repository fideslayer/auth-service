use super::openfga::{canonical_resource, relation_for_action};

#[test]
fn canonical_resource_encodes_type_and_id_without_openfga_delimiters() {
    assert_eq!(
        canonical_resource("system", "google:production#1"),
        "resource:73797374656d-676f6f676c653a70726f64756374696f6e2331"
    );
}

#[test]
fn relationship_actions_are_mapped_to_closed_relations() {
    assert_eq!(relation_for_action("view"), Some("viewer"));
    assert_eq!(relation_for_action("edit"), Some("editor"));
    assert_eq!(relation_for_action("manage_access"), Some("owner"));
    assert_eq!(relation_for_action("arbitrary_relation"), None);
}
