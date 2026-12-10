---
type: assumption
summary: The sparse autoencoders of Mistral 7B are trained by AdamW with a linear warm-up, an L_p sparsity penalty and dead-feature resampling.
axis: algorithm
source: "[[engels2024not]]"
locator: "Appendix E"
review: draft
---

The sparse autoencoders of Mistral 7B are trained by AdamW, with weight decay $10^{-3}$ and learning rate $0.0002$ with a linear warm-up, under an $L_p$ sparsity penalty with $p=1/2$ and coefficient $\lambda=0.012$, and with dead-feature resampling five times over training.

```quote
To train our SAEs, we use an $L_{p}$ sparsity penalty for $p=1/2$ with sparsity coefficient $\lambda=0.012$. [...] We use an AdamW optimizer with weight decay $10^{-3}$ and learning rate 0.0002 with a linear warm up. We apply dead feature resampling (Bricken et al., 2023) five times over the course of training to converge on SAEs with around 1000 dead features.
```

## Remarks

The source reports the optimizer, its weight decay and learning rate, the sparsity penalty and the resampling schedule, but not the initialization of the autoencoder weights. A result that cites this condition leaves initialization under `unreported`.
