pub(crate) fn canonical_resource(resource_type: &str, resource_id: &str) -> String {
    format!(
        "resource:{}-{}",
        hex_encode(resource_type.as_bytes()),
        hex_encode(resource_id.as_bytes())
    )
}

pub(crate) fn relation_for_action(action: &str) -> Option<&'static str> {
    match action {
        "view" | "read" => Some("viewer"),
        "edit" | "update" | "run" => Some("editor"),
        "manage_access" | "delete" => Some("owner"),
        _ => None,
    }
}

fn hex_encode(value: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(value.len() * 2);
    for byte in value {
        output.push(DIGITS[(byte >> 4) as usize] as char);
        output.push(DIGITS[(byte & 0x0f) as usize] as char);
    }
    output
}
