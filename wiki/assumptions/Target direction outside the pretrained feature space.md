---
type: assumption
summary: The true target direction is not in the span of the pretrained features, and the data subspace is not orthogonal to their union with it.
axis: [target, initialization]
source: "[[kumar2022fine]]"
locator: "Section 3.3"
review: draft
---

The true target direction $w^\star$ is not in the row space $\mathcal{R}_0$ of the pretrained extractor, and the data subspace $\mathcal{S}$ is not orthogonal to the subspace $R_{\mathrm{aug}}$ spanned by $\mathcal{R}_0$ and $w^\star$:

$$w^\star \notin \mathcal{R}_0, \qquad \cos\theta_{\max}(\mathcal{S},R_{\mathrm{aug}})\neq 0 .$$

```quote
Suppose $w_{\star}
ot\in R_{0}$, $\cos	heta_{\mathsf{max}}(S,{R_{\mathsf{aug}}})
eq 0$, and that fine-tuning converges to a local minimum of its loss, then fine-tuning does better ID almost surely:
```

> [!notation]
> - $\theta_{\max}$ — the largest principal angle.
> - $w^\star$ — the target direction.
> - $\mathcal{S}$ — the row space of the training inputs.
> - $\mathcal{R}_0$ — the row space of the pretrained feature extractor.
> - $R_{\mathrm{aug}}$ — the subspace spanned by $\mathcal{R}_0$ and $w^\star$.

## Remarks

- The source writes the augmented subspace as `R_{aug}`. This note keeps it upright because it is a fixed subspace built from two objects.
- The condition says that the target is not already representable by the pretrained features, so linear probing has something to lose; the paper's Proposition 3.6 concludes that fine-tuning has the lower in-distribution risk under it.