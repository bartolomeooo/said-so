use super::speech::Cut;

const PARAGRAPH_PAUSE: i64 = 150;
const SENTENCE_ENDS: [char; 7] = ['.', '!', '?', '…', '。', '？', '！'];

pub struct Piece {
    pub start: i64,
    pub end: i64,
    pub text: String,
}

impl Piece {
    fn middle(&self) -> i64 {
        (self.start + self.end) / 2
    }
}

pub fn join(pieces: &[Piece], cuts: &[Cut]) -> String {
    let mut text = String::new();
    let mut last = 0;
    for piece in pieces {
        let words = piece.text.trim();
        if !words.chars().any(char::is_alphanumeric) {
            continue;
        }
        if !text.is_empty() {
            let between = |cut: &&Cut| (last..piece.middle()).contains(&cut.at);
            let pause: i64 = cuts.iter().filter(between).map(|cut| cut.removed).sum();
            let paragraph = pause >= PARAGRAPH_PAUSE && text.ends_with(SENTENCE_ENDS);
            text.push_str(if paragraph { "\n\n" } else { " " });
        }
        text.push_str(words);
        last = piece.middle();
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(start: i64, end: i64, text: &str) -> Piece {
        Piece { start, end, text: text.into() }
    }

    #[test]
    fn a_long_pause_after_a_sentence_starts_a_paragraph() {
        let pieces = [
            piece(0, 200, " One."),
            piece(200, 400, " Two."),
            piece(400, 600, " Three"),
            piece(600, 800, " four."),
        ];
        let cuts = [
            Cut { at: 195, removed: 80 },
            Cut { at: 405, removed: 300 },
            Cut { at: 600, removed: 300 },
        ];
        assert_eq!(join(&pieces, &cuts), "One. Two.\n\nThree four.");
    }

    #[test]
    fn noise_gives_no_text() {
        assert_eq!(join(&[], &[]), "");
        assert_eq!(join(&[piece(0, 100, " "), piece(100, 200, " .")], &[]), "");
    }
}
