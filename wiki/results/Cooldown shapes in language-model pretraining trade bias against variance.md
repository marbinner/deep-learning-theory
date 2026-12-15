---
type: result
summary: In pretraining a 210M-parameter transformer, cooldown shapes differ in final loss through a bias-variance trade-off across data permutations; the lowered-linear 0.7 and sqrt shapes balance it best.
rigor: empirical
provenance: published
source: "[[dremov2025cooldown]]"
locator: "Section 4.1, Equations (1) and (6), Figures 6 and 7"
about: ["[[Choosing when to anneal]]"]
architectures: ["[[Transformers]]"]
unreported: [data, target, initialization, objective, regime]
review: draft
---

Dremov et al. train 210M-parameter decoder-only transformers on a subset of [[SlimPajama]] with [[AdamW]], holding the pre-cooldown model fixed (26,400 iterations, 2.7B tokens) and varying only the cooldown shape across data permutations: each run is 33,000 steps in total (3.4B tokens), of which the last 20% is the cooldown stage in which the shape is varied. They report:

- The validation loss of a cooldown run decomposes into a bias term and a variance term over data permutations (their Equation 1), and the two trade off against each other across cooldown shapes: high-variance shapes explore the loss surface, low-variance shapes exploit the current basin.
- The lowered-linear shape with parameter $0.7$ and the sqrt shape occupy the position minimising bias plus variance; the lowered-linear $0.7$ shape performs comparably to or better than sqrt, so there is nothing special about the sqrt shape — it is one of the shapes achieving the trade-off.

```quote
From the figure, we observe a clear relationship between bias and variance, which we believe explains why some cooldown shapes tend to perform better than others. In this setting, the optimal cooldown shape is one that achieves the minimum of $bias+variance$. We note that the lowered linear shape with parameter $0.7$ and the sqrt shape occupy an optimal position, achieving a balance between bias and variance. This can be interpreted from an exploration/exploitation perspective: shapes with high variance and low bias tend to explore the loss surface more extensively, leading to significantly different solutions. Conversely, shapes with low variance and high bias tend to exploit the current solution by descending into the loss basin. [...] We observe that the lowered linear $0.7$ cooldown achieves performance comparable to, or even better than, sqrt. This result shows that there is nothing special about the shape of sqrt — it is just one of the shapes that achieves a good trade-off between bias and variance.
```

## Method

For each cooldown shape, the authors train nine models from the same constant-phase checkpoint with identical hyperparameters but different data orders, each for 33,000 steps in total of which the last 20% is the cooldown (Section 4.1). The validation loss of each model is compared with a reference model, the weight-space average of the reference models, giving the bias-variance decomposition of their Equation 1: the loss of the average model minus the reference, plus the average gap of the individual models. The bias and variance contributions of each shape are plotted (Figure 6), and the two leading shapes are compared directly (Figure 7). The same procedure is repeated for a smaller model on a different dataset in Appendix D, with the same conclusion.

## Remarks

- The result is empirical and tied to the setup of the paper: one 210M-parameter decoder-only [[Transformers|transformer]] on a subset of [[SlimPajama]], the cooldown always decaying to zero over 20% of training; the paper does not test other cooldown lengths or endings.
- The bias-variance reading is the authors' interpretation of the measured permutations ("we believe explains"), not a proved statement; the decomposition itself is exact, the claim that it explains the ranking is not.
- The data, target, initialization, objective and regime axes are unreported because the paper varies no data distribution, target, initialization or objective, and states no regime beyond its own runs.