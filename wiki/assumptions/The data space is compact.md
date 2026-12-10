---
type: assumption
summary: The data space is a compact metric space, the setting in which the Wasserstein distance is compared with the other distances between distributions.
axis: data
source: "[[arjovsky2017wasserstein]]"
locator: "Section 2"
review: draft
---

The space that the data live in is a compact metric space, such as the space of images with entries in a bounded interval.

```quote
Let $\mathcal{X}$ be a compact metric set (such as the space of images $[0,1]^{d}$) and let $\Sigma$ denote the set of all the Borel subsets of $\mathcal{X}$. Let $\text{Prob}(\mathcal{X})$ denote the space of probability measures defined on $\mathcal{X}$.
```

## Remarks

- This is the setting of Section 2 of [[arjovsky2017wasserstein]], in which the distances between distributions are compared and in which the continuity of the Wasserstein distance is stated.
- The space is compact in the hypothesis of Theorem 2 of the source, which compares convergence under the total variation, Jensen–Shannon, Kullback–Leibler and Wasserstein distances; the proof of Theorem 3 uses it, with the Kantorovich–Rubinstein duality, to show that the supremum over the Lipschitz functions is attained.
- It holds for images with entries in a bounded interval, and it fails for unbounded spaces such as all of $\mathbb{R}^d$.
