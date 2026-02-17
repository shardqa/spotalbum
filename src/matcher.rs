use regex::Regex;
use unidecode::unidecode;

pub fn normalize_title(title: &str) -> String {
    let mut s = unidecode(title).to_lowercase();
    let suffix_paren = Regex::new(r"\s*[\(\[].*?[\)\]]\s*$").unwrap();
    s = suffix_paren.replace(&s, "").to_string();

    let suffix_dash =
        Regex::new(r"\s*-\s*(remaster(ed)?|live|mono|stereo|deluxe|version)\s*$").unwrap();
    s = suffix_dash.replace(&s, "").to_string();

    let feat = Regex::new(r"\s+(feat\.?|ft\.?|featuring)\s+.*$").unwrap();
    s = feat.replace(&s, "").to_string();

    let non_album = Regex::new(r"[^a-z0-9]+").unwrap();
    s = non_album.replace_all(&s, " ").to_string();

    let multi_space = Regex::new(r"\s+").unwrap();
    s = multi_space.replace_all(&s, " ").trim().to_string();

    s
}
