mod utils;
use utils::api_handler;
use utils::helpers;

use crate::utils::api_handler::APIType;

fn main() {
    let username = helpers::get_data("username");

    let api_key = helpers::get_data("API key");

    let game_info_and_user_progress =
        api_handler::api_request(&api_key, APIType::GameInfoAndUserProgress { username, game_id: 1 });

    match game_info_and_user_progress {
        Ok(body) => println!("{body}"),
        Err(err) => println!("There was an error with game_info: {}", err),
    }
}
