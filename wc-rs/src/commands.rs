use std::{error::Error, fs::{self, File}, io::{self, BufRead, BufReader}, path::Path};

use regex::Regex;

pub fn count_bytes(path: &Path) -> Result<u64, io::Error> {
    Ok(fs::metadata(path)?.len())
}

pub fn count_chars(path: &Path) -> Result<usize, io::Error> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut count = 0;

    for line in reader.lines() {
        count += line?.chars().count();
    }

    Ok(count)
}

pub fn count_lines(path: &Path) -> Result<usize, io::Error> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    Ok(reader.lines().count())
}

pub fn count_words(path: &Path) -> Result<usize, Box<dyn Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let re = Regex::new(r"\S+")?;
    let mut count = 0usize;

    for line in reader.lines() {
        let line = line?;
        count += re.find_iter(&line).count();
    }

    Ok(count)
}
