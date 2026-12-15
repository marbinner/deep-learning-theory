---
type: assumption
summary: The interior of the union of the observational and interventional latent supports is a non-empty subset of the latent space.
axis: data
source: "[[ahuja2023interventional]]"
locator: "Assumption 4.1"
review: draft
---

In a [[Causal representation model (definition)|causal representation model]], the interior of the union $\mathcal{Z} \cup \mathcal{Z}^{(i)}$ of the supports of the observational and interventional latent distributions is a non-empty subset of $\mathbb{R}^r$.

```quote
The interior of the support of $z$, $\mathcal{Z}\cup\mathcal{Z}^{(i)}$, is a non-empty subset of $\mathbb{R}^{d}$.
```

## Remarks

The source writes the latent dimension as `d`, which this wiki writes $r$. The assumption is on the `data`: it asks that the latent distribution, alone or under the intervention, put mass on a set with a non-empty interior, which rules out a latent variable supported on a lower-dimensional set.

The source's Assumption 5.2 applies the same kind of condition to the unintervened latents under an intervention, and is a separate condition [[Unintervened latent support has non-empty interior]].
