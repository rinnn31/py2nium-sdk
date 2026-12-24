use crate::{Error, Method};

pub(super) const PING: Route = Route {
    method: Method::Get,
    template: "/ping",
};

pub(super) struct Route {
    pub(super) method: Method,
    pub(super) template: &'static str,
}

impl Route {
    pub(super) fn path(&self, parameters: &[&str]) -> Result<String, Error> {
        let mut parameters = parameters.iter();
        let mut path = String::new();
        for segment in self.template.split('/').skip(1) {
            path.push('/');
            if segment.starts_with(':') {
                let value = parameters.next().ok_or_else(parameter_count_error)?;
                match *value {
                    "." => path.push_str("%2E"),
                    ".." => path.push_str("%2E%2E"),
                    _ => encode(value, &mut path),
                }
            } else {
                path.push_str(segment);
            }
        }
        if parameters.next().is_some() {
            return Err(parameter_count_error());
        }
        Ok(path)
    }
}

fn parameter_count_error() -> Error {
    Error::InvalidRequest("incorrect route parameter count".into())
}

pub(super) fn encode_query(query: &[(&str, &str)]) -> Vec<(String, String)> {
    query
        .iter()
        .map(|(key, value)| {
            let mut encoded_key = String::new();
            let mut encoded_value = String::new();
            encode(key, &mut encoded_key);
            encode(value, &mut encoded_value);
            (encoded_key, encoded_value)
        })
        .collect()
}

fn encode(value: &str, output: &mut String) {
    const HEX: &[u8] = b"0123456789ABCDEF";
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            output.push(char::from(byte));
        } else {
            output.push('%');
            output.push(char::from(HEX[usize::from(byte >> 4)]));
            output.push(char::from(HEX[usize::from(byte & 0x0f)]));
        }
    }
}
