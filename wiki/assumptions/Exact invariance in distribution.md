---
type: assumption
summary: Every transformation in the augmentation group leaves the input distribution unchanged.
axis: data
source: "[[chen2020group]]"
locator: "Section 4"
review: draft
---

A group of transformations acts on the input space, and each input is drawn from the data distribution. An augmentation is **exactly invariant in distribution** when every transformation drawn from the augmentation distribution leaves the input distribution unchanged. In the source's notation, a transformation preserves the law of the input:

$$g\xi=_{\mathrm{law}}\xi$$

```quote
we present our theoretical results for data augmentation under the assumption of exact invariance: $gX=_{d}X$ for almost all $g\sim\mathbb{Q}$ and $x\sim\mathbb{P}$.
```

> [!notation]
> - $g$ — a transformation drawn from the augmentation distribution.
> - $G$ — the group of transformations applied by augmentation.
> - $\mathbb{Q}$ — the distribution from which each transformation is drawn.
> - $\xi$ — a generic input.
> - $=_{\mathrm{law}}$ — equality in distribution.

## Remarks

- The source uses this condition in Section 4, assuming $gX=_{d}X$ for almost all $g\sim\mathbb{Q}$ and $x\sim\mathbb{P}$, with $\mathbb{Q}$ the Haar probability measure for convenience and most results extending to more general measures.
- For a regression target, [[chen2020group]] also uses conditional invariance—the conditional law of a transformed input given a label is the conditional law of the original input—and shows that it is equivalent to joint invariance of the input-label pair.
- [[Approximate invariance in Wasserstein distance]] is the corresponding quantitative relaxation.