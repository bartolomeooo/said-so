use crate::audio::Microphone;
use crate::dsp::Frame;
use serde::{Deserialize, Serialize};

pub const HTML: &str = concat!(
    "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\">",
    "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; ",
    "style-src 'unsafe-inline'; script-src 'unsafe-inline'; img-src data:\">",
    "<title>Said So</title><style>",
    include_str!("../ui/style.css"),
    "</style></head>",
    include_str!("../ui/body.html"),
    "<script>",
    include_str!("../ui/stage.js"),
    include_str!("../ui/app.js"),
    "</script></html>"
);

#[derive(Debug, PartialEq, Deserialize)]
#[serde(tag = "ask", content = "with", rename_all = "lowercase")]
pub enum Ask {
    Ready,
    Record,
    Stop,
    Cancel,
    Edit(String),
    Microphone(Option<String>),
    Capture(bool),
    Shortcut(String),
    Download,
    Update,
    Drag,
}

#[derive(Debug, Serialize)]
#[serde(tag = "tell", rename_all = "lowercase")]
pub enum Tell<'a> {
    Hello { platform: &'a str, animations: Option<bool> },
    Setup { part: f32, megabytes: u64, problem: Option<&'a str> },
    Idle { notice: Option<&'a str> },
    Recording { seconds: f32, fresh: bool },
    Sound { frame: &'a Frame },
    Transcribing { seconds: f32, fresh: bool },
    Done { text: &'a str, fresh: bool },
    Microphones { list: &'a [Microphone], default: Option<&'a str>, chosen: Option<&'a str> },
    Shortcut { keys: &'a str, problem: Option<&'a str> },
    Update { version: String, stage: Stage },
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    Offered,
    Installing,
    Failed,
}

impl Tell<'_> {
    pub fn script(&self) -> String {
        format!("tell({})", serde_json::to_string(self).unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requests_from_the_page_are_understood() {
        let parse = |text| serde_json::from_str::<Ask>(text).ok();
        assert_eq!(parse(r#"{"ask":"ready"}"#), Some(Ask::Ready));
        assert_eq!(parse(r#"{"ask":"edit","with":"a\nb"}"#), Some(Ask::Edit("a\nb".into())));
        assert_eq!(parse(r#"{"ask":"microphone","with":null}"#), Some(Ask::Microphone(None)));
        assert_eq!(parse(r#"{"ask":"capture","with":true}"#), Some(Ask::Capture(true)));
        assert_eq!(parse(r#"{"ask":"format"}"#), None);
    }

    #[test]
    fn text_reaches_the_page_as_data() {
        let script = Tell::Done { text: "\"); alert(1); (\"", fresh: true }.script();
        let json = script.strip_prefix("tell(").and_then(|s| s.strip_suffix(')')).unwrap();
        let value: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(value["text"], "\"); alert(1); (\"");
    }

    #[test]
    fn the_page_is_complete() {
        assert!(HTML.contains("function tell("));
        assert!(!HTML.contains("https://"));
    }
}
