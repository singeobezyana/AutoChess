use std::collections::{BTreeMap, BTreeSet};

use hexx::Hex;
use serde::{Deserialize, Serialize};

use crate::elements::Element;

/// A directed Five-Element Generation Link (相生连线) between two adjacent allied units:
/// `source` generates (生) `target` (金→水→木→火→土→金).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GenerationLink {
    pub source_id: u32,
    pub target_id: u32,
    pub source_hex: Hex,
    pub target_hex: Hex,
    pub source_elem: Element,
    pub target_elem: Element,
}

/// Result of analyzing a team's Five-Element Hex Formation (五行相生阵法).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FormationAnalysis {
    /// All directed adjacent generation links (A generates B).
    pub links: Vec<GenerationLink>,
    /// Unit IDs participating in a 5-element continuous generation chain ("五行轮转"):
    /// Attacks become Chaos element + +15% all attributes!
    pub wuxing_cycle_units: BTreeSet<u32>,
}

impl FormationAnalysis {
    /// Analyze a team's placed units `(unit_runtime_id, hex, element)`.
    pub fn analyze(units: &[(u32, Hex, Element)]) -> Self {
        let mut links = Vec::new();
        let mut adj: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        let mut elem_of: BTreeMap<u32, Element> = BTreeMap::new();

        for &(id, _, elem) in units {
            elem_of.insert(id, elem);
        }

        for &(id_a, hex_a, elem_a) in units {
            for &(id_b, hex_b, elem_b) in units {
                if id_a == id_b {
                    continue;
                }
                if hex_a.unsigned_distance_to(hex_b) == 1 && elem_a.generates(elem_b) {
                    links.push(GenerationLink {
                        source_id: id_a,
                        target_id: id_b,
                        source_hex: hex_a,
                        target_hex: hex_b,
                        source_elem: elem_a,
                        target_elem: elem_b,
                    });
                    adj.entry(id_a).or_default().push(id_b);
                }
            }
        }

        // Detect any directed path of length 5 covering all 5 distinct elements
        // (金 -> 水 -> 木 -> 火 -> 土 or any cyclic shift).
        let mut wuxing_cycle_units = BTreeSet::new();
        for &(start_id, _, start_elem) in units {
            if start_elem == Element::Chaos {
                continue;
            }
            let mut path = vec![start_id];
            dfs_five_chain(
                start_id,
                &adj,
                &elem_of,
                &mut path,
                &mut wuxing_cycle_units,
            );
        }

        Self {
            links,
            wuxing_cycle_units,
        }
    }

    pub fn is_wuxing_cycle_active(&self) -> bool {
        !self.wuxing_cycle_units.is_empty()
    }

    /// Returns downstream unit IDs that `source_id` directly feeds via a generation link.
    pub fn downstream_of(&self, source_id: u32) -> Vec<u32> {
        self.links
            .iter()
            .filter(|l| l.source_id == source_id)
            .map(|l| l.target_id)
            .collect()
    }

    /// Number of incoming generation links feeding `target_id` (each grants +5% dmg amp).
    pub fn incoming_link_count(&self, target_id: u32) -> u32 {
        self.links
            .iter()
            .filter(|l| l.target_id == target_id)
            .count() as u32
    }
}

fn dfs_five_chain(
    current: u32,
    adj: &BTreeMap<u32, Vec<u32>>,
    elem_of: &BTreeMap<u32, Element>,
    path: &mut Vec<u32>,
    found: &mut BTreeSet<u32>,
) {
    if path.len() == 5 {
        for &id in path.iter() {
            found.insert(id);
        }
        return;
    }
    if let Some(neighbors) = adj.get(&current) {
        for &next in neighbors {
            if path.contains(&next) {
                continue;
            }
            let next_elem = elem_of[&next];
            // Since edges strictly follow Metal->Water->Wood->Fire->Earth->Metal,
            // a simple path of 5 nodes automatically contains all 5 distinct elements.
            if path.iter().all(|id| elem_of[id] != next_elem) {
                path.push(next);
                dfs_five_chain(next, adj, elem_of, path, found);
                path.pop();
            }
        }
    }
}
