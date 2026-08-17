use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GreEvent {
    pub transaction_id: Option<String>,
    pub request_id: Option<i64>,
    pub timestamp: Option<String>,
    pub gre_to_client_event: Value,
}

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("invalid JSON in Player.log record")]
    InvalidJson(#[source] serde_json::Error),
}

/// Parses one complete `Player.log` line.
///
/// Non-JSON records and JSON records unrelated to GRE return `Ok(None)`.
/// Malformed JSON after a JSON object prefix returns an error so callers can
/// retain and retry a potentially partial record.
pub fn parse_log_line(line: &str) -> Result<Option<GreEvent>, ParseError> {
    let Some(json_start) = line.find('{') else {
        return Ok(None);
    };

    let value: Value =
        serde_json::from_str(&line[json_start..]).map_err(ParseError::InvalidJson)?;
    let Some(gre_to_client_event) = value.get("greToClientEvent") else {
        return Ok(None);
    };

    Ok(Some(GreEvent {
        transaction_id: value
            .get("transactionId")
            .and_then(Value::as_str)
            .map(str::to_owned),
        request_id: value.get("requestId").and_then(Value::as_i64),
        timestamp: value
            .get("timestamp")
            .and_then(Value::as_str)
            .map(str::to_owned),
        gre_to_client_event: gre_to_client_event.clone(),
    }))
}

#[cfg(test)]
mod tests {
    use super::{ParseError, parse_log_line};

    #[test]
    fn ignores_lines_without_json() {
        assert!(
            parse_log_line("ordinary Unity log message")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn ignores_unrelated_json() {
        assert!(
            parse_log_line(r#"prefix {"message":"hello"}"#)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn parses_prefixed_gre_events() {
        let line = concat!(
            "[UnityCrossThreadLogger] ",
            r#"{"transactionId":"abc","requestId":42,"timestamp":"now","greToClientEvent":{"greToClientMessages":[]}}"#,
        );

        let event = parse_log_line(line).unwrap().unwrap();

        assert_eq!(event.transaction_id.as_deref(), Some("abc"));
        assert_eq!(event.request_id, Some(42));
        assert_eq!(event.timestamp.as_deref(), Some("now"));
    }

    #[test]
    fn reports_incomplete_json() {
        assert!(matches!(
            parse_log_line(r#"prefix {"greToClientEvent":"#),
            Err(ParseError::InvalidJson(_))
        ));
    }
}
