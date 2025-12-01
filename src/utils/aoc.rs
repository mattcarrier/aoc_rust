use std::{collections::HashMap, env, sync::Arc};

use html2md::parse_html;
use reqwest::{Result, Url, blocking::Client, cookie::Jar};

pub fn create_client() -> Result<Client> {
    let cookie = env::var("AOC_SESSION_COOKIE")
        .expect("Advent of Code session cookie environment variable was not available");

    let jar = Jar::default();
    jar.add_cookie_str(&cookie, &"https://adventofcode.com".parse::<Url>().unwrap());

    Client::builder().cookie_provider(Arc::new(jar)).build()
}

pub fn get_problem_parts(client: &Client, calendar_year: &u16, puzzle_num: &u8) -> Vec<String> {
    // retrieve problem
    let problem_html = get_text(
        client,
        construct_base_url(calendar_year, puzzle_num).as_str(),
        format!(
            "Error retrieving problem for Calendar [{}] Puzzle [{}]",
            calendar_year, puzzle_num
        )
        .as_str(),
        format!(
            "Error parsing text response of the problem for Calendar [{}] Puzzle [{}]",
            calendar_year, puzzle_num
        )
        .as_str(),
    );

    // find articles (each article is a separate part of the problem) and transform to markdown
    Vec::from_iter(
        find_articles(&problem_html)
            .into_iter()
            .map(|x| parse_html(&x))
            .take(2),
    )
}

pub fn get_input(client: &Client, calendar_year: &u16, puzzle_num: &u8) -> String {
    get_text(
        client,
        format!(
            "{}/input",
            construct_base_url(calendar_year, puzzle_num).as_str()
        )
        .as_str(),
        format!(
            "Error retrieving input for Calendar [{}] Puzzle [{}]",
            calendar_year, puzzle_num
        )
        .as_str(),
        format!(
            "Error parsing text response of the input for Calendar [{}] Puzzle [{}]",
            calendar_year, puzzle_num
        )
        .as_str(),
    )
}

pub fn answer(client: &Client, calendar_year: &u16, puzzle_num: &u8, part: u8, answer: i64) {
    let mut params = HashMap::new();
    params.insert("level", part as i64);
    params.insert("answer", answer);

    let resp = client
        .post(format!(
            "{}/answer",
            construct_base_url(calendar_year, puzzle_num)
        ))
        .form(&params)
        .send()
        .expect(
            format!(
                "Error sending answer for Calendar [{}] Puzzle [{}] - level={}&answer={}",
                calendar_year, puzzle_num, part, answer
            )
            .as_str(),
        )
        .text()
        .expect(
            format!(
                "Error parsing text response for the answer to Calendar [{}] Puzzle [{}] - level={}&answer={}",
                calendar_year, puzzle_num, part, answer
            )
            .as_str(),
        );

    println!("{}", find_articles(&resp)[0]);
}

fn find_articles(raw_html: &str) -> Vec<String> {
    let article_indices: Vec<usize> = Vec::from_iter(
        raw_html
            .match_indices("<article")
            .map(|(i, _)| i)
            .collect::<Vec<usize>>(),
    );

    let article_end_indices: Vec<usize> = Vec::from_iter(
        raw_html
            .match_indices("/article>")
            .map(|(i, _)| i + 9)
            .collect::<Vec<usize>>(),
    );

    Vec::from_iter(
        article_indices
            .into_iter()
            .enumerate()
            .map(|(i, x)| String::from(&raw_html[x..article_end_indices[i]])),
    )
}

fn construct_base_url(calendar_year: &u16, puzzle_num: &u8) -> String {
    format!(
        "https://adventofcode.com/{}/day/{}",
        calendar_year, puzzle_num
    )
}

fn get_text(client: &Client, url: &str, send_expect: &str, text_expect: &str) -> String {
    client
        .get(url)
        .send()
        .expect(send_expect)
        .text()
        .expect(text_expect)
}
