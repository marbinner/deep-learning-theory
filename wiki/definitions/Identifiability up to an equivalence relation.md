---
type: definition
kind: property
summary: A model is identifiable up to an equivalence relation on its parameters when two parameter values that give the same distribution of the observations are equivalent.
source: "[[khemakhem2020variational]]"
locator: "Definition 1"
review: draft
---

Let $\sim$ be an equivalence relation on the set of parameters of a model. The model is **identifiable up to** $\sim$, or $\sim$-identifiable, if two parameter values that assign the same distribution to the observations are equivalent:

$$P_\theta(x) = P_{\tilde\theta}(x) \ \text{for all } x \quad \Longrightarrow \quad \tilde\theta \sim \theta .$$

```quote
Let $\sim$ be an equivalence relation on $\Theta$. We say that (1) is identifiable up to $\sim$ (or $\sim$-identifiable) if $$p_{\bm{\theta}}(\mathbf{x})=p_{\tilde{\bm{\theta}}}(\mathbf{x})\implies\tilde{\bm{\theta}}\sim\bm{\theta}$$ (12)
```

> [!notation]
> - $P_\theta$ — the distribution of the observations under the parameter $\theta$.

## Remarks

This is the strict definition of [[Identifiability of a model]] weakened to an equivalence relation, and it is the form in which identifiability is available for deep latent-variable models, whose parameters are not determined by the data even in principle. The content of such a result is the relation: a large relation makes the statement weak, and the useful results name one that leaves only transformations judged harmless, such as a permutation of the components or a linear map.

The equivalence classes of the relation are what the source calls the identifiability classes.
