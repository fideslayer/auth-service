use crate::error::ServiceError;

pub(crate) fn canonical_resource(resource_type: &str, resource_id: &str) -> String {
    if resource_type == super::super::resource::ENVIRONMENT_PROMPT_LIBRARY_RESOURCE_TYPE {
        return format!(
            "environment_prompt_library:{}",
            hex_encode(resource_id.as_bytes())
        );
    }
    format!(
        "resource:{}-{}",
        hex_encode(resource_type.as_bytes()),
        hex_encode(resource_id.as_bytes())
    )
}

pub(super) fn canonical_workspace(workspace_id: &str) -> String {
    format!("workspace:{}", hex_encode(workspace_id.as_bytes()))
}

pub(super) fn canonical_user(user_id: &str) -> String {
    format!("user:{}", hex_encode(user_id.as_bytes()))
}

pub(super) fn workspace_id_from_object(value: &str) -> Result<Option<String>, ServiceError> {
    value.strip_prefix("workspace:").map(hex_decode).transpose()
}

pub(super) fn user_id_from_user(value: &str) -> Result<Option<String>, ServiceError> {
    value.strip_prefix("user:").map(hex_decode).transpose()
}

fn hex_decode(value: &str) -> Result<String, ServiceError> {
    if !value.len().is_multiple_of(2) {
        return Err(ServiceError::Configuration(
            "invalid OpenFGA canonical identifier".into(),
        ));
    }
    let bytes = (0..value.len())
        .step_by(2)
        .map(|index| {
            u8::from_str_radix(&value[index..index + 2], 16).map_err(|_| {
                ServiceError::Configuration("invalid OpenFGA canonical identifier".into())
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    String::from_utf8(bytes)
        .map_err(|_| ServiceError::Configuration("invalid OpenFGA canonical identifier".into()))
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
