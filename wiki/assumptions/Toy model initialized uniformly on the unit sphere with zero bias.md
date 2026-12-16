---
type: assumption
summary: The toy model's representation vectors are initialized independently and uniformly on the unit sphere, and its bias is initialized to zero.
axis: initialization
source: "[[guo2026emergent]]"
locator: "Appendix B"
review: draft
---

In the toy-model experiments each representation vector is drawn independently and uniformly from the unit sphere in the latent space, and the bias is initialized to zero.

```quote
Initialization of $\bm{W}$: each representation vector $\bm{w}_{i}$ is drawn independently and uniformly from the unit sphere in $\mathbb{R}^{m}$. The initial configuration is thus a random projection frame with $s_{i}=1$ for all features.
[...]
Initialization of $\bm{b}$: $\bm{b}=\bm{0}$.
A new batch is randomly sampled from the data distribution at every step, so the model is trained on the input ensemble instead of a fixed dataset.
```

## Remarks

The source writes the representation matrix as `\bm{W}` and the bias as `\bm{b}`. The condition fixes only the initialization; the optimizer and schedule are recorded separately in [[Toy model trained by Adam with cosine learning-rate decay]].
