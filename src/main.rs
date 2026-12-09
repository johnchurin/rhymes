use std::collections::{BTreeSet, HashMap};
use std::fs::File;
use std::io::{self, BufRead, BufWriter, Write};
use std::path::Path;

const JSON_FILE_NAME: &str = "rhyme_words.json";

pub struct RhymeDictionary {
    /// Filter words, only these words considered for this app
    filter_words: BTreeSet<String>,
    /// Maps a word (lowercase) to its possible pronunciations (list of phoneme lists)
    word_to_phones: HashMap<String, Vec<Vec<String>>>,
    /// Maps a rhyming phoneme tail to all words sharing that rhyme
    rhyme_index: HashMap<Vec<String>, Vec<String>>,
}

impl RhymeDictionary {
    /// Loads and indexes a CMUdict file from disk.
    pub fn load_filter_words<P: AsRef<Path>>(path: P) -> BTreeSet<String> {
        let file = File::open(path).expect("Error opening filter file");
        let reader = io::BufReader::new(file);
        let mut filter_words: BTreeSet<String> =  BTreeSet::new();
        for line in reader.lines() {
            let line = line.unwrap();
            let parts: Vec<&str> = line.split(",").collect();
            if parts.len() > 1 && parts[0].chars().all(char::is_lowercase) {    // Valid line
                if let Ok(num) = parts[1].trim().parse::<i64>() && num > 1 && num < 100 {
                    filter_words.insert(parts[0].to_string());
                }
            }
        }
        filter_words
    }
    pub fn from_file<P: AsRef<Path>>(path: P, filter_words: BTreeSet<String>) -> io::Result<Self> {
        let file = File::open(path)?;
        let reader = io::BufReader::new(file);

        let mut word_to_phones: HashMap<String, Vec<Vec<String>>> = HashMap::new();
        let mut rhyme_index: HashMap<Vec<String>, Vec<String>> = HashMap::new();

        for line in reader.lines() {
            let line = line?;
//            println!("{}", &line);
            // Strip inline comments and skip empty lines
            let clean_line = line.split('#').next().unwrap_or("").trim();
            if clean_line.is_empty() {
                continue;
            }

            let mut parts = clean_line.split_whitespace();
            let raw_word = match parts.next() {
                Some(w) => w,
                None => continue,
            };

            // Normalize word: strip pronunciation variant markers like "READ(2)" -> "read"
            let word = raw_word
                .split('(')
                .next()
                .unwrap_or(raw_word)
                .to_lowercase();
            // Skip words not in out list
            if !filter_words.contains(&word) {
                continue;
            }
            let phonemes: Vec<String> = parts.map(String::from).collect();
            if phonemes.is_empty() {
                continue;
            }

            if let Some(tail) = Self::rhyming_part(&phonemes) {
                let tail_vec = tail.to_vec();
                let entries = rhyme_index.entry(tail_vec).or_default();
                if entries.last() != Some(&word) {
                    entries.push(word.clone());
                }
            }

            word_to_phones.entry(word).or_default().push(phonemes);
        }

        Ok(Self {
            filter_words,
            word_to_phones,
            rhyme_index,
        })
    }

    /// Extracts the slice from the last stressed vowel to the end of the word.
    pub fn rhyming_part(phonemes: &[String]) -> Option<&[String]> {
        // 1. Look for the last primary stressed vowel ('1')
        if let Some(idx) = phonemes.iter().rposition(|p| p.ends_with('1')) {
            return Some(&phonemes[idx..]);
        }
        // 2. Fallback to secondary stress ('2')
        if let Some(idx) = phonemes.iter().rposition(|p| p.ends_with('2')) {
            return Some(&phonemes[idx..]);
        }
        // 3. Fallback to any vowel ('0') for unstressed function words
        if let Some(idx) = phonemes.iter().rposition(|p| p.ends_with('0')) {
            return Some(&phonemes[idx..]);
        }
        None
    }

    /// Returns true if any pronunciation of `word_a` rhymes with any pronunciation of `word_b`.
    pub fn do_words_rhyme(&self, word_a: &str, word_b: &str, strict_onset: bool) -> bool {
        let a = word_a.to_lowercase();
        let b = word_b.to_lowercase();

        if a == b {
            return false;
        }

        let (Some(prons_a), Some(prons_b)) =
            (self.word_to_phones.get(&a), self.word_to_phones.get(&b))
        else {
            return false;
        };

        for pa in prons_a {
            for pb in prons_b {
                if Self::pronunciations_rhyme(pa, pb, strict_onset) {
                    return true;
                }
            }
        }
        false
    }

    /// Checks whether two phoneme sequences rhyme.
    pub fn pronunciations_rhyme(pa: &[String], pb: &[String], strict_onset: bool) -> bool {
        let (Some(tail_a), Some(tail_b)) = (Self::rhyming_part(pa), Self::rhyming_part(pb)) else {
            return false;
        };

        if tail_a != tail_b {
            return false;
        }

        if strict_onset {
            // Compare the phoneme immediately preceding the rhyming tail
            let onset_a = pa.len().checked_sub(tail_a.len() + 1).map(|i| &pa[i]);
            let onset_b = pb.len().checked_sub(tail_b.len() + 1).map(|i| &pb[i]);
            if onset_a == onset_b {
                return false;
            }
        }

        true
    }

    /// Finds all words in the dictionary that rhyme with `word`.
    pub fn get_rhymes(&self, word: &str) -> Vec<String> {
        let target = word.to_lowercase();
        let Some(prons) = self.word_to_phones.get(&target) else {
            return Vec::new();
        };

        let mut results = Vec::new();
        for p in prons {
            if let Some(tail) = Self::rhyming_part(p) {
                if let Some(matches) = self.rhyme_index.get(tail) {
                    for m in matches {
                        if m != &target && !results.contains(m) {
                            results.push(m.clone());
                        }
                    }
                }
            }
        }
        results
    }
}
fn build_json(dict: &RhymeDictionary) {
    println!("Writing entries to file {}", JSON_FILE_NAME);
    let file = File::create(JSON_FILE_NAME).expect("Unable to open output file");
    let mut writer = BufWriter::new(file);
    let mut count: usize = 0;
    writer.write("{".as_bytes()).expect("Error writing to JSON");
    let mut first_word = true;
    for word in &dict.filter_words {
        if first_word {
            first_word = false;
        } else {
            writer.write(",".as_bytes()).expect("Error writing to JSON");
        }
        writer.write("\n\"".as_bytes()).expect("Error writing to JSON");
        writer.write(word.to_uppercase().as_bytes()).expect("Error writing to JSON");
        writer.write("\": [".as_bytes()).expect("Error writing to JSON");
        let rhymes = dict.get_rhymes(word);
        let mut first = true;
        let mut rhyme_string: String = "".to_string();
        for rhyme in rhymes {
            if first {
                first = false;
            } else {
                rhyme_string.push(',') ;
            }
            rhyme_string.push('"') ;
            rhyme_string.push_str(&rhyme.to_uppercase());
            rhyme_string.push('"') ;
        }
        writer.write(rhyme_string.as_bytes()).expect("Error writing to JSON");
        writer.write("]".as_bytes()).expect("Error writing to JSON");
        count += 1;
    }
    writer.write("\n}".as_bytes()).expect("Error writing to JSON");
    writer.flush().expect("Error flushing output");
    println!("{count} rhymes created");
}
fn main() -> io::Result<()> {
    // Replace with the path to your downloaded cmudict.dict file
    let dict = RhymeDictionary::from_file("cmudict-0.7b",
                              RhymeDictionary::load_filter_words("full_data_elp_perfect_rhymes.csv"))?;
    build_json(&dict);
    // println!("Rhyme check (orange / door hinge): {}", dict.do_words_rhyme("purple", "curple", true));
    // println!("Rhyme check (hour / our): {}", dict.do_words_rhyme("hour", "our", true));
    // println!("Rhyme check (hour / sour): {}", dict.do_words_rhyme("hour", "sour", true));
    // println!("Rhymes for 'rust': {:?}", dict.get_rhymes("rust"));
    // println!("Rhymes for 'sour': {:?}", dict.get_rhymes("sour"));

    Ok(())
}
