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

```figure
id: a5-depth-width-log-fit
title: The fitted width $N^\star = 7.2\log_2 m - 41.7$ and the fitted depth $L = 4.8\log_2 N^\star - 15.8$ of the A5 sweeps, against $\log_2 m$
about: The two fitted relationships of the empirical finding on the A5 state-tracking task, from Figure 2 and Section 7 of Merrill and Sabharwal, "A Little Depth Goes a Long Way: The Expressive Power of Log-Depth Transformers" (arXiv:2503.03961), drawn in the symbols of this note. The source plots the two fits on two separate axes — depth against $\log_2 N^\star$ and width against $\log_2 m$ — and this figure joins them on one axis, the base-2 logarithm of the width, from 2 to 10, that is widths from 4 to 1024, although the sweep the fit comes from measured only widths 128 to 1024. The rising curve is the width fit $N^\star = 7.2\log_2 m - 41.7$ ($r^2 = 0.98$): the effective context length grows only linearly in $\log_2 m$, which the source reads as the width growing as $\exp(\Theta(N^\star))$; the figure shows the fit only over the widths the sweep measured, where $N^\star$ runs from $8.7$ to $30.3$ and the line looks nearly straight. The flat curve is the source's depth fit $L = 4.8\log_2 N^\star - 15.8$ ($r^2 = 0.93$) inverted, as the context length $N^\star = 2^{(L+15.8)/4.8}$ that a depth $L$ reaches; the source states it the other way, as depth against $\log N^\star$, and the inversion is not a value the sweep measured: it leaves the plotted range from the second step of the control on, and the source reports the original depth-$24$ runs as being at the ceiling $N^\star = 128$. It does not depend on the width, because the depth sweep fixed the width at 512 and never varied it; the vertical rule marks that one width, and belongs to the width curve alone, where the fit gives $N^\star = 23.1$. Both are the formulas the source fitted, not simulations of trained models.
x: $\log_2 m$, the width *m* on a logarithmic axis | 2 .. 10
y: effective context length *N*⋆ | 0 .. 34
control: dep | the depth *L* of the depth fit | 6, 9, 12, 15, 18, 21, 24 | 6
let: n = 2^((dep + 15.8) / 4.8)
series: width fit, widths 128 to 1024 at depth 6 | 7.2 * x - 41.7
series: depth fit at *L*, inverted | n | grey
rule: x = 9 | the one width the depth sweep used, *m* = 512
```

> [!notation]
> - $N^\star$ — the maximum token index at which the model achieves at least $95\%$ validation accuracy; the source writes it `n^{*}` and writes width as `w` and depth as `d`.

## Method

The source trains models with the architecture used by Merrill et al. (2024) on sequences of elements of $A_5$, with the label at each token equal to the cumulative product up to that token (Section 7). Training uses a curriculum: sequences of length $2$, then $4$, doubling up to a fixed maximum power $2^i$; the original depth sweep used $5$ runs for each of the depths $6$, $12$, $18$ and $24$ with batch size $64$ and $2^i=128$, the source launched a second set of runs at the depths $9$, $15$, $18$ and $21$ "seeking to clarify the trend between these original data points", with batch size $128$ and $2^i=512$, as did $3$ extra depth-$24$ runs launched because the original depth-$24$ runs were at the ceiling $N^\star=128$ (Appendix F gives no run count per depth for the second set; in total it lists $5$ runs at depths $6$, $12$ and $8$, $3$ runs at depths $9$, $15$, $18$ and $21$, and $8$ runs at depth $24$); the width sweep uses depth $6$, widths $128,256,512,1024$ with $5$ runs each, batch size $64$, and $2^i=128$ (Appendix F). Each trained model is evaluated by validation accuracy at each token index from $1$ to $1024$, and the source aggregates the seeds of one depth-width pair by taking the run with the largest $N^\star$ (Section 7). The reported slopes come from linear fits in Figure 2.

## Remarks

- The source compares the fitted depth slope $4.8$ with the theoretical coefficient $8$ for uniform universal transformers in Theorem 1 and $4$ for non-uniform depth; it says the trained models learned a construction comparable to theory, slightly more wasteful (Section 7).
- The experiments use non-universal transformers, so they say nothing about the looped construction of Theorem 1; the source notes in its Limitations that the experiments were conducted with non-looped transformers and that it would be interesting to evaluate how the depth requirements change if the transformer must re-use the same weights across layers (Limitations).
- The aggregation takes the best run per configuration across seeds, and the sweep covers a small set of depths and widths on sequences of length at most $1024$. The fitted slopes are the empirical characterizations of this sweep that the source reports; that they are not bounds on all transformers is this note's reading, not the source's: the source reads its own slope as evidence that the trained models learned a construction comparable to its theory.
- The source's own run list in Appendix F names "depths 6, 12, and 8" among the original runs, where Section 7 says the depth sweep varies over $\{6,9,12,15,18,21,24\}$; the depth $8$ appears nowhere else in the paper, and this note follows Section 7.
