use serde::{Deserialize, Deserializer};
use serde_json::Value;

#[derive(Debug, Deserialize)]
pub struct Envelope<T> {
    pub user: T,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VscodeUser {
    #[serde(default, rename = "userID", deserialize_with = "id_string")]
    pub id: Option<String>,
    pub username: Option<String>,
    pub plan: Option<String>,
    #[serde(default, rename = "appsStatus")]
    pub apps: Vec<App>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct App {
    pub id: String,
    pub name: Option<String>,
    pub lang: Option<String>,
    pub online: Option<bool>,
    #[serde(rename = "clusterName")]
    pub cluster: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct DatabaseList {
    pub data: Vec<Database>,
}

// Field names follow the live API, which differs from the published spec
#[derive(Debug, Clone, Deserialize)]
pub struct Database {
    #[serde(rename = "_id")]
    pub id: String,
    #[serde(default, rename = "userID", deserialize_with = "id_string")]
    pub owner: Option<String>,
    #[serde(default, rename = "projectID", deserialize_with = "id_string")]
    pub project: Option<String>,
    #[serde(rename = "displayName")]
    pub name: Option<String>,
    #[serde(rename = "dbEngine")]
    pub engine: Option<String>,
    #[serde(rename = "vlanPort")]
    pub port: Option<u16>,
    #[serde(rename = "clusterName")]
    pub cluster: Option<String>,
    pub hostname: Option<String>,
    pub inspect: Option<Inspect>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Inspect {
    pub online: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct ProjectResponse {
    pub data: Project,
}

#[derive(Debug, Deserialize)]
pub struct Project {
    pub apps: Vec<ProjectApp>,
}

#[derive(Debug, Deserialize)]
pub struct ProjectApp {
    #[serde(rename = "_id")]
    pub id: String,
}

// An unexpected type must not break the whole answer, so it counts as missing
fn id_string<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<String>, D::Error> {
    Ok(match Value::deserialize(deserializer)? {
        Value::String(id) if !id.trim().is_empty() => Some(id),
        Value::Number(id) => Some(id.to_string()),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_apps_and_databases() {
        let user: Envelope<VscodeUser> = serde_json::from_str(
            r#"{"status":"ok","user":{"username":"exemplo","plan":"Safira","appsStatus":[
                {"id":"1","name":"Bot","type":0,"online":true,"ram":100,"lang":"javascript","clusterName":"fenrir"}]}}"#,
        )
        .unwrap();
        assert_eq!(user.user.apps[0].cluster.as_deref(), Some("fenrir"));

        let list: DatabaseList = serde_json::from_str(
            r#"{"status":"ok","data":[{"_id":"2db","displayName":"Staging","projectID":null,
                "dbType":"postgresql","dbEngine":"postgres","vlanPort":5432,"clusterName":"BOLT","hostname":"pedro042",
                "inspect":{"online":true,"ExitCode":0}}]}"#,
        )
        .unwrap();
        assert_eq!(list.data[0].engine.as_deref(), Some("postgres"));
        assert_eq!(list.data[0].port, Some(5432));
        assert_eq!(list.data[0].inspect.as_ref().unwrap().online, Some(true));
    }
}
