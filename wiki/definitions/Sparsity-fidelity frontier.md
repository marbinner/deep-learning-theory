---
type: definition
kind: object
summary: The curve of the best reconstruction error that a family of sparse autoencoders reaches at each level of sparsity.
source: "[[karvonen2025saebench]]"
locator: "Section 3.2.1"
review: draft
---

The **sparsity-fidelity frontier** of a family of sparse autoencoders is the curve in the plane of sparsity and reconstruction fidelity that holds, for each number of active latents $L_0$, the best reconstruction error that the family reaches. Sparsity is measured by $L_0$, the number of latents that are nonzero on an input; a lower $L_0$ is a higher sparsity. Reconstruction fidelity is measured by the mean squared error between the activation $x$ and its reconstruction $\hat x$, or by [[Loss recovered]]. A point on the frontier is better than another when it has a smaller $L_0$ at the same reconstruction error, or a smaller error at the same $L_0$.

```quote
Sparsity is quantified by the $L_{0}$ norm and often approximated by an $L_{1}$ norm training objective or enforced by a TopK mask. Reconstruction (fidelity) is quantified by mean squared error or the loss recovered score [...] The sparsity-fidelity trade-off has dominated recent SAE development, typically appearing as the primary evaluation metric in new architectures [...] We therefore regard the sparsity-fidelity curve as necessary but not sufficient for evaluating SAEs.
```

> [!notation]
> - $L_0$ — the number of active latents: the number of entries of the hidden vector that are nonzero on an input.
> - $\hat x$ — the reconstruction of the activation $x$ produced by the sparse autoencoder.

## Remarks

The source calls the curve the "sparsity-fidelity trade-off" and the "sparsity-fidelity curve". The definition here makes the frontier a Pareto frontier: a family that has a larger reconstruction error at every sparsity level is dominated and does not change it. The source's own comparison of architectures is made at a fixed number of latents and at a fixed sparsity level, which are two cross-sections of this plane.
