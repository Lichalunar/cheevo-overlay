mod utils;
use utils::api_handler;
use utils::helpers;

use crate::utils::api_handler::APIType;

fn main() {
    let username = helpers::get_data("username");

    let api_key = helpers::get_data("API key");

    let recently_played_games =
        api_handler::api_request(&api_key, APIType::RecentlyPlayedGames { username });

    match recently_played_games {
        Ok(body) => println!("{body}"),
        Err(err) => println!("There was an error with recently: {}", err),
    }
    

    let game_extended_details =
        api_handler::api_request(&api_key, APIType::GameExtendedDetails { game_id: 1 });

    match game_extended_details {
        Ok(body) => println!("{body}"),
        Err(err) => println!("There was an error with extended: {}", err),
    }
}
