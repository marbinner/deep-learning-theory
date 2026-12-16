---
type: result
summary: "For a causally masked transformer trained by next-token prediction, the loss gradient at any layer and token position decomposes into direct, pre-cached, and shared components."
rigor: proved
kind: theorem
provenance: published
source: "[[rofin2026understanding]]"
locator: "Proposition 3.1"
assumes: ["[[Autoregressive next-token objective]]"]
uses: []
architectures: ["[[Transformers]]"]
independent-of: [data, target, initialization, algorithm, regime]
about: ["[[Learning a latent state machine]]"]
review: draft
---

For a causally masked [[Transformers|transformer]] trained by next-token prediction ([[Autoregressive next-token objective]]), fix a layer and a token position. The gradient of the training loss with respect to the parameters $\theta$ splits into three terms: the direct component, from paths through the residual-stream representation at that layer and position to the loss on the immediate next token; the pre-cached component, from paths through that representation to losses at later token positions after attention; and the shared component, from paths that do not pass through that representation but act through parameters shared across positions. The three components sum exactly to the total loss gradient.

```quote
#### Proposition 3.1 (Loss gradients decomposition) .
For any layer $k$ and position $i$,

$$\displaystyle\nabla_{\theta}L=\nabla_{\theta}L^{k}_{i\;\mathrm{(direct)}}+\nabla_{\theta}L^{k}_{i\;\mathrm{(pre\text{-}cached)}}+\nabla_{\theta}L^{k}_{i\;\mathrm{(shared)}}.$$

By Proposition 3.1, for each $i$ and $k$, the total gradients that are backpropagated to the model parameters after computing the loss on one training batch can be split into three terms distinctive in their nature: direct, pre-cached, and shared components.
```

## Proof

[[rofin2026understanding]] proves Proposition 3.1 in Appendix A by partitioning the computational-graph paths from parameters to the loss according to whether they pass through the residual stream at the specified layer and position and, if so, whether they reach the immediate next-token loss or a later position through attention.

## Remarks

- The paper argues from this decomposition that pre-caching and circuit sharing let the token distribution at positions later than the next token influence representations at earlier positions, so features useless for the immediate next token can still be learned ([[rofin2026understanding]], Sections 1 and 3.3).
- The paper tests this with myopic and untied-training ablations on toy tasks, and with a myopic-training ablation on OthelloGPT; disabling pre-caching and circuit sharing substantially reduces probing performance for features that are useless for the immediate next token on the toy tasks, and a myopic OthelloGPT learns a weaker board-state representation ([[rofin2026understanding]], Sections 3.2, 4.1-4.2, and Appendix E.2).
- The decomposition is exact for the training gradient; the paper's attribution of feature emergence to the three components uses a first-order influence approximation and is evidence for the mechanism rather than a complete causal characterization.
