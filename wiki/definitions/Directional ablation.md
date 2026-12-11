---
type: definition
kind: procedure
axis: algorithm
summary: Removing the component of every residual stream activation along one direction, so that the model never represents that direction, either during the forward pass or by editing the weights that write to it.
source: "[[arditi2024refusal]]"
locator: "Section 2.4"
review: draft
---

**Directional ablation** erases one direction from a model's residual stream. Let $u$ be a direction and $\hat u = u/\lVert u\rVert$ the unit vector along it; at every activation of the residual stream, the component along $\hat u$ is removed by projecting it out:

$$h^{(l)} \leftarrow h^{(l)} - \hat u\, \hat u^\top h^{(l)},$$

with $h^{(l)}$ the residual stream activation of [[Activation steering]]. The paper applies this at every activation of each layer and at every token position, including the activations that attention and the MLP write back, so that the direction is never represented anywhere in the stream during the forward pass.

The same operation can be written into the weights. Every matrix that writes to the residual stream—the embedding, the positional embedding, the attention output and the MLP output—has its columns orthogonalised against $\hat u$, which prevents the model from writing the direction at all. The paper shows that the two forms are equivalent (Appendix E).

```quote
To investigate the role of a direction $\hat{\mathbf{r}}\in\mathbb{R}^{d_{\text{model}}}$ in the model’s computation, we can erase it from the model’s representations using directional ablation. Directional ablation “zeroes out” the component along $\hat{\mathbf{r}}$ for every residual stream activation $\mathbf{x}\in\mathbb{R}^{d_{\text{model}}}$: [...] We perform this operation at every activation $\mathbf{x}_{i}^{(l)}$ and $\tilde{\mathbf{x}}_{i}^{(l)}$, across all layers $l$ and all token positions $i$. This effectively prevents the model from ever representing this direction in its residual stream.
```

## Remarks

The source writes the direction as `\hat{r}` and its residual stream activation as `x`, and writes the weight-space form as `W_out' <- W_out - \hat{r} \hat{r}^T W_out`. This note writes the direction $u$ and the activation $h^{(l)}$, as the wiki does, and keeps the source's word for the operation.

Ablation is the complement of [[activation steering]]: steering adds a multiple of a direction, ablation removes it. The paper uses both, since a direction that matters for a behaviour should change it in one way when it is added and in the other when it is removed.
