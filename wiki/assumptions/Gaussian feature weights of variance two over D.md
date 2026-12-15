---
type: assumption
summary: The random feature weights have independent Gaussian entries of mean zero and variance two over the width D.
axis: initialization
source: "[[beaglehole2024average]]"
locator: "Proposition A.1"
review: draft
---

Let $W$ be a random matrix with $D$ rows and $d$ columns whose entries are independent Gaussian random variables with mean zero and variance $2/D$.

```quote
Let $W\in\mathbb{R}^{D\times d}$ be a weight matrix whose entries are initialized i.i.d. from $\mathcal{N}(0,2/D).$
```

> [!notation]
> - $D$ — the number of rows of the random matrix $W$, the width of the random feature map; the source writes it `D`.
