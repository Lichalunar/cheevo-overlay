pub enum APIType {
    RecentlyPlayedGames { username: String },
    GameInfoAndUserProgress { username: String, game_id: u32 },
}

const BASE_URL: &str = "https://retroachievements.org/API/";

impl APIType {
    fn path(&self) -> &'static str {
        match self {
            APIType::RecentlyPlayedGames { .. } => "API_GetUserRecentlyPlayedGames.php",
            APIType::GameInfoAndUserProgress { .. } => "API_GetGameInfoAndUserProgress.php",
        }
    }

    fn query_pairs(&self) -> Vec<(&'static str, String)> {
        match self {
            APIType::RecentlyPlayedGames { username } => {
                vec![("u", username.clone()), ("c", "3".to_owned())]
            }

            APIType::GameInfoAndUserProgress { username,game_id } => {
                vec![("u", username.clone()),("g", game_id.to_string()), ("a", "1".to_owned())]
            }
        }
    }
}

pub fn api_request(api_key: &str, api_type: APIType) -> Result<String, reqwest::Error> {
    let params = api_type.query_pairs();

    let url = format!("{}{}", BASE_URL, api_type.path());

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()?;

    let body = client
        .get(url)
        .query(&params)
        .bearer_auth(api_key)
        .send()
        .map_err(|err| err.without_url())?
        .error_for_status()
        .map_err(|err| err.without_url())?
        .text()
        .map_err(|err| err.without_url())?;
    Ok(body)
}