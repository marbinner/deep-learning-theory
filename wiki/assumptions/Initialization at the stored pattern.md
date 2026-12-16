---
type: assumption
summary: Each retrieval trial initializes the state of the network at the stored pattern being tested.
axis: initialization
models: ["[[Hopfield network]]"]
source: "[[bielmeier2025effects]]"
locator: "Section 2, Memory Capacity"
review: draft
---

The state of the network is **initialized at the stored pattern** being tested: each trial starts from the pattern itself, rather than from a corrupted version of it.

```quote
We follow common practice and initialize the network with each pattern in question and perform one asynchronous update to check retrieval performance (Lucibello & Mézard, 2024; Ramsauer et al., 2020; Demircigil et al., 2017).
```

## Remarks

- The source initializes with each pattern in question and then measures retrieval after the single asynchronous update of [[One asynchronous update]].
