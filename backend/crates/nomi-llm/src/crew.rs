use std::future::Future;

tokio::task_local! {
    static CREW_MEMBER: String;
}

pub fn current_crew_member() -> Option<String> {
    CREW_MEMBER.try_with(Clone::clone).ok()
}

pub async fn asked_by<F: Future>(agent_type: &str, call: F) -> F::Output {
    CREW_MEMBER.scope(agent_type.to_string(), call).await
}
