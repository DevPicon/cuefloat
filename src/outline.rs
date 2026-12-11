//! Reading styles for slide scripts copied as plain text.
use eframe::egui::{text::LayoutJob, Color32, FontFamily, FontId, TextFormat};

fn slide_title(line: &str) -> bool {
    let Some((number, title)) = line.split_once(" · ") else {
        return false;
    };
    let Some((word, number)) = number.split_once(' ') else {
        return false;
    };
    ["Slide", "Diapositiva"]
        .iter()
        .any(|w| word.eq_ignore_ascii_case(w))
        && number.parse::<u32>().is_ok()
        && !title.trim().is_empty()
}

pub fn parse(source: &str) -> Option<LayoutJob> {
    if source
        .lines()
        .filter(|line| slide_title(line.trim()))
        .take(2)
        .count()
        < 2
    {
        return None;
    }
    let mut job = LayoutJob::default();
    let body = TextFormat {
        font_id: FontId::proportional(1.0),
        color: Color32::WHITE,
        ..Default::default()
    };
    let heading = TextFormat {
        font_id: FontId::new(1.2, FontFamily::Name(crate::markdown::BOLD.into())),
        ..body.clone()
    };
    let cue = TextFormat {
        italics: true,
        color: Color32::LIGHT_BLUE,
        ..body.clone()
    };
    let mut first = true;
    for line in source.split_inclusive('\n') {
        let trimmed = line.trim();
        if slide_title(trimmed)
            || trimmed.contains(" · slides ")
            || (first && trimmed.starts_with("Guion · "))
        {
            job.append(line, 0.0, heading.clone());
        } else if let Some(bullet) = line.strip_prefix("• ") {
            job.append("• ", 0.0, cue.clone());
            job.append(bullet, 0.0, body.clone());
        } else {
            let mut rest = line;
            while let Some((before, action)) = rest.split_once("[Acción:") {
                let Some(end) = action.find(']') else { break };
                job.append(before, 0.0, body.clone());
                let start = before.len();
                let after = start + "[Acción:".len() + end + 1;
                job.append(&rest[start..after], 0.0, cue.clone());
                rest = &rest[after..];
            }
            job.append(rest, 0.0, body.clone());
        }
        first &= trimmed.is_empty();
    }
    Some(job)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn styles_flattened_script_without_rewriting_it() {
        let text = "Guion · Demo\n• Inicio\nSlide 1 · Apertura\nHola [Acción: pausa] otra vez.\nSlide 2 · Final\n[Acción: mirar";
        let job = parse(text).unwrap();
        assert_eq!(job.text, text);
        assert_eq!(
            job.sections
                .iter()
                .filter(|s| s.format.font_id.size > 1.0)
                .count(),
            3
        );
        assert!(job
            .sections
            .iter()
            .any(|s| s.format.italics && &text[s.byte_range.clone()] == "[Acción: pausa]"));
        assert!(parse("Slide 1 · Tema\nMencionar Slide 2 · Final").is_none());
    }
}
