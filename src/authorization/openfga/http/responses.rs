use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct OpenFgaCheckResponse {
    pub(crate) allowed: bool,
}

#[derive(Deserialize)]
pub(crate) struct OpenFgaListObjectsResponse {
    pub(crate) objects: Vec<String>,
}

#[derive(Deserialize)]
pub(crate) struct OpenFgaReadResponse {
    pub(crate) tuples: Vec<OpenFgaTuple>,
}

#[derive(Deserialize)]
pub(crate) struct OpenFgaTuple {
    pub(crate) key: OpenFgaTupleKey,
}

#[derive(Deserialize)]
pub(crate) struct OpenFgaTupleKey {
    pub(crate) user: String,
    pub(crate) relation: String,
    #[allow(dead_code)]
    pub(crate) object: String,
}
