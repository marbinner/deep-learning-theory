---
type: assumption
summary: The training data have been centered and have distinct nonzero singular values, which is what the characterizations of the critical points of the reconstruction loss assume.
axis: data
source: "[[kunin2019landscapes]]"
locator: "Section 1"
review: draft
---

The $n \times d$ data matrix $X$, whose rows are the training inputs, is **mean-centered**, $\sum_{i=1}^n x_i = 0$, and its singular values are distinct and nonzero:

$$s_1 > s_2 > \cdots > s_r > 0,$$

where $r = \operatorname{rank}(X)$ is the number of nonzero singular values. Distinctness and positivity hold for a sample drawn from a continuous distribution with probability one; centering is a choice made before training, and a network with a bias can be replaced by one without, trained on the centered data, at its optimal bias parameters. The singular values are those of [[Singular value decomposition (definition)]]: $s_i$ is the $i$-th largest.

```quote
Consider a data set consisting of points $x_{1},\ldots,x_{n}$ in $\mathbb{R}^{m}$. Let $X\in\mathbb{R}^{m\times n}$ be the data matrix with columns $x_{i}$. We will assume throughout that $k\leq\min\{m,n\}$ and that the singular values of $X$ are positive and distinct. [...] So without loss of generality, we assume $X$ is mean centered and consider the following three LAE loss functions for fixed $\lambda>0$:
```

> [!notation]
> - $r$ — the rank of the data matrix $X$: the number of its nonzero singular values.

## Remarks

- The source writes the data matrix with one column per example, so its singular values are those of $X^\top$ here, the same numbers; its assumption "throughout" covers its Theorems 2.1 and 3.1, and its Theorems 4.1 and 4.2 state the distinctness again, adding for the sum loss that the penalty strength is distinct from every squared singular value. The condition here is the data part of what those theorems assume.
- Centering matters because, at its optimal biases, the loss of a linear autoencoder with biases equals the loss of the bias-free autoencoder on the centered data ([[kunin2019landscapes]], Appendix A; [[plaut2018principal]], Section II-G). Without it, the constant component of the data is reconstructed exactly by any product that maps it to itself, and the principal directions of the centered data are not the whole story.
- Distinctness is needed for the left singular vectors of $X$ to be determined up to sign, which is what lets a trained network be said to learn the principal directions themselves; [[martin2012extraordinary]] note that the best low-rank approximation is not unique when singular values repeat. The theorems of [[kunin2019landscapes]] are stated under this assumption; what happens with repeated singular values the sources do not say.
- The condition says nothing about the distribution of the inputs beyond the sample: it is a condition on the training matrix, not on a population.
