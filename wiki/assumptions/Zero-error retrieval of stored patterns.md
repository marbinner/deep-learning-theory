---
type: assumption
summary: The retrieval target is a stored pattern of the constructed subset, and only retrieval with zero error is counted as success.
axis: target
models: ["[[Hopfield network]]"]
source: "[[bielmeier2025effects]]"
locator: "Section 2, Memory Capacity"
review: draft
---

The retrieval target is a stored pattern of the subset, and the target error probability is **zero**: a run counts a pattern as stored only when the network retrieves it perfectly.

```quote
Memory Capacity. This is the number of patterns the network can store and retrieve reliably at a given error probability (Friedland, 2024). Our target is $P_{error}=0$.
```

## Remarks

- The source measures capacity by binary search for the largest $K < S$ such that the dense associative memory stores and retrieves the first $K$ patterns perfectly, with normalized inner product one ([[bielmeier2025effects]], Section 3, Capacity Measurement).
