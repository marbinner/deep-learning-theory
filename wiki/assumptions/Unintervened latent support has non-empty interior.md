---
type: assumption
summary: Under a hard do intervention on one latent coordinate, the support of the remaining coordinates has a non-empty interior.
axis: data
source: "[[ahuja2023interventional]]"
locator: "Assumption 5.2"
review: draft
---

In a [[Causal representation model (definition)|causal representation model]] under a [[Hard do intervention on one latent coordinate|hard do intervention]] on coordinate $i$, the interior of the support of the distribution of the unintervened coordinates $z_{-i}$ is a non-empty subset of $\mathbb{R}^{r-1}$.

```quote
The interior of support of distribution of unintervened latents $\mathbb{P}_{Z_{-i}}^{(i)}$ is a non-empty subset of $\mathbb{R}^{d-1}$.
```

## Remarks

The source writes the latent dimension as `d`, which this wiki writes $r$. The assumption is on the `data`: it requires the intervention to leave the remaining latent coordinates with support of full dimension in their subspace. It is a condition for Theorem 5.3, separate from [[Latent support has non-empty interior]], which concerns the observational and interventional supports jointly.
