---
type: definition
kind: quantity
summary: "The largest number of functions of a concept class that are nearly pairwise uncorrelated under a distribution, the quantity that bounds the number of statistical queries a learner needs."
source: "[[reyzin2020statistical]]"
locator: "Definition 11"
review: draft
---

For a concept class $\mathcal{F}$ and a distribution $\mathcal{D}$, the **statistical query dimension**, written $s$, is the largest number $s$ such that $\mathcal{F}$ contains $s$ functions $f_1, \dots, f_s$ whose pairwise correlation is at most $1/s$: for every $i \ne j$,

$$ \lvert \langle f_i, f_j \rangle_{\mathcal{D}} \rvert \le \frac{1}{s}, \qquad \langle f_i, f_j \rangle_{\mathcal{D}} = \mathbb{E}_{(x,y) \sim \mathcal{D}}[f_i(x) f_j(x)] . $$

When the distribution is left out, the dimension is the largest one over all distributions. A concept class is therefore hard for statistical query learning when it contains many functions that are nearly orthogonal under some distribution: no single query tells many of them apart.

```quote
For a concept class $C$ and distribution $D$, the statistical query dimension of $C$ with respect to $D$, denoted $\mathrm{SQ\mbox{-}DIM}_{D}(C)$, is the largest number $d$ such that $C$ contains $d$ functions $f_{1},f_{2},\ldots,f_{d}$ such that for all $i\neq j,$ $\left|\left<f_{i},f_{j}\right>_{D}\right|\leq 1/d.$ Note: $\left<f_{i},f_{j}\right>_{D}=\mathbf{E}_{D}[f_{i}\cdot f_{j}].$
```

> [!notation]
> - $s$ — the statistical query dimension of a concept class under a distribution.

## Remarks

- The source attributes the quantity to Blum, Furst, Jackson, Kearns, Mansour and Rudich (1994), and writes the number of functions as `d` and the concept class as a single capital letter; this note writes $s$ and $\mathcal{F}$, because $d$ is the input dimension throughout the wiki.
- The source also defines the dimension with respect to the worst-case distribution, as the largest value over the distributions of a class (Definition 11). The bound of [[Statistical query dimension bounds the number of queries]] is stated for one distribution, and the worst case makes it distribution-free.
- The inner product is the one of functions under the data distribution, which the [[Notation]] writes with the measure as a subscript. In the source the distribution is over the inputs alone; here the distribution is over the pair $(x, y)$, and a concept $f_i$ is a function of the input.
- A related quantity, the statistical dimension, replaces the pairwise correlation by an average over a set of distributions, which is what gives lower bounds for search and optimization problems that have no labels (Section 4.1 of [[reyzin2020statistical]]). This note keeps the version the wiki's statements use.