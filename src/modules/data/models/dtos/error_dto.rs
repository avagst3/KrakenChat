use serde::Serialize;


#[derive(Serialize)]
pub(crate) struct ErrorDto{
    pub error : String,
}   