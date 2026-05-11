# Vector Clocks

A production-ready implementation of vector clocks for conflict-free replicated data in distributed systems.

## What are Vector Clocks?

Vector clocks track causal history across distributed nodes. Each node maintains a vector of logical counters—one per node—and causality is determined by comparing these vectors.

```
Node A: { A:2, B:1 }
Node B: { A:2, B:2 }
         └── B happened after A saw B's state
```

## Key Operations

| Operation | Description |
|-----------|-------------|
| `increment(node)` | Advance local logical clock |
| `merge(other)` | Take max of each component |
| `happened_before(other)` | True if other supersedes self |
| `is_concurrent_with(other)` | True if neither dominates—conflict! |

## How It Works

```
┌─────────────┐     ┌─────────────┐
│   us-east   │     │   eu-west   │
│  {A:1}      │     │  {B:1}      │
└──────┬──────┘     └──────┬──────┘
       │                   │
       ▼                   ▼
   "Alice"             "Alice"
       │                   │
       └─────────┬─────────┘
                 ▼
           CONFLICT!
           {A:1} ∥ {B:1}
           ↓ merge ↓
           {A:1, B:1}
```

## Conflict Resolution

When vectors are **concurrent**, applications must resolve:

- **Last-Write-Wins**: Compare timestamps or node IDs
- **Application Merge**: Combine values semantically
- **Prompt Resolution**: Return all versions for user resolution

## Run It

```bash
cargo run    # Interactive demo
cargo test   # 4 unit tests
```

## Architecture

```
src/main.rs
├── NodeId         # Identifier for cluster nodes
├── VectorClock    # Core data structure (BTreeMap<NodeId, u64>)
├── Replica        # KV store with version metadata
└── Demo           # 3-replica sync simulation
```

## Real-World Usage

This pattern is used in:
- **DynamoDB** (AWS): Causal consistency
- **Cassandra**: Lightweight transactions
- **Riak**: Conflict-free replicated data types
- **CockroachDB**: Distributed SQL timestamps

## Learn More

- [DDIA Chapter 5: Consistency and Consensus](https://www.oreilly.com/library/view/designing-data-intensive-applications/9781491903063/)
- [Dynamo Paper: Sections 4-5](https://www.allthingsdistributed.com/wired/ea-papers/2007/dynamo.html)