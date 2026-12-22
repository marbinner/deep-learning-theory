---
type: result
summary: On grokking tasks, models pruned at initialization to the sparsity of a grokked ticket, by score or at random, do not generalize faster than the dense model, so sparsity alone does not remove the grokking delay.
rigor: empirical
provenance: published
source: "[[minegishi2023bridging]]"
locator: "Sections 4.1 and 4.2, Figure 5"
assumes: ["[[Modular addition task]]", "[[Trained with AdamW and an explicit weight decay]]", "[[Cross-entropy loss]]", "[[Pruning at initialization (definition)]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]"]
shows: ["[[Grokking]]"]
unreported: [regime]
supports: ["[[Delayed generalization is due to the late discovery of a good subnetwork]]"]
contradicts: ["[[Grokking comes from a weight norm that starts too high and has to fall to a critical value]]"]
about: ["[[Compression of a learned algorithm]]", "[[Grokking]]"]
review: draft
---

On a [[Modular addition task]] with the prime modulus 67, trained with [[AdamW]] and an explicit weight decay, the sparsity of a [[A pruning mask taken after generalization begins removes most of the grokking delay|grokked ticket]] is not what removes the [[Grokking|delayed generalization]]: dense models rescaled to the ticket's $L^1$ and $L^2$ norms still generalize much later than the ticket, and models pruned at initialization by [[Pruning at initialization (definition)|pruning at initialization]] with GRASP, SNIP, SynFlow or at random, to the same sparsity as the ticket, perform worse than the dense model or, in some cases, worse than random pruning. The source reads this as ruling out weight norm and sparsity as the cause, and attributes the effect to the structure of the mask: the Jaccard distance between magnitude-pruning masks at successive epochs spikes exactly when the test accuracy jumps.

```quote
The results show that all PaI methods perform worse than the base model or, in some cases, perform worse than the random pruning. These results indicate that mere sparsity cannot account for the reduced delayed generalization, thereby rejecting Hypothesis 2. [...] Despite having the same initial weight norms, the grokked ticket arrives at generalization much faster than both controlled dense models. This result indicates that the delayed increase in test accuracy is attributable not to the weight norms but to the discovery of good structure.
```

## Method

The source compares, on the modular addition setup of [[A pruning mask taken after generalization begins removes most of the grokking delay]]: the dense base model; the grokked ticket (mask from the trained network after generalization begins, survivors reset to initialization); two controlled dense models obtained by scaling the dense initialization to the ticket's $L^1$ and $L^2$ norms; and four pruning-at-initialization methods — GRASP, SNIP, SynFlow and uniform random — each pruning the same fraction of the weights as the ticket, trained from the initialization with the mask fixed (Sections 4.1, 4.2 and Appendix D). The measure is the test accuracy over training steps; the weights of the dense model start from a normal distribution that the source writes as `N(0, κ/√d_in)`, with `κ = 1` unless stated and without saying whether the second argument is the variance or the standard deviation (Section 3.1). The comparison with the rescaled dense models is repeated on a one-layer transformer, with the same outcome (Figures 13 and 16).

## Remarks

- The statement excludes two candidate causes of the grokking delay, and not grokking: the delay is there in all of the models that it compares with the ticket. It does not say what causes the delay; the source's own account is the structure of the mask, which it measures by the Jaccard distance of successive magnitude-pruning masks and by periodicity of the learned weights (Sections 5.1, 5.2), and which this note does not restate as a result.
- The result concerns the timing of generalization on the task's own pairs; like [[A pruning mask taken after generalization begins removes most of the grokking delay]], it says nothing about accuracy at lengths beyond the task, so it is evidence about the page's question from the side of the mask's origin, not a measurement of length generalization.
- The pruning-at-initialization comparison is at the sparsity of the grokked ticket, which is one point in the sparsity-accuracy curve; the source does not sweep the sparsity of the pruned-at-initialization models, so the statement is about that one comparison.
- The source writes the norm ratio as `r_p` and the norm of the ticket's masked initialization as `\|\bm{\theta}_{0}\odot\bm{m}_{t_{\text{gen}}}^{k}\|_{p}`; the mask subscript `t_{\text{gen}}` is the step of the source's own notation, which this note translates as $t_{\mathrm{gen}}$. This note describes the construction in words instead of symbols.
- The contradiction with [[Grokking comes from a weight norm that starts too high and has to fall to a critical value]] concerns the start only: a dense model that starts at the smaller norm of the ticket does not generalize faster than the dense model at its usual norm (Sections 1 and 4.1). The $L^2$ norm still falls in these runs as the test accuracy rises, and the source does not say that the smaller start is below a critical norm.
