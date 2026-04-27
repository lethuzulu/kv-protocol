use serde::{Deserialize, Serialize};

#[non_exhaustive]
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Command {
    Set { key: String, value: Vec<u8> },
    Get { key: String },
    Delete { key: String },
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Request {
    pub command: Command,
}

pub fn deserialize_request(line: &str) -> Result<Request, serde_json::Error> {
    let request: Request = serde_json::from_str(line)?;
    Ok(request)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json;

    #[test]
    fn deserialize_set_command() {
        let json = r#"{
            "command": {
                "type": "set",
                "key": "foo",
                "value": [1,2,3]
            }
        }"#;

        let req: Request = serde_json::from_str(json).unwrap();

        match req.command {
            Command::Set { key, value } => {
                assert_eq!(key, "foo");
                assert_eq!(value, vec![1, 2, 3]);
            }
            _ => panic!("expected Set command"),
        }
    }

    #[test]
    fn deserialize_get_command() {
        let json = r#"{
            "command": {
                "type": "get",
                "key": "foo"
            }
        }"#;

        let req: Request = serde_json::from_str(json).unwrap();

        match req.command {
            Command::Get { key } => {
                assert_eq!(key, "foo");
            }
            _ => panic!("expected Get command"),
        }
    }

    #[test]
    fn deserialize_delete_command() {
        let json = r#"{
            "command": {
                "type": "delete",
                "key": "foo"
            }
        }"#;

        let req: Request = serde_json::from_str(json).unwrap();

        match req.command {
            Command::Delete { key } => {
                assert_eq!(key, "foo");
            }
            _ => panic!("expected Delete command"),
        }
    }

    #[test]
    fn deserialize_invalid_command_fails() {
        let json = r#"{
            "command": {
                "type": "unknown",
                "key": "foo"
            }
        }"#;

        let result = serde_json::from_str::<Request>(json);

        assert!(result.is_err());
    }

    #[test]
    fn deserialize_valid_request() {
        let line = r#"{
            "command": {
                "type": "get",
                "key": "foo"
            }
        }"#;

        let req = deserialize_request(line).unwrap();

        match req.command {
            crate::request::Command::Get { key } => {
                assert_eq!(key, "foo");
            }
            _ => panic!("expected get"),
        }
    }

    #[test]
    fn deserialize_invalid_request_fails() {
        let line = "invalid json";

        let result = deserialize_request(line);

        assert!(result.is_err());
    }
}
