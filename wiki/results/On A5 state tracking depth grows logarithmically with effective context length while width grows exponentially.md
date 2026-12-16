---
type: result
summary: On A5 state tracking, trained transformers fit effective context length N* = 7.2 log2 m - 41.7 against width m and depth L = 4.8 log2 N* - 15.8, so depth grows logarithmically and width exponentially in context length.
rigor: empirical
provenance: published
source: "[[merrill2025little]]"
locator: "Section 7, Figure 2, and Appendix F"
assumes: ["[[A5 state-tracking task]]"]
unreported: [initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Depth-to-width tradeoff in transformers]]"]
review: draft
---

On the [[A5 state-tracking task]], the source trains non-universal transformers with two controlled sweeps: width fixed to $512$ with depths $L \in \{6,9,12,15,18,21,24\}$, and depth fixed to $6$ with widths $m \in \{128,256,512,1024\}$ (Section 7 and Appendix F). For each trained model it measures accuracy at each token index up to $1024$ and defines the effective context length $N^\star$ as the largest token index at which validation accuracy is at least $95\%$, taking the best-performing run per depth-width configuration. Across depth, the fitted relationship is

$$L = 4.8\log_2 N^\star - 15.8,$$

with coefficient of determination $0.93$, and

and across width it is

$$N^\star = 7.2\log_2 m - 41.7,$$

with coefficient of determination $0.98$.

which the source reads as depth growing logarithmically with context length and width growing exponentially in context length (Figure 2 and Section 7).

```quote
Empirically, our detailed experiments designed to bridge the expressivity vs. learnability gap reveal that our theoretical depth requirements for regular language recognition closely match the practical depth requirements for successfully training transformers.
[...]
All depth experiments used a fixed width of 512.
[...]
All width experiments used a fixed depth of 6. We launched 5 runs at widths 128, 258, 512, 1024 with the same hyperparameters, each using a batch size of 64 and $2^{i}=128$.
```

> [!notation]
> - $N^\star$ — the maximum token index at which the model achieves at least $95\%$ validation accuracy; the source writes it `n^{*}` and writes width as `w` and depth as `d`.

## Method

The source trains models with the architecture used by Merrill et al. (2024) on sequences of elements of $A_5$, with the label at each token equal to the cumulative product up to that token (Section 7). Training uses a curriculum: sequences of length $2$, then $4$, doubling up to a fixed maximum power $2^i$; the original depth sweep used $5$ runs at depths $6,12,18,24$ with batch size $64$ and $2^i=128$, a second set added $3$ runs at depths $9,15,18,21$ with batch size $128$ and $2^i=512$ for all runs in that set, and extra depth-$24$ runs used batch size $128$ and $2^i=512$; the width sweep uses depth $6$, widths $128,256,512,1024$, batch size $64$, and $2^i=128$ (Appendix F). Successful runs are evaluated by validation accuracy at each token index up to $1024$, and the source aggregates multiple seeds by taking the run with the largest $N^\star$ for each depth-width pair (Section 7). The reported slopes come from linear fits in Figure 2.

## Remarks

- The source compares the fitted depth slope $4.8$ with the theoretical coefficient $8$ for uniform universal transformers in Theorem 1 and $4$ for non-uniform depth; it says the trained models learned a construction comparable to theory, slightly more wasteful (Section 7).
- The experiments use non-universal transformers, so they test trained models rather than the exact constructions of Theorems 1 and 3; the source says it did not run looped (weight-tied) transformers here (Section 7).
- The aggregation takes the best run per configuration across seeds, and the sweep covers a small set of depths and widths on sequences of length at most $1024$; the fitted slopes are empirical characterizations of this sweep, not bounds on all transformers.
