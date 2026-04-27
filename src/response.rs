use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum Response {
    Ok(ResponseBody),
    Err { message: String },
}

#[non_exhaustive]
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ResponseBody {
    Set,
    Get(GetPayload),
    Delete(DeletePayload),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GetPayload {
    Found(Vec<u8>),
    NotFound,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeletePayload {
    Removed,
    NotFound,
}

pub fn serialize_response(response: Response) -> Result<Vec<u8>, serde_json::Error> {
    let mut bytes = serde_json::to_vec(&response)?;
    bytes.push(b'\n');
    Ok(bytes)
}

impl From<ResponseBody> for Response {
    fn from(value: ResponseBody) -> Self {
        Response::Ok(value)
    }
}

impl From<GetPayload> for Response {
    fn from(value: GetPayload) -> Self {
        Response::Ok(ResponseBody::Get(value))
    }
}

impl From<DeletePayload> for Response {
    fn from(value: DeletePayload) -> Self {
        Response::Ok(ResponseBody::Delete(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::response::{GetPayload, Response, ResponseBody};
    use serde_json;

    #[test]
    fn serialize_set_response() {
        let resp = Response::from(ResponseBody::Set);

        let json = serde_json::to_string(&resp).unwrap();

        assert!(json.contains(r#""status":"ok""#));
        assert!(json.contains(r#""type":"set""#));
    }

    #[test]
    fn serialize_get_found() {
        let resp = Response::from(GetPayload::Found(vec![1, 2, 3]));

        let json = serde_json::to_string(&resp).unwrap();

        assert!(json.contains(r#""status":"ok""#));
        assert!(json.contains(r#""type":"get""#));
        assert!(json.contains("[1,2,3]"));
    }

    #[test]
    fn serialize_get_not_found() {
        let resp = Response::from(GetPayload::NotFound);

        let json = serde_json::to_string(&resp).unwrap();

        assert!(json.contains(r#""not_found""#));
    }

    #[test]
    fn serialize_delete_removed() {
        let resp = Response::from(DeletePayload::Removed);

        let json = serde_json::to_string(&resp).unwrap();

        assert!(json.contains(r#""type":"delete""#));
    }

    #[test]
    fn serialize_error_response() {
        let resp = Response::Err {
            message: "failure".to_string(),
        };

        let json = serde_json::to_string(&resp).unwrap();

        assert!(json.contains(r#""status":"err""#));
        assert!(json.contains("failure"));
    }

    #[test]
    fn serialize_response_appends_newline() {
        let resp = Response::from(ResponseBody::Set);

        let bytes = serialize_response(resp).unwrap();

        assert_eq!(*bytes.last().unwrap(), b'\n');
    }

    #[test]
    fn serialize_ok_response() {
        let resp = Response::from(GetPayload::Found(vec![1, 2]));

        let bytes = serialize_response(resp).unwrap();
        let s = String::from_utf8(bytes).unwrap();

        assert!(s.contains(r#""status":"ok""#));
        assert!(s.contains("[1,2]"));
    }
}
