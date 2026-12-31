use super::{Place, india_post::PostOffice, villages::Village};

const SAME_AREA_KM: f64 = 15.0;
const LIKENESS: f64 = 0.84;

fn distance_km(a: (f64, f64), b: (f64, f64)) -> f64 {
    let x = (b.1 - a.1).to_radians() * ((a.0 + b.0) / 2.0).to_radians().cos();
    let y = (b.0 - a.0).to_radians();
    6371.0 * x.hypot(y)
}

pub fn plain_name(office: &PostOffice) -> String {
    office
        .name
        .split('(')
        .next()
        .unwrap_or_default()
        .trim()
        .to_owned()
}

fn letters(name: &str) -> Vec<char> {
    name.to_lowercase()
        .chars()
        .filter(|c| c.is_alphabetic())
        .collect()
}

fn likeness(a: &str, b: &str) -> f64 {
    let (a, b) = (letters(a), letters(b));
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut corner = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let cost = corner + usize::from(x != y);
            corner = row[j + 1];
            row[j + 1] = cost.min(corner + 1).min(row[j] + 1);
        }
    }
    let longest = a.len().max(b.len()).max(1);
    1.0 - row[b.len()] as f64 / longest as f64
}

pub fn locate(offices: &[PostOffice], candidates: &[Vec<Village>]) -> Vec<Place> {
    let matches: Vec<Vec<&Village>> = offices
        .iter()
        .zip(candidates)
        .map(|(office, found)| {
            let name = plain_name(office);
            found
                .iter()
                .filter(|s| likeness(&s.name, &name) >= LIKENESS)
                .collect()
        })
        .collect();
    let near = |a: &Village, b: &Village| {
        distance_km((a.latitude, a.longitude), (b.latitude, b.longitude)) <= SAME_AREA_KM
    };
    let mut best: Option<(usize, &Village)> = None;
    for candidate in matches.iter().flatten() {
        let support = matches
            .iter()
            .filter(|group| group.iter().any(|s| near(s, candidate)))
            .count();
        if best.is_none_or(|(most, _)| support > most) {
            best = Some((support, candidate));
        }
    }
    let Some((support, hub)) = best else {
        return vec![];
    };
    if support < 2 && offices.len() > 2 {
        return vec![];
    }
    let mut places: Vec<Place> = vec![];
    for (office, group) in offices.iter().zip(&matches) {
        let other_mandal = |s: &Village| {
            let block = office.block.as_deref().unwrap_or_default();
            s.mandal
                .as_deref()
                .is_none_or(|m| likeness(m, block) < LIKENESS)
        };
        let away =
            |s: &Village| distance_km((s.latitude, s.longitude), (hub.latitude, hub.longitude));
        let nearest = group.iter().filter(|s| near(s, hub)).min_by(|a, b| {
            (other_mandal(a), away(a))
                .partial_cmp(&(other_mandal(b), away(b)))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        if let Some(found) = nearest
            && let Some(place) = (**found).clone().into_place()
            && places.iter().all(|p| p.place != place.place)
        {
            places.push(place);
        }
    }
    places
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spelling_differences_are_accepted() {
        assert!(likeness("Nadimicherla", "Nadimcherla") >= LIKENESS);
        assert!(likeness("Nadimikhandriga", "Nadimkandriga") >= LIKENESS);
        assert!(likeness("Pepalavandlapalle", "Pasalavandlapalle") < 0.9);
        assert!(likeness("Tenali", "Tenali") == 1.0);
        assert!(likeness("Kalakada", "Agraharampalle") < 0.4);
    }

    #[test]
    fn distances_are_right() {
        let wrong_pincode_centre = (14.1257, 77.8457);
        let nadimicherla = (13.8324, 78.6840);
        assert!((90.0..105.0).contains(&distance_km(wrong_pincode_centre, nadimicherla)));
    }
}
