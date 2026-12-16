---
type: assumption
summary: The graph-level readout of the sum-aggregation GNN is a two-layer overparameterized ReLU MLP trained in the NTK regime, as the source's proof of Corollary 1 assumes.
axis: architecture
source: "[[xu2021how]]"
locator: "Appendix B.4"
review: draft
---

The graph-level readout $\text{MLP}^{(K+1)}$ of the [[Message-passing GNN|message-passing]] GNN is a two-layer overparameterized ReLU MLP trained in the [[NTK parameterization|NTK regime]]: the [[Two-layer ReLU network (definition)|two-layer ReLU network]] of [[A two-layer ReLU network in the NTK regime extrapolates linearly along every ray]], trained on the [[Squared loss]] by [[Gradient flow (definition)|gradient flow]] at width to infinity. The source adds this assumption to the proof of its Corollary 1 because [[A two-layer ReLU network in the NTK regime extrapolates linearly along every ray]] is proved for two-layer networks, and says the result extends to more layers.

> [!notation]
> - $\text{MLP}^{(K+1)}$ — the graph-level readout of the GNN; the source writes it with the calligraphic `MLP` and superscript `$K+1$`.

```quote
Because the max function cannot be decomposed as the composition of piece-wise linear functions, the $\text{MLP}^{(K+1)}$ module in GNN must learn a function that is not piece-wise linear over domains outside the training data range. Since Theorem 1 proves for two-layer overparameterized MLPs, here we also assume $\text{MLP}^{(K+1)}$ is a two-layer overparameterized MLP, although the result can be extended to more layers.
```

## Remarks

- The condition is the readout half of the setting of the source's Corollary 1: the corollary is printed as a single sentence with no proof of its own, and its proof in Appendix B.4 assumes the readout is exactly the module whose linear extrapolation [[A two-layer ReLU network in the NTK regime extrapolates linearly along every ray]] states.
- The source says the result can be extended to more layers, but proves the linear extrapolation only for two layers (Appendix B.1); the assumption names what the proof goes through, not the most general readout.