use std::{collections::HashMap, sync::Arc};

use super::calendar::{KARTHIS, Karthi};
use crate::research::{Page, Research};

const LONGEST: usize = 3500;

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub name: String,
    pub work: Vec<String>,
}

fn last_word(heading: &str) -> Option<String> {
    let word = heading.split_whitespace().last()?;
    Some(word.chars().take(4).collect())
}

fn entries(page: &Page) -> Option<Vec<Entry>> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for heading in page.lines.iter().filter_map(|l| l.strip_prefix("# ")) {
        *counts.entry(last_word(heading)?).or_default() += 1;
    }
    let (common, _) = counts.into_iter().max_by_key(|(_, count)| *count)?;
    let mut found: Vec<Entry> = vec![];
    let mut sharing = 0;
    for line in &page.lines {
        if let Some(heading) = line.strip_prefix("# ") {
            sharing = 0;
            if last_word(heading).as_ref() == Some(&common) {
                let names = heading.rsplit_once(char::is_whitespace)?.0;
                for name in names.split(" - ") {
                    found.push(Entry {
                        name: name.trim().to_owned(),
                        work: vec![],
                    });
                    sharing += 1;
                }
            }
        } else if line.contains(" : ") || line.contains(": ") {
            for entry in found.iter_mut().rev().take(sharing) {
                entry.work.push(line.clone());
            }
        }
    }
    (found.len() == KARTHIS).then_some(found)
}

pub struct Almanac {
    research: Arc<Research>,
}

impl Almanac {
    pub fn new(research: Arc<Research>) -> Self {
        Self { research }
    }

    pub async fn entry(&self, karthi: &Karthi) -> Option<Entry> {
        let page = self.research.first_page("almanac").await?;
        entries(&page)?.into_iter().nth(karthi.number - 1)
    }

    pub async fn name(&self, mut karthi: Karthi) -> Karthi {
        karthi.name = self.entry(&karthi).await.map(|entry| entry.name);
        karthi
    }
}

impl Entry {
    pub fn text(&self) -> Option<String> {
        (!self.work.is_empty()).then(|| self.work.join("\n").chars().take(LONGEST).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_work_come_from_the_page() {
        let mut lines = vec!["# About this page".to_owned()];
        for i in 1..=KARTHIS - 2 {
            lines.push(format!("# Name{i} karthi"));
            lines.push(format!("Paddy : work {i}"));
        }
        lines.push("# Last - Final karthis".into());
        lines.push("Jowar : sow".into());
        lines.push("# See also".into());
        lines.push("Not : work".into());
        let page = Page {
            lines,
            ..Page::default()
        };
        let found = entries(&page).unwrap();
        assert_eq!(found[2].name, "Name3");
        assert_eq!(found[2].work, ["Paddy : work 3"]);
        assert_eq!(found[25].name, "Last");
        assert_eq!(found[26].name, "Final");
        assert_eq!(found[25].work, found[26].work);
        assert_eq!(found[26].work, ["Jowar : sow"]);
        assert_eq!(entries(&Page::default()), None);
    }
}
