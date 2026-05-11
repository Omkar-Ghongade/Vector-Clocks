use std::collections::BTreeMap;
use std::fmt;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize)]
pub struct NodeId(String);

impl NodeId {
    pub fn new(id: &str) -> Self {
        Self(id.to_string())
    }
}

impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct VectorClock {
    clock: BTreeMap<NodeId, u64>,
}

impl VectorClock {
    pub fn new() -> Self {
        Self { clock: BTreeMap::new() }
    }

    pub fn increment(&mut self, node_id: NodeId) -> &mut Self {
        let counter = self.clock.entry(node_id).or_insert(0);
        *counter += 1;
        self
    }

    pub fn get(&self, node_id: &NodeId) -> u64 {
        self.clock.get(node_id).copied().unwrap_or(0)
    }

    pub fn merge(&mut self, other: &VectorClock) -> &mut Self {
        for (node_id, counter) in &other.clock {
            let entry = self.clock.entry(node_id.clone()).or_insert(0);
            if *counter > *entry {
                *entry = *counter;
            }
        }
        self
    }

    pub fn compare(&self, other: &VectorClock) -> Ordering {
        if self == other {
            return Ordering::Equal;
        }

        let dominates = self.dominates(other);
        let dominated_by = other.dominates(self);

        match (dominates, dominated_by) {
            (true, false) => Ordering::Greater,
            (false, true) => Ordering::Less,
            _ => Ordering::Equal, // Concurrent
        }
    }

    pub fn dominates(&self, other: &VectorClock) -> bool {
        let mut dominates = false;

        for (node_id, counter) in &self.clock {
            let other_counter = other.get(node_id);
            if counter > &other_counter {
                return false; // self has higher counter, so not a subset
            }
            if counter < &other_counter {
                dominates = true;
            }
        }

        for (node_id, counter) in &other.clock {
            if !self.clock.contains_key(node_id) && *counter > 0 {
                return false;
            }
        }

        dominates
    }

    pub fn happened_before(&self, other: &VectorClock) -> bool {
        self.dominates(other)
    }

    pub fn is_concurrent_with(&self, other: &VectorClock) -> bool {
        !self.dominates(other) && !other.dominates(self)
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap()
    }

    pub fn from_bytes(data: &[u8]) -> Option<Self> {
        serde_json::from_slice(data).ok()
    }
}

impl Default for VectorClock {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for VectorClock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let entries: Vec<String> = self
            .clock
            .iter()
            .map(|(k, v)| format!("{}:{}", k, v))
            .collect();
        write!(f, "{{ {} }}", entries.join(", "))
    }
}

impl fmt::Debug for VectorClock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "VectorClock({})", self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Ordering {
    Less,
    Equal,
    Greater,
}

mod tests {
    #[test]
    fn test_increment() {
        use super::*;
        let mut vc = VectorClock::new();
        let node = NodeId::new("A");
        vc.increment(node);
        assert_eq!(vc.get(&NodeId::new("A")), 1);
    }

    #[test]
    fn test_happened_before() {
        use super::*;

        let mut vc1 = VectorClock::new();
        vc1.increment(NodeId::new("A"));
        vc1.increment(NodeId::new("A"));

        let mut vc2 = vc1.clone();
        vc2.increment(NodeId::new("A"));

        assert!(vc1.happened_before(&vc2));
        assert!(!vc2.happened_before(&vc1));
    }

    #[test]
    fn test_concurrent() {
        use super::*;

        let mut vc1 = VectorClock::new();
        vc1.increment(NodeId::new("A"));

        let mut vc2 = VectorClock::new();
        vc2.increment(NodeId::new("B"));

        assert!(vc1.is_concurrent_with(&vc2));
        assert!(vc2.is_concurrent_with(&vc1));
    }

    #[test]
    fn test_merge() {
        use super::*;

        let mut vc1 = VectorClock::new();
        vc1.increment(NodeId::new("A"));
        vc1.increment(NodeId::new("B"));

        let mut vc2 = VectorClock::new();
        vc2.increment(NodeId::new("A"));
        vc2.increment(NodeId::new("C"));

        vc1.merge(&vc2);

        assert_eq!(vc1.get(&NodeId::new("A")), 1);
        assert_eq!(vc1.get(&NodeId::new("B")), 1);
        assert_eq!(vc1.get(&NodeId::new("C")), 1);
    }
}

fn main() {
    println!("=== Vector Clock Demo ===\n");

    println!("1. Creating vector clocks for two nodes A and B...");
    let mut vc_a = VectorClock::new();
    let mut vc_b = VectorClock::new();

    println!("   vc_a = {}", vc_a);
    println!("   vc_b = {}", vc_b);

    println!("\n2. Node A performs 2 operations...");
    vc_a.increment(NodeId::new("A".into()));
    vc_a.increment(NodeId::new("A".into()));
    println!("   vc_a = {}", vc_a);

    println!("\n3. Node B performs 1 operation...");
    vc_b.increment(NodeId::new("B".into()));
    println!("   vc_b = {}", vc_b);

    println!("\n4. Checking if concurrent (like Cassandra/Dynamo)...");
    if vc_a.is_concurrent_with(&vc_b) {
        println!("   ✓ vc_a and vc_b are CONCURRENT (no causal ordering)");
    }

    println!("\n5. Node A receives B's update and merges...");
    vc_a.merge(&vc_b);
    println!("   vc_a after merge = {}", vc_a);

    println!("\n6. Simulating a distributed conflict scenario...");
    let mut replica1 = VectorClock::new();
    let mut replica2 = VectorClock::new();

    replica1.increment(NodeId::new("R1".into()));
    replica1.increment(NodeId::new("R1".into()));

    replica2.increment(NodeId::new("R2".into()));
    replica2.increment(NodeId::new("R2".into()));

    println!("   Replica 1: {}", replica1);
    println!("   Replica 2: {}", replica2);

    if replica1.is_concurrent_with(&replica2) {
        println!("   ⚠ Conflict detected! Same key updated concurrently.");
        println!("   Resolution strategies:");
        println!("   - Last-Write-Wins: compare timestamps");
        println!("   - Vector Clock ordering: pick the one with higher logical time");
        println!("   - Application-level merge: combine values");
    }

    println!("\n=== Building Distributed KV Store Demo ===\n");

    #[derive(Clone)]
    struct VersionedValue {
        value: String,
        clock: VectorClock,
    }

    struct Replica {
        id: NodeId,
        kv: std::collections::HashMap<String, VersionedValue>,
    }

    impl Replica {
        fn new(id: &str) -> Self {
            Self {
                id: NodeId::new(id),
                kv: std::collections::HashMap::new(),
            }
        }

        fn put(&mut self, key: &str, value: &str) {
            let mut clock = VectorClock::new();
            clock.increment(self.id.clone());

            if let Some(existing) = self.kv.get_mut(key) {
                existing.clock.increment(self.id.clone());
                existing.value = value.to_string();
            } else {
                self.kv.insert(key.to_string(), VersionedValue {
                    value: value.to_string(),
                    clock,
                });
            }
        }

        fn get(&self, key: &str) -> Option<&VersionedValue> {
            self.kv.get(key)
        }

        fn sync(&mut self, other: &Replica) {
            for (key, value) in &other.kv {
                if let Some(existing) = self.kv.get_mut(key) {
                    if existing.clock.is_concurrent_with(&value.clock) {
                        println!("   ⚡ Conflict on '{}': merging (LWW strategy)", key);
                        let ours_ts = existing.clock.get(&self.id);
                        let theirs_ts = value.clock.get(&other.id);
                        if theirs_ts > ours_ts {
                            *existing = value.clone();
                        }
                    } else if value.clock.happened_before(&existing.clock) {
                        continue;
                    } else {
                        existing.clone_from(value);
                    }
                } else {
                    self.kv.insert(key.clone(), value.clone());
                }
            }
        }
    }

    println!("Scenario: 3 replicas (us-east, eu-west, asia) with network partition\n");

    let mut us_east = Replica::new("us-east");
    let mut eu_west = Replica::new("eu-west");
    let mut asia = Replica::new("asia");

    println!("T=0: Initial state");
    us_east.put("user:123", "{\"name\":\"Alice\",\"region\":\"NA\"}");
    eu_west.put("user:123", "{\"name\":\"Alice\",\"region\":\"EU\"}");
    println!("  us-east: user:123 -> Alice (NA)");
    println!("  eu-west: user:123 -> Alice (EU)");

    println!("\nT=1: Network partition - concurrent writes!");
    us_east.put("user:123", "{\"name\":\"Alice\",\"region\":\"NA\",\"badge\":\"pro\"}");
    eu_west.put("user:123", "{\"name\":\"Alice\",\"region\":\"EU\",\"verified\":true}");

    println!("  us-east: user:123 -> Alice (NA, pro)");
    println!("  eu-west: user:123 -> Alice (EU, verified)");
    println!("  asia: (stale)");

    println!("\nT=2: Partition heals - sync happening...");
    println!("  Asia syncs with us-east...");
    asia.sync(&us_east);
    println!("  Asia syncs with eu-west...");
    asia.sync(&eu_west);

    println!("\nT=3: Final state after conflict resolution");
    println!("  Asia sees: {:?}", asia.get("user:123").map(|v| &v.value));

    println!("\n✅ Vector Clocks enable:");
    println!("   - Causality tracking across distributed nodes");
    println!("   - Conflict detection without coordination");
    println!("   - Natural merge via max() operation");

    println!("\n=== Done ===");
}