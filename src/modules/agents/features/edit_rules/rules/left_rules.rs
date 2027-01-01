use super::agents_markdown::RULES_HEADER;

const LINE_BREAK: char = '\n';
const LIST_LINE_STARTS: [&str; 2] = ["- ", "  "];

#[must_use]
pub fn cut_out_left_rules(text: &str, committed_text: &str) -> Option<String> {
    let own_lists = list_rule_lists(committed_text).len();
    let mut kept_text = text.to_owned();
    loop {
        let rule_lists = list_rule_lists(&kept_text);
        if rule_lists.len() <= own_lists {
            break;
        }
        let start = *rule_lists.last()?;
        kept_text = cut_out_list(&kept_text, start);
    }
    if kept_text == text {
        return None;
    }
    if kept_text.trim_end() == committed_text.trim_end() {
        return Some(committed_text.to_owned());
    }
    Some(kept_text)
}

fn list_rule_lists(text: &str) -> Vec<usize> {
    text.match_indices(RULES_HEADER)
        .map(|(start, _)| start)
        .filter(|start| *start == 0 || text[..*start].ends_with(LINE_BREAK))
        .collect()
}

fn cut_out_list(text: &str, start: usize) -> String {
    let list = &text[start + RULES_HEADER.len()..];
    let list_length: usize = list
        .split_inclusive(LINE_BREAK)
        .take_while(|line| {
            LIST_LINE_STARTS
                .iter()
                .any(|line_start| line.starts_with(line_start))
        })
        .map(str::len)
        .sum();
    format!("{}{}", &text[..start], &list[list_length..])
}
