---
type: assumption
summary: A pattern is counted as retrieved when one asynchronous update of the network from the stored pattern gives a state with normalized inner product one with that pattern.
axis: algorithm
models: ["[[Hopfield network]]"]
source: "[[bielmeier2025effects]]"
locator: "Section 2, Memory Capacity"
review: draft
---

The retrieval test performs **one asynchronous update** of the network, starting from the pattern under test, and checks whether the resulting state recovers that pattern with normalized inner product one.

```quote
We follow common practice and initialize the network with each pattern in question and perform one asynchronous update to check retrieval performance (Lucibello & Mézard, 2024; Ramsauer et al., 2020; Demircigil et al., 2017).
```

## Remarks

- The source measures capacity with zero allowed error: a pattern is counted only if one update retrieves it perfectly ([[bielmeier2025effects]], Section 2 and Section 3, Capacity Measurement).
- This test is not the multi-step asynchronous dynamics of [[Asynchronous sign updates]]; it is a single update from each stored pattern.
