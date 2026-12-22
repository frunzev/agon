use serde_json::Value;

const SUCCESS_FIELD: &str = "ok";
const ERROR_FIELD: &str = "error";
const MISSING_OUTCOME: &str = "the reply has neither ok nor error";

pub fn read_success(reply: &Value) -> Result<Value, String> {
    if let Some(success) = reply.get(SUCCESS_FIELD) {
        return Ok(success.clone());
    }
    let message = reply.get(ERROR_FIELD).and_then(Value::as_str);
    Err(message.unwrap_or(MISSING_OUTCOME).into())
}
