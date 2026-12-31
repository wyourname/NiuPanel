use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

fn deserialize_explicit_null<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Some(Option::<T>::deserialize(deserializer)?))
}

#[derive(Deserialize, ToSchema, IntoParams)]
pub struct TaskVariable {
    pub key: String,
    pub value: String,
}

#[derive(Deserialize, Default, ToSchema, IntoParams)]
pub struct QueryParams {
    pub page: Option<u64>,
    pub page_size: Option<u64>,
    pub q: Option<String>,
    pub status: Option<String>,
}

#[derive(Deserialize, ToSchema, IntoParams)]
pub struct LogPagination {
    pub offset: Option<u64>,
    pub limit: Option<u64>,
}

#[derive(Serialize, ToSchema)]
pub struct LogResponse {
    pub content: String,
    pub total_size: u64,
    pub offset: u64,
    pub length: u64,
}

#[derive(Deserialize, ToSchema)]
pub struct DeleteTaskParams {
    pub delete_var: Option<bool>,
    pub delete_script: Option<bool>,
}

#[derive(Deserialize, ToSchema)]
pub struct PaginationSettingRequest {
    pub page_size: u64,
}

#[derive(Deserialize, ToSchema)]
pub struct CreateTaskRequest {
    pub name: String,
    pub path: Option<String>,
    pub command: Option<String>,
    pub description: Option<String>,
    pub env_type: String,
    pub env_version: Option<String>,
    #[schema(value_type = Option<Object>)]
    pub tags: Option<serde_json::Value>,
    pub cron_schedule: Option<String>,
    pub requirements: Option<String>,
    pub variables: Option<Vec<TaskVariable>>,
    pub notify: Option<bool>,
    pub cpu_limit: Option<i32>,
    pub timeout_sec: Option<i32>,
    pub memory_limit: Option<i32>,
    pub trigger_next_tasks: Option<Vec<i32>>,
    #[schema(value_type = Option<Object>)]
    pub random_config: Option<serde_json::Value>,
}

impl CreateTaskRequest {
    pub(super) fn with_downloaded_script(mut self, filename: String) -> Self {
        // A source switch must not retain a command or path from the previous source.
        self.path = Some(filename);
        self.command = None;
        self
    }
}

#[derive(Deserialize, Default, ToSchema)]
pub struct UpdateTaskRequest {
    pub name: Option<String>,
    pub path: Option<String>,
    pub command: Option<String>,
    pub description: Option<String>,
    pub env_type: Option<String>,
    pub env_version: Option<String>,
    #[schema(value_type = Option<Object>)]
    pub tags: Option<serde_json::Value>,
    pub cron_schedule: Option<String>,
    pub requirements: Option<String>,
    pub variables: Option<Vec<TaskVariable>>,
    pub notify: Option<bool>,
    pub enabled: Option<bool>,
    pub cpu_limit: Option<i32>,
    pub timeout_sec: Option<i32>,
    pub memory_limit: Option<i32>,
    pub trigger_next_tasks: Option<Vec<i32>>,
    #[schema(value_type = Option<Object>)]
    #[serde(default, deserialize_with = "deserialize_explicit_null")]
    pub random_config: Option<Option<serde_json::Value>>,
}

#[derive(Deserialize, ToSchema)]
pub struct BatchIdRequest {
    pub ids: Vec<i32>,
}

#[derive(Deserialize, ToSchema)]
pub struct QuickCreateUrlRequest {
    pub url: String,
    pub task: Option<CreateTaskRequest>,
}

#[cfg(test)]
mod tests {
    use super::QuickCreateUrlRequest;
    use serde_json::json;

    #[test]
    fn url_creation_accepts_legacy_url_only_payload() {
        let request: QuickCreateUrlRequest = serde_json::from_value(json!({
            "url": "https://example.com/script.py"
        }))
        .expect("legacy URL request");
        assert!(request.task.is_none());
    }

    #[test]
    fn downloaded_script_keeps_task_configuration_and_replaces_only_source() {
        let request: QuickCreateUrlRequest = serde_json::from_value(json!({
            "url": "https://example.com/script.py",
            "task": {
                "name": "Custom URL task", "description": "User description",
                "env_type": "python", "env_version": "3.13",
                "path": "previous.js", "command": "echo previous",
                "cron_schedule": "0 8 * * 1-5", "notify": true,
                "requirements": "httpx", "cpu_limit": 50,
                "timeout_sec": 120, "memory_limit": 256,
                "trigger_next_tasks": [2, 3],
                "variables": [{ "key": "TOKEN", "value": "secret=123" }]
            }
        }))
        .expect("configured URL request");
        let task = request
            .task
            .expect("task configuration")
            .with_downloaded_script("script_unique.py".to_owned());
        assert_eq!(task.path.as_deref(), Some("script_unique.py"));
        assert!(task.command.is_none());
        assert_eq!(task.name, "Custom URL task");
        assert_eq!(task.description.as_deref(), Some("User description"));
        assert_eq!(task.env_type, "python");
        assert_eq!(task.env_version.as_deref(), Some("3.13"));
        assert_eq!(task.cron_schedule.as_deref(), Some("0 8 * * 1-5"));
        assert_eq!(task.notify, Some(true));
        assert_eq!(task.requirements.as_deref(), Some("httpx"));
        assert_eq!(task.cpu_limit, Some(50));
        assert_eq!(task.timeout_sec, Some(120));
        assert_eq!(task.memory_limit, Some(256));
        assert_eq!(task.trigger_next_tasks, Some(vec![2, 3]));
        assert!(task.random_config.is_none());
        let variables = task.variables.expect("task variables");
        assert_eq!(variables[0].key, "TOKEN");
        assert_eq!(variables[0].value, "secret=123");
    }

    #[test]
    fn url_creation_preserves_manual_and_random_schedules() {
        for random_config in [
            serde_json::Value::Null,
            json!({
                "start": "09:00", "end": "18:00", "count": 3
            }),
        ] {
            let request: QuickCreateUrlRequest = serde_json::from_value(json!({
                "url": "https://example.com/script.sh",
                "task": { "name": "Schedule", "env_type": "sh",
                    "cron_schedule": "", "random_config": random_config }
            }))
            .expect("schedule request");
            let task = request
                .task
                .expect("schedule configuration")
                .with_downloaded_script("script_unique.sh".to_owned());
            assert_eq!(task.cron_schedule.as_deref(), Some(""));
            assert_eq!(
                task.random_config,
                if random_config.is_null() {
                    None
                } else {
                    Some(random_config)
                }
            );
        }
    }
}
