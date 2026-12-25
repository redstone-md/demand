use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use serde_json::json;
use voltrs::Result;
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::CurseForgeService;
use crate::auth::domain::{Registration, SettingRepository};
use crate::clouds::application::Sealer;
use crate::curseforge::domain::{Class, KeySource, ModLoader, Search, Sort};
use crate::curseforge::infrastructure::Api;

#[derive(Default)]
struct Settings(Mutex<HashMap<String, String>>);

#[async_trait]
impl SettingRepository for Settings {
    async fn registration(&self) -> Result<Registration> {
        Ok(Registration::default())
    }

    async fn set_registration(&self, _: Registration) -> Result<()> {
        Ok(())
    }

    async fn value(&self, key: &str) -> Result<Option<String>> {
        Ok(self.0.lock().unwrap().get(key).cloned())
    }

    async fn set_value(&self, key: &str, value: Option<&str>) -> Result<()> {
        let mut values = self.0.lock().unwrap();
        match value {
            Some(value) => values.insert(key.into(), value.into()),
            None => values.remove(key),
        };
        Ok(())
    }
}

fn service(server: &MockServer, settings: Arc<Settings>, environment: Option<&str>) -> CurseForgeService {
    let key = "BwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwc=";
    let sealer = Sealer::load(Some(key), std::path::Path::new("/nonexistent")).unwrap();
    CurseForgeService::new(Api::new(Some(&server.uri())), settings, Some(sealer), environment.map(str::to_owned), None)
}

#[tokio::test]
async fn a_key_is_stored_sealed_only_after_the_api_accepts_it() {
    let server = MockServer::start().await;
    let game = || Mock::given(method("GET")).and(path("/v1/games/432"));
    game().and(header("x-api-key", "good")).respond_with(ResponseTemplate::new(200)).mount(&server).await;
    game().respond_with(ResponseTemplate::new(403)).with_priority(9).mount(&server).await;
    let settings = Arc::new(Settings::default());
    let service = service(&server, settings.clone(), None);

    let refused = service.save_key("bad").await.unwrap_err();
    assert!(refused.field_errors().unwrap().contains_key("key"));
    assert_eq!(service.key_source().await.unwrap(), KeySource::None);

    service.save_key(" good ").await.unwrap();
    assert_eq!(service.key_source().await.unwrap(), KeySource::Stored);
    assert!(settings.0.lock().unwrap().values().all(|stored| !stored.contains("good")));
    assert_eq!(service.key().await.unwrap(), "good");
}

#[tokio::test]
async fn the_key_of_the_build_serves_only_until_the_instance_has_its_own() {
    let server = MockServer::start().await;
    Mock::given(path("/v1/games/432")).respond_with(ResponseTemplate::new(200)).mount(&server).await;
    let mut service = service(&server, Arc::default(), None);
    service.built_in = Some("built-in");
    assert_eq!(
        (service.key_source().await.unwrap(), service.key().await.unwrap()),
        (KeySource::BuiltIn, "built-in".into())
    );
    service.save_key("own").await.unwrap();
    assert_eq!((service.key_source().await.unwrap(), service.key().await.unwrap()), (KeySource::Stored, "own".into()));
    service.forget_key().await.unwrap();
    assert_eq!(service.key().await.unwrap(), "built-in");
}

#[tokio::test]
async fn a_search_sends_the_filters_and_reads_projects_that_forbid_downloads() {
    let server = MockServer::start().await;
    let answer = json!({
        "data": [{ "id": 7, "name": "Pack", "slug": "pack", "downloadCount": 1.2e6, "allowModDistribution": false,
            "links": { "websiteUrl": "https://www.curseforge.com/minecraft/modpacks/pack" } }],
        "pagination": { "index": 0, "pageSize": 20, "resultCount": 1, "totalCount": 41 }
    });
    Mock::given(path("/v1/mods/search"))
        .and(header("x-api-key", "env"))
        .and(query_param("gameId", "432"))
        .and(query_param("classId", "4471"))
        .and(query_param("searchFilter", "sky"))
        .and(query_param("modLoaderType", "6"))
        .and(query_param("gameVersion", "1.21.1"))
        .and(query_param("sortField", "6"))
        .respond_with(ResponseTemplate::new(200).set_body_json(answer).set_delay(Duration::from_millis(100)))
        .expect(2)
        .mount(&server)
        .await;
    let service = service(&server, Arc::default(), Some("env"));
    let search = Search {
        class: Class::Modpacks,
        query: " sky ".into(),
        category: None,
        game_version: Some("1.21.1".into()),
        loader: Some(ModLoader::NeoForge),
        sort: Sort::Downloads,
        offset: 0,
        limit: 20,
    };
    // Two at once share a request; a later one asks again, since nothing may be kept.
    let (found, twin) = tokio::join!(service.search(&search), service.search(&search));
    let found = found.unwrap();
    assert_eq!(twin.unwrap().total, 41);
    assert_eq!((found.total, found.items[0].id, found.items[0].distributable()), (41, 7, false));
    service.search(&search).await.unwrap();
}

#[tokio::test]
async fn files_come_by_id_and_a_missing_download_address_stays_missing() {
    let server = MockServer::start().await;
    let file = |id: u32, url: Option<&str>| {
        json!({ "id": id, "modId": 1, "fileName": "a.jar", "downloadUrl": url, "releaseType": 1,
            "hashes": [{ "value": "aa", "algo": 2 }, { "value": "bb", "algo": 1 }],
            "gameVersions": ["1.20.1", "Forge", "Server"], "serverPackFileId": 0 })
    };
    let answer = json!({ "data": [file(1, Some("https://edge.forgecdn.net/files/1/a.jar")), file(2, None)] });
    Mock::given(method("POST"))
        .and(path("/v1/mods/files"))
        .and(body_json(json!({ "fileIds": [1, 2, 3] })))
        .respond_with(ResponseTemplate::new(200).set_body_json(answer))
        .mount(&server)
        .await;
    let files = service(&server, Arc::default(), Some("env")).files_by_id(&[1, 2, 3]).await.unwrap();
    assert_eq!(files.len(), 2);
    assert_eq!((files[&1].sha1(), files[&2].url(), files[&2].server_pack()), (Some("bb"), None, None));
    assert_eq!(files[&1].minecraft_versions().collect::<Vec<_>>(), ["1.20.1"]);
}

/// Reads real records through every call: `CURSEFORGE_API_KEY=… cargo test -p demand-control live_ -- --ignored`.
#[tokio::test]
#[ignore = "needs CURSEFORGE_API_KEY and the network"]
async fn live_the_real_api_answers_every_call() {
    let key = std::env::var("CURSEFORGE_API_KEY").unwrap();
    let service = CurseForgeService::new(Api::new(None), Arc::new(Settings::default()), None, Some(key), None);
    for class in [Class::Modpacks, Class::Worlds, Class::Mods] {
        let search = Search {
            class,
            query: String::new(),
            category: None,
            game_version: Some("1.20.1".into()),
            loader: None,
            sort: Sort::Popularity,
            offset: 0,
            limit: 5,
        };
        let found = service.search(&search).await.unwrap();
        assert!(found.total > 0 && !service.categories(class).await.unwrap().is_empty());
        let project = service.project(found.items[0].id).await.unwrap();
        assert!(!service.description(project.id).await.unwrap().is_empty());
        let files = service.files(project.id, None, None, 0, 5).await.unwrap();
        let ids: Vec<u32> = files.items.iter().map(|file| file.id).collect();
        assert_eq!(service.files_by_id(&ids).await.unwrap().len(), ids.len());
        assert_eq!(service.projects(&[project.id]).await.unwrap().len(), 1);
        service.changelog(project.id, ids[0]).await.unwrap();
        let file = service.file(project.id, ids[0]).await.unwrap();
        println!("{} {} {} {:?} {:?}", project.id, project.name, file.file_name, file.game_versions, file.url());
        if let Some(url) = file.url() {
            let direct = service.direct_url(url).await.unwrap();
            assert!(direct.starts_with("https://mediafilez.forgecdn.net/"), "{direct}");
        }
    }
}
