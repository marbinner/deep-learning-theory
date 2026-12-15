---
type: definition
kind: property
summary: "A classifier is certifiably robust when for any input one can obtain a guarantee that its prediction is constant on some set around that input."
source: "[[cohen2019certified]]"
locator: "Section 2"
review: draft
---

A classifier $f$ is **certifiably robust** if for any input $x$ one can obtain a proof that its prediction is constant on some set $\mathcal{S}(x)$ around $x$: $f(x') = f(x)$ for every $x' \in \mathcal{S}(x)$. The set is often an $\ell_2$ or $\ell_\infty$ ball around $x$, and the largest radius of such a ball for which a certificate proves constancy is the [[Certified radius|certified radius]]. A certificate at a particular input establishes the guarantee there; the property does not depend on which attacks were tried against the classifier.

> [!notation]
> - $\mathcal{S}$ — the set of allowed perturbations around the input over which the prediction is certified not to change.

```quote
A classifier is said to be certifiably robust if for any input $x$, one can easily obtain a guarantee that the classifier’s prediction is constant within some set around $x$, often an $\ell_{2}$ or $\ell_{\infty}$ ball.
```

## Remarks

- The source's definition speaks of a guarantee obtained for any input $x$, on some set around $x$; a certificate at one input establishes that guarantee for that input.
- A certificate makes the property true; it does not certify that the classifier is correct on $x$, only that its prediction does not change in $\mathcal{S}(x)$.
