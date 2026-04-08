
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkItem {
    pub id: String,
    pub weight: u32,
    pub group: String,
}

pub fn score_items(items: &[WorkItem]) -> HashMap<String, u32> {
    let mut scores = HashMap::new();
    for item in items {
        let multiplier = if item.weight >= 80 { 3 } else if item.weight >= 30 { 2 } else { 1 };
        scores.insert(item.id.clone(), item.weight * multiplier);
    }
    scores
}

pub fn unique_groups(items: &[WorkItem]) -> Vec<String> {
    let mut groups: HashSet<String> = HashSet::new();
    for item in items {
        groups.insert(item.group.clone());
    }
    let mut collected: Vec<String> = groups.into_iter().collect();
    collected.sort();
    collected
}

#[cfg(test)]
mod tests {
    use super::{score_items, unique_groups, WorkItem};

    #[test]
    fn scores_items_by_weight() {
        let items = vec![
            WorkItem { id: "a".into(), weight: 10, group: "core".into() },
            WorkItem { id: "b".into(), weight: 40, group: "core".into() },
            WorkItem { id: "c".into(), weight: 90, group: "edge".into() },
        ];
        let scores = score_items(&items);
        assert_eq!(scores.get("a"), Some(&10));
        assert_eq!(scores.get("b"), Some(&80));
        assert_eq!(scores.get("c"), Some(&270));
    }

    #[test]
    fn returns_sorted_unique_groups() {
        let items = vec![
            WorkItem { id: "a".into(), weight: 10, group: "core".into() },
            WorkItem { id: "b".into(), weight: 40, group: "core".into() },
            WorkItem { id: "c".into(), weight: 90, group: "edge".into() },
        ];
        assert_eq!(unique_groups(&items), vec!["core".to_string(), "edge".to_string()]);
    }
}
