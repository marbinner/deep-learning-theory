---
type: assumption
summary: The network is taken in the infinite-width limit, and the fixed dataset size is large enough to generalize eventually but not so large that train and test loss track each other.
axis: regime
source: "[[kumar2023grokking]]"
locator: "Abstract, Section 5 and Appendix Section 11.1"
review: draft
---

The network is taken in the infinite-width limit, and the fixed dataset is large enough that the network can generalize eventually, but not so large that the training loss perfectly tracks the test loss at all epochs.

```quote
At infinite width, the network has the following value under random initialization (since $\bar{\bm{w}}=0$ and $\bm{M}=\bm{I}$) [...] the dataset size is large enough so that it is possible for the network to generalize eventually, but not so large that train loss perfectly tracks test loss at all epochs
```

## Remarks

- The source states the dataset-size condition in the abstract and discusses the intermediate sample-size range in Section 5. The infinite-width limit is stated in Section 11.1, where the initial NTK is diagonalized.
