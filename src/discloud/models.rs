use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Envelope<T> {
    pub user: T,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VscodeUser {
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
