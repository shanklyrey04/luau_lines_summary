#[derive(Default)]
pub struct LinesResult {
    pub code: usize,
    pub blank: usize,
    pub comment: usize,
}

impl LinesResult {
    pub fn total_lines(&self) -> usize {
        self.code + self.comment + self.blank
    }

    pub fn combine(&mut self, other: &LinesResult) {
        self.code += other.code;
        self.comment += other.comment;
        self.blank += other.blank;
    }
}

pub struct TodoLine {
    pub line_number: usize,
    pub text: String,
}

#[derive(Default)]
pub struct FileResult {
    pub lines: LinesResult,
    pub todos: Vec<TodoLine>,
}

pub fn analyse_text(text: &str) -> FileResult {
    let mut result = FileResult::default();

    let file_lines = text.lines();

    for (line_num, line) in file_lines.enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            result.lines.blank += 1;
        } else if trimmed.starts_with("--") {
            result.lines.comment += 1;
        } else {
            result.lines.code += 1;
        }

        if let Some(mut index) = trimmed.find("TODO:") {
            index += 5;
            let (_, todo_text) = trimmed.split_at(index);

            let todo = TodoLine {
                line_number: line_num + 1,
                text: todo_text.trim().to_string(),
            };

            result.todos.push(todo);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_lines() {
        let text = "local var = 500\n-- comment\n ";
        let result = analyse_text(text);
        assert_eq!(result.lines.code, 1, "Incorrect count on Code lines");
        assert_eq!(result.lines.comment, 1, "Incorrect count on Comment lines");
        assert_eq!(result.lines.blank, 1, "Incorrect count on Blank lines");
        assert!(result.todos.is_empty(), "Incorrect count on Todo's");
    }

    #[test]
    fn todos() {
        let text = "-- TODO: text check\n-- TODO: line check";
        let result = analyse_text(text);
        assert_eq!(result.todos.len(), 2, "Incorrect count on Todo's");
        assert_eq!(result.todos[0].text, "text check", "Incorrect text on Todo");
        assert!(
            result.todos[0].line_number == 1 && result.todos[1].line_number == 2,
            "Incorrect line number on Todo"
        )
    }

    #[test]
    fn comment_trim() {
        let text = "    -- indent";
        let result = analyse_text(text);
        assert_eq!(
            result.lines.comment, 1,
            "Incorrect trimming on Comment line"
        );
    }
}
