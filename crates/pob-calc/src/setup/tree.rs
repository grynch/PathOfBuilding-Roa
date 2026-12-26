//! The passive tree of a build: which passives count, and their modifiers. Ported from
//! `src/Classes/PassiveTree.lua`, `src/Classes/PassiveSpec.lua` and `buildModListForNode` in
//! `src/Modules/CalcSetup.lua`.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::f64::consts::PI;

use pob_build::Spec;
use pob_mods::lua::{Key, LuaValue, Table};
use pob_mods::{Mod, ModType, Value};

use super::data::{GameData, TableExt, strings};
use super::items::{ClusterJewel, Jewel};
use super::{Gaps, scale_mod};
use crate::env::ModDb;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    ClassStart,
    AscendancyStart,
    Mastery,
    Socket,
    Keystone,
    Notable,
    Normal,
}

/// Where a cluster jewel attaches.
#[derive(Debug, Clone, Copy)]
struct ExpansionJewel {
    size: u32,
    index: u32,
    proxy: u32,
}

#[derive(Debug, Clone)]
pub(super) struct Node {
    pub(super) id: u32,
    pub(super) name: String,
    pub(super) kind: Kind,
    stats: Vec<String>,
    group: Option<u32>,
    orbit: usize,
    orbit_index: usize,
    position: Option<(f64, f64)>,
    /// Whether jewels with a radius ignore the passive.
    outside_radius: bool,
    links: Vec<u32>,
    ascendancy: Option<String>,
    expansion_jewel: Option<ExpansionJewel>,
    /// `clusterJewelIncEffect` of the jewel that adds the passive.
    effect: Option<f64>,
}

pub(super) struct Tree<'a> {
    data: &'a GameData,
    pub(super) nodes: HashMap<u32, Node>,
    group_nodes: HashMap<u32, Vec<u32>>,
    skills_per_orbit: Vec<usize>,
    /// Notables and keystones that only cluster jewels add, by name.
    cluster_nodes: HashMap<String, u32>,
    /// Inner and outer distance by jewel radius index.
    radii: &'static [(f64, f64)],
    mastery_effects: HashMap<u32, Vec<String>>,
    /// Base strength, dexterity and intelligence.
    pub(super) attributes: [f64; 3],
    /// The passives next to the start of each class, with the class name.
    beside_start: HashMap<u32, String>,
    pub(super) allocated: BTreeSet<u32>,
    pub(super) jewels: BTreeMap<u32, u32>,
}

/// `data.jewelRadii` in `src/Modules/Data.lua`.
const RADII_3_15: [(f64, f64); 8] = [
    (0.0, 800.0),
    (0.0, 1200.0),
    (0.0, 1500.0),
    (850.0, 1100.0),
    (1150.0, 1400.0),
    (1450.0, 1700.0),
    (1750.0, 2000.0),
    (1750.0, 2000.0),
];
const RADII_3_16: [(f64, f64); 10] = [
    (0.0, 960.0),
    (0.0, 1440.0),
    (0.0, 1800.0),
    (0.0, 2400.0),
    (0.0, 2880.0),
    (960.0, 1320.0),
    (1320.0, 1680.0),
    (1680.0, 2040.0),
    (2040.0, 2400.0),
    (2400.0, 2880.0),
];

fn orbit_angle(count: usize, index: usize) -> f64 {
    const OF_16: [u32; 16] = [
        0, 30, 45, 60, 90, 120, 135, 150, 180, 210, 225, 240, 270, 300, 315, 330,
    ];
    let degrees = match count {
        16 => OF_16[index].into(),
        // Every 10 and 45 degrees.
        40 => {
            let mut angles: Vec<u32> = (0..36).map(|i| i * 10).chain([45, 135, 225, 315]).collect();
            angles.sort_unstable();
            angles[index].into()
        }
        _ => 360.0 * index as f64 / count as f64,
    };
    degrees * PI / 180.0
}

fn ids(list: Option<&Table>) -> Vec<u32> {
    let values = list.into_iter().flat_map(|list| list.values());
    values
        .filter_map(|value| match value {
            LuaValue::Number(n) => Some(*n as u32),
            LuaValue::String(s) => s.parse().ok(),
            _ => None,
        })
        .collect()
}

/// A list in the order of its indexes. The Lua files start some at 0.
fn numbers(list: Option<&Table>) -> Vec<f64> {
    let values = list.into_iter().flat_map(|list| list.values());
    values
        .filter_map(|value| match value {
            LuaValue::Number(n) => Some(*n),
            _ => None,
        })
        .collect()
}

fn entry(table: &Table, key: Key) -> Option<&Table> {
    match table.get(&key)? {
        LuaValue::Table(table) => Some(table),
        _ => None,
    }
}

impl<'a> Tree<'a> {
    pub(super) fn load(data: &'a GameData, spec: &Spec) -> Result<Tree<'a>, String> {
        let version = &spec.tree_version;
        let mut parts = version.split('_').map(|part| part.parse::<u32>());
        let (Some(Ok(major)), Some(Ok(minor))) = (parts.next(), parts.next()) else {
            return Err(format!("unknown passive tree version {version}"));
        };
        if (major, minor) < (3, 10) {
            return Err(format!(
                "passive tree version {version} is older than 3_10, which is not supported"
            ));
        }
        let source = data.tree(version, &["classes", "groups", "nodes", "constants"])?;
        let part = |name| source.table(name).ok_or(format!("{version}: no {name}"));
        let constants = part("constants")?;
        let radii = numbers(constants.table("orbitRadii"));
        let skills_per_orbit: Vec<usize> = numbers(constants.table("skillsPerOrbit"))
            .into_iter()
            .map(|n| n as usize)
            .collect();

        let groups = part("groups")?;
        let mut nodes = HashMap::new();
        let mut group_nodes: HashMap<u32, Vec<u32>> = HashMap::new();
        let mut mastery_effects = HashMap::new();
        for node in part("nodes")?.values() {
            let LuaValue::Table(node) = node else {
                continue;
            };
            // The root node has no id.
            let Some(id) = node.num("skill") else {
                continue;
            };
            let id = id as u32;
            let group_id = node.num("group").map(|group| group as u32);
            let group = group_id.and_then(|group| entry(groups, Key::Int(group.into())));
            let orbit = node.num("orbit").unwrap_or(0.0) as usize;
            let orbit_index = node.num("orbitIndex").unwrap_or(0.0) as usize;
            let position = group.and_then(|group| {
                let angle = orbit_angle(*skills_per_orbit.get(orbit)?, orbit_index);
                let radius = radii.get(orbit)?;
                let (x, y) = (group.num("x")?, group.num("y")?);
                Some((x + angle.sin() * radius, y - angle.cos() * radius))
            });
            for effect in node
                .table("masteryEffects")
                .into_iter()
                .flat_map(|e| e.values())
            {
                if let LuaValue::Table(effect) = effect
                    && let Some(id) = effect.num("effect")
                {
                    mastery_effects.insert(id as u32, strings(effect.table("stats")));
                }
            }
            let kind = if node.num("classStartIndex").is_some() {
                Kind::ClassStart
            } else if node.is_true("isAscendancyStart") {
                Kind::AscendancyStart
            } else if node.is_true("isMastery") {
                Kind::Mastery
            } else if node.is_true("isJewelSocket") {
                Kind::Socket
            } else if node.is_true("isKeystone") {
                Kind::Keystone
            } else if node.is_true("isNotable") {
                Kind::Notable
            } else {
                Kind::Normal
            };
            if let Some(group) = group_id {
                group_nodes.entry(group).or_default().push(id);
            }
            let links = ids(node.table("out"))
                .into_iter()
                .chain(ids(node.table("in")));
            let expansion_jewel = node.table("expansionJewel").and_then(|jewel| {
                Some(ExpansionJewel {
                    size: jewel.num("size")? as u32,
                    index: jewel.num("index")? as u32,
                    proxy: jewel.num("proxy")? as u32,
                })
            });
            nodes.insert(
                id,
                Node {
                    id,
                    name: node.text("name").unwrap_or_default().to_owned(),
                    kind,
                    stats: strings(node.table("stats")),
                    group: group_id.filter(|_| group.is_some()),
                    orbit,
                    orbit_index,
                    position,
                    outside_radius: node.is_true("isBlighted")
                        || node.is_true("isProxy")
                        || group.is_none_or(|group| group.is_true("isProxy"))
                        || kind == Kind::Mastery,
                    links: links.collect(),
                    ascendancy: node.text("ascendancyName").map(str::to_owned),
                    expansion_jewel,
                    effect: None,
                },
            );
        }
        // `out` and `in` only repeat the link from the other side in some versions.
        let links: Vec<_> = nodes
            .values()
            .flat_map(|node: &Node| node.links.iter().map(|other| (*other, node.id)))
            .collect();
        for (from, to) in links {
            if let Some(node) = nodes.get_mut(&from)
                && !node.links.contains(&to)
            {
                node.links.push(to);
            }
        }

        let classes = part("classes")?;
        let class = |id: u32| entry(classes, Key::Int(i64::from(id) + 1));
        let mut starts = BTreeSet::new();
        let mut beside_start = HashMap::new();
        for node in part("nodes")?.values() {
            if let LuaValue::Table(node) = node
                && let Some(index) = node.num("classStartIndex")
                && let Some(id) = node.num("skill")
            {
                if index as u32 == spec.class_id {
                    starts.insert(id as u32);
                }
                let name = class(index as u32).and_then(|class| class.text("name"));
                for link in &nodes[&(id as u32)].links {
                    if nodes
                        .get(link)
                        .is_some_and(|node| node.kind == Kind::Normal)
                    {
                        beside_start.insert(*link, name.unwrap_or_default().to_owned());
                    }
                }
            }
        }
        let class = class(spec.class_id).ok_or(format!("unknown class {}", spec.class_id))?;
        let ascendancy = class
            .table("ascendancies")
            .and_then(|list| entry(list, Key::Int(spec.ascend_class_id.into())))
            .and_then(|ascendancy| ascendancy.text("name").or(ascendancy.text("id")));
        starts.extend(
            nodes
                .values()
                .filter(|node| {
                    node.kind == Kind::AscendancyStart && node.ascendancy.as_deref() == ascendancy
                })
                .map(|node| node.id),
        );

        let is_cluster_node = |node: &&Node| {
            node.group.is_none() && matches!(node.kind, Kind::Notable | Kind::Keystone)
        };
        let cluster_nodes = nodes.values().filter(is_cluster_node);
        let mut tree = Tree {
            data,
            cluster_nodes: cluster_nodes
                .map(|node| (node.name.clone(), node.id))
                .collect(),
            nodes,
            group_nodes,
            skills_per_orbit,
            radii: if (major, minor) <= (3, 15) {
                &RADII_3_15
            } else {
                &RADII_3_16
            },
            mastery_effects,
            attributes: ["base_str", "base_dex", "base_int"].map(|n| class.num(n).unwrap_or(0.0)),
            beside_start,
            allocated: starts,
            jewels: spec.jewels.clone(),
        };
        for (mastery, effect) in &spec.masteries {
            if let Some(stats) = tree.mastery_effects.get(effect)
                && let Some(node) = tree.nodes.get_mut(mastery)
            {
                node.stats = stats.clone();
            }
        }
        Ok(tree)
    }

    /// Allocates what the build saved, adds the passives of cluster jewels, and drops passives that
    /// nothing connects to the start, as Lua does when it loads a build.
    pub(super) fn allocate(&mut self, spec: &Spec, jewels: &BTreeMap<u32, Jewel>) {
        let starts = self.allocated.clone();
        for id in &spec.nodes {
            let node = self.nodes.get(id);
            let selected =
                |node: &Node| node.kind != Kind::Mastery || spec.masteries.contains_key(id);
            if node.is_some_and(selected) {
                self.allocated.insert(*id);
            }
        }
        let mut clusters = Clusters {
            waiting: spec
                .nodes
                .iter()
                .filter(|id| !self.nodes.contains_key(id))
                .copied()
                .collect(),
            legacy: spec.cluster_hash_format < 2,
            current_ids: BTreeMap::new(),
        };
        let mut sockets: Vec<u32> = self.allocated.iter().copied().collect();
        sockets.retain(|id| {
            self.nodes[id]
                .expansion_jewel
                .is_some_and(|jewel| jewel.size == 2)
        });
        for id in sockets {
            if let Some(jewel) = self.socketed(id, &clusters, jewels) {
                self.add_cluster(jewel, id, 0x10000, &mut clusters, jewels);
            }
        }
        for (legacy, current) in &clusters.current_ids {
            if legacy != current && self.nodes.contains_key(current) {
                let moved = self.allocated.remove(legacy) | clusters.waiting.remove(legacy);
                if moved {
                    clusters.waiting.insert(*current);
                }
            }
        }
        let current_id = |id: u32| match clusters.current_ids.get(&id) {
            Some(current) if self.nodes.contains_key(current) => *current,
            _ => id,
        };
        self.jewels = self
            .jewels
            .iter()
            .map(|(id, item)| (current_id(*id), *item))
            .collect();
        for id in clusters.waiting {
            if self.nodes.contains_key(&id) {
                self.allocated.insert(id);
            }
        }
        self.drop_unconnected(&starts, jewels);
    }

    fn drop_unconnected(&mut self, starts: &BTreeSet<u32>, jewels: &BTreeMap<u32, Jewel>) {
        let mut kept = starts.clone();
        let mut queue: Vec<u32> = starts.iter().copied().collect();
        while let Some(id) = queue.pop() {
            let node = &self.nodes[&id];
            if node.kind == Kind::Mastery {
                continue;
            }
            for link in &node.links {
                if self.allocated.contains(link) && kept.insert(*link) {
                    queue.push(*link);
                }
            }
        }
        // Passives that a jewel allows without a connection.
        let mut allowed = BTreeSet::new();
        for (socket, item) in &self.jewels {
            if let Some(jewel) = jewels.get(item)
                && jewel.intuitive_leap_like
                && kept.contains(socket)
                && let Some(radius) = jewel.radius_index
            {
                allowed.extend(self.in_radius(*socket, radius));
            }
        }
        self.allocated
            .retain(|id| kept.contains(id) || allowed.contains(id));
    }

    /// The passives between the inner and outer distance of a jewel radius, counted from 1.
    pub(super) fn in_radius(&self, socket: u32, radius_index: usize) -> HashSet<u32> {
        let Some((x, y)) = self.nodes[&socket].position else {
            return HashSet::new();
        };
        let Some((inner, outer)) = self.radii.get(radius_index.wrapping_sub(1)) else {
            return HashSet::new();
        };
        let near = |node: &&Node| {
            let Some((node_x, node_y)) = node.position else {
                return false;
            };
            let distance = (node_x - x).powi(2) + (node_y - y).powi(2);
            !node.outside_radius
                && node.id != socket
                && (inner * inner..=outer * outer).contains(&distance)
        };
        self.nodes
            .values()
            .filter(near)
            .map(|node| node.id)
            .collect()
    }

    fn socketed<'j>(
        &self,
        socket: u32,
        clusters: &Clusters,
        jewels: &'j BTreeMap<u32, Jewel>,
    ) -> Option<&'j ClusterJewel> {
        let item = self.jewels.get(&socket).or_else(|| {
            let mut ids = clusters.current_ids.iter();
            let (legacy, _) = ids.find(|(_, current)| **current == socket)?;
            self.jewels.get(legacy)
        })?;
        jewels.get(item)?.cluster.as_ref()
    }

    fn cluster_socket(&self, group: u32, index: u32) -> Option<&Node> {
        let nodes = self
            .group_nodes
            .get(&group)?
            .iter()
            .map(|id| &self.nodes[id]);
        nodes
            .into_iter()
            .find(|node| node.expansion_jewel.is_some_and(|j| j.index == index))
    }

    /// `BuildLegacyProxyGroup`: the group that older ids of sockets refer to.
    fn legacy_group(&self, mut group: u32, mut size: u32, size_index: u32) -> u32 {
        for _ in 0..4 {
            if size_index >= size {
                break;
            }
            let socket = self
                .cluster_socket(group, 1)
                .or(self.cluster_socket(group, 0));
            let Some(jewel) = socket.and_then(|socket| socket.expansion_jewel) else {
                break;
            };
            let Some(next) = self.nodes.get(&jewel.proxy).and_then(|proxy| proxy.group) else {
                break;
            };
            group = next;
            size = jewel.size;
        }
        group
    }

    /// `BuildSubgraph`: adds the passives of a cluster jewel.
    fn add_cluster(
        &mut self,
        jewel: &ClusterJewel,
        parent: u32,
        base_id: u32,
        clusters: &mut Clusters,
        jewels: &BTreeMap<u32, Jewel>,
    ) {
        let Some(expansion) = self.nodes[&parent].expansion_jewel else {
            return;
        };
        let Some(base) = self
            .data
            .cluster_jewels
            .table("jewels")
            .and_then(|t| t.table(&jewel.base))
        else {
            return;
        };
        let size_index = base.num("sizeIndex").unwrap_or(0.0) as u32;
        let base_id = match expansion.size {
            2 => base_id + (expansion.index << 6),
            1 => base_id + (expansion.index << 9),
            _ => base_id,
        };
        let first_id = base_id + (size_index << 4);
        let new_node = |id, name: &str, kind, stats| Node {
            id,
            name: name.to_owned(),
            kind,
            stats,
            group: None,
            orbit: size_index as usize + 1,
            orbit_index: 0,
            position: None,
            outside_radius: true,
            links: Vec::new(),
            ascendancy: None,
            expansion_jewel: None,
            effect: None,
        };

        if let Some(keystone) = &jewel.keystone {
            if let Some(id) = self.cluster_nodes.get(keystone) {
                let stats = self.nodes[id].stats.clone();
                self.nodes.insert(
                    first_id,
                    new_node(first_id, keystone, Kind::Keystone, stats),
                );
                self.link(first_id, parent);
            }
            return;
        }

        let Some(proxy) = self.nodes.get(&expansion.proxy).cloned() else {
            return;
        };
        let Some(group) = proxy.group else {
            return;
        };
        let order = self.data.cluster_jewels.table("notableSortOrder");
        let mut notables = jewel.notables.clone();
        // Lua ignores the whole jewel if the tree version lacks a notable.
        if !notables
            .iter()
            .all(|name| self.cluster_nodes.contains_key(name))
        {
            return;
        }
        notables.sort_by_key(|name| order.and_then(|o| o.num(name)).unwrap_or(0.0) as i64);

        let is_large = jewel.size == "Large";
        let is_medium = jewel.size == "Medium";
        let node_count = jewel
            .node_count
            .unwrap_or(jewel.socket_count + notables.len() + jewel.nothing_count);
        let indices = |name| -> Vec<u32> {
            numbers(base.table(name))
                .into_iter()
                .map(|n| n as u32)
                .collect()
        };
        let mut placed: BTreeMap<u32, Node> = BTreeMap::new();

        let socket_places: Vec<(u32, u32)> = if is_large && jewel.socket_count == 1 {
            vec![(6, 1)]
        } else {
            let places = indices("socketIndicies").into_iter().zip([0, 2, 1]);
            places.take(jewel.socket_count).collect()
        };
        for (place, index) in socket_places {
            let Some(socket) = self.cluster_socket(group, index) else {
                return;
            };
            let mut node = new_node(socket.id, &socket.name, Kind::Socket, Vec::new());
            node.expansion_jewel = socket.expansion_jewel;
            if clusters.legacy {
                let legacy_group = self.legacy_group(group, expansion.size, size_index);
                if let Some(legacy) = self.cluster_socket(legacy_group, index) {
                    clusters.current_ids.insert(legacy.id, node.id);
                }
            }
            placed.insert(place, node);
        }

        let mut notable_places = Vec::new();
        for place in indices("notableIndicies") {
            if notable_places.len() == notables.len() {
                break;
            }
            let place = match place {
                6 if is_medium && jewel.socket_count == 0 && notables.len() == 2 => 4,
                10 if is_medium && jewel.socket_count == 0 && notables.len() == 2 => 8,
                _ if is_medium && jewel.socket_count == 0 && notables.len() == 2 => place,
                10 if is_medium && node_count == 4 => 9,
                2 if is_medium && node_count == 4 => 3,
                _ => place,
            };
            if !placed.contains_key(&place) {
                notable_places.push(place);
            }
        }
        notable_places.sort_unstable();
        for (name, place) in notables.iter().zip(notable_places) {
            let stats = self.nodes[&self.cluster_nodes[name]].stats.clone();
            placed.insert(
                place,
                new_node(first_id + place, name, Kind::Notable, stats),
            );
        }

        let small_count = node_count.saturating_sub(jewel.socket_count + notables.len());
        let skill = jewel.skill.as_ref();
        let skill = skill.and_then(|skill| base.table("skills")?.table(skill));
        let small_name = skill
            .and_then(|skill| skill.text("name"))
            .unwrap_or("Nothingness");
        let mut small_stats = strings(skill.and_then(|skill| skill.table("stats")));
        small_stats.extend(jewel.added_mods.iter().cloned());
        let mut small_places = Vec::new();
        for place in indices("smallIndicies") {
            if small_places.len() == small_count {
                break;
            }
            let place = match (node_count, place) {
                (5, 4) if is_medium => 3,
                (4, 8) if is_medium => 9,
                (4, 4) if is_medium => 3,
                _ => place,
            };
            if !placed.contains_key(&place) {
                small_places.push(place);
            }
        }
        for place in small_places {
            let mut node = new_node(
                first_id + place,
                small_name,
                Kind::Normal,
                small_stats.clone(),
            );
            node.effect = jewel.small_effect;
            placed.insert(place, node);
        }

        self.map_legacy_ids(&placed, &proxy, base, size_index, clusters);

        let order: Vec<u32> = placed.values().map(|node| node.id).collect();
        let entrance = placed.get(&0).map(|node| node.id);
        // An allocated socket keeps its id, but its links now lead to this cluster.
        self.nodes
            .extend(placed.into_values().map(|node| (node.id, node)));
        for pair in order.windows(2) {
            self.link(pair[0], pair[1]);
        }
        if let [first, .., last] = order[..]
            && jewel.size != "Small"
        {
            self.link(first, last);
        }
        if let Some(entrance) = entrance {
            self.link(entrance, parent);
        }
        for id in order {
            let allocated = self.allocated.contains(&id) || clusters.waiting.contains(&id);
            if self.nodes[&id].kind == Kind::Socket
                && allocated
                && let Some(jewel) = self.socketed(id, clusters, jewels)
            {
                self.add_cluster(jewel, id, base_id, clusters, jewels);
            }
        }
    }

    /// `BuildLegacyClusterOrbitMappings`: matches older ids with the passives in the same places.
    fn map_legacy_ids(
        &self,
        placed: &BTreeMap<u32, Node>,
        proxy: &Node,
        base: &Table,
        size_index: u32,
        clusters: &mut Clusters,
    ) {
        if !clusters.legacy {
            return;
        }
        let total = base.num("totalIndicies").unwrap_or(12.0) as usize;
        let offsets = self.data.cluster_jewels.table("orbitOffsets");
        let offsets = offsets.and_then(|offsets| entry(offsets, Key::Int(proxy.id.into())));
        let Some(LuaValue::Number(offset)) =
            offsets.and_then(|offsets| offsets.get(&Key::Int(size_index.into())))
        else {
            return;
        };
        let per_orbit = self.skills_per_orbit[size_index as usize + 1];
        let legacy_per_orbit = self.skills_per_orbit[proxy.orbit];
        let legacy_offset = translate(proxy.orbit_index, legacy_per_orbit, total);
        let mut legacy_ids = BTreeMap::new();
        let mut current_ids = HashMap::new();
        for (place, node) in placed {
            let place = *place as usize;
            let legacy = translate((place + legacy_offset) % total, total, legacy_per_orbit);
            legacy_ids.insert(legacy, node.id);
            let current = translate((place + *offset as usize) % total, total, per_orbit);
            let current = translate(current, per_orbit, total);
            current_ids.insert(translate(current, total, legacy_per_orbit), node.id);
        }
        for (place, legacy) in legacy_ids {
            if let Some(current) = current_ids.get(&place)
                && *current != legacy
            {
                clusters.current_ids.insert(legacy, *current);
            }
        }
    }

    fn link(&mut self, a: u32, b: u32) {
        for (from, to) in [(a, b), (b, a)] {
            if let Some(node) = self.nodes.get_mut(&from) {
                node.links.push(to);
            }
        }
    }

    /// The passive that an amulet or a ring allocates.
    pub(super) fn notable(&self, name: &str) -> Option<u32> {
        let named =
            |node: &&Node| node.kind == Kind::Notable && node.name.eq_ignore_ascii_case(name);
        let nodes = self
            .nodes
            .values()
            .filter(named)
            .filter(|node| node.id < 0x10000);
        nodes
            .max_by_key(|node| (node.group.is_some(), node.id))
            .map(|node| node.id)
    }

    /// The modifiers of a keystone, by name.
    pub(super) fn keystone(&self, name: &str) -> Option<&Node> {
        let named = |node: &&Node| node.kind == Kind::Keystone && node.name == name;
        self.nodes.values().filter(named).min_by_key(|node| node.id)
    }

    /// The parsed stats of a passive. Lines that are not understood go to `gaps`.
    pub(super) fn stats(&self, node: &Node, gaps: &mut Gaps) -> Vec<Mod> {
        let mut mods = self.data.lines.parse_all(&node.stats, gaps);
        for m in &mut mods {
            set_source(m, &format!("Tree:{}", node.id));
        }
        mods
    }

    /// `buildModListForNode`.
    pub(super) fn node_mods(
        &self,
        id: u32,
        jewels: &BTreeMap<u32, Jewel>,
        gaps: &mut Gaps,
    ) -> Vec<Mod> {
        let node = &self.nodes[&id];
        if node.kind == Kind::Keystone {
            let name = Value::String(node.name.clone());
            let mut keystone = Mod::new("Keystone", ModType::List, name);
            keystone.source = Some(format!("Tree{id}"));
            return vec![keystone];
        }
        let mut mods = self.stats(node, gaps);
        if let Some(class) = self.beside_start.get(&id) {
            let name = format!("Condition:ConnectedTo{class}Start");
            mods.push(Mod::new(name, ModType::Flag, Value::Bool(true)));
        }
        if let Some(effect) = node.effect {
            mods.push(Mod::new(
                "PassiveSkillEffect",
                ModType::Inc,
                Value::Number(effect),
            ));
        }
        for (socket, item) in &self.jewels {
            let Some(jewel) = jewels.get(item) else {
                continue;
            };
            if jewel.life_becomes_energy_shield
                && self.allocated.contains(socket)
                && jewel
                    .radius_index
                    .is_some_and(|r| self.in_radius(*socket, r).contains(&id))
            {
                for m in &mut mods {
                    if m.name == "Life" && m.mod_type == ModType::Inc {
                        m.name = "EnergyShield".to_owned();
                    }
                }
            }
        }

        let scales = |m: &Mod| m.name == "PassiveSkillEffect";
        if mods.iter().any(scales) {
            let mut env = crate::Env::default();
            let mut effect = ModDb::default();
            mods.iter()
                .filter(|m| scales(m))
                .for_each(|m| effect.add(m.clone()));
            env.player.mods = effect;
            let scale = env.player().factor(None, &["PassiveSkillEffect"]);
            for m in &mut mods {
                scale_mod(m, scale);
            }
        }
        mods
    }
}

/// `modLib.setSource`.
pub(super) fn set_source(m: &mut Mod, source: &str) {
    m.source = Some(source.to_owned());
    match &mut m.value {
        Value::Mod(inner) => inner.source = Some(source.to_owned()),
        Value::Table(table) => {
            if let Some(Value::Mod(inner)) = table.get_mut("mod") {
                inner.source = Some(source.to_owned());
            }
        }
        _ => {}
    }
}

/// `TranslateClusterOrbitIndex`: the matching place on an orbit with another number of places.
fn translate(index: usize, from: usize, to: usize) -> usize {
    match (from, to) {
        (12, 16) => [0, 1, 3, 4, 5, 7, 8, 9, 11, 12, 13, 15][index],
        (16, 12) => [0, 1, 1, 2, 3, 4, 4, 5, 6, 7, 7, 8, 9, 10, 10, 11][index],
        (6, 16) => [0, 3, 5, 8, 11, 13][index],
        (16, 6) => [0, 0, 0, 1, 1, 2, 2, 2, 3, 3, 3, 4, 4, 5, 5, 5][index],
        _ => index * to / from,
    }
}

struct Clusters {
    /// Saved passives that are not on the tree itself.
    waiting: BTreeSet<u32>,
    /// Whether the build has ids in the older format.
    legacy: bool,
    /// Current id by older id.
    current_ids: BTreeMap<u32, u32>,
}
