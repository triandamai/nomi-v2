use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Answer {
    pub question_id: String,
    pub values: Vec<String>,
}

#[derive(Deserialize)]
pub struct AnswerRequest {
    pub answers: Vec<Answer>,
}
