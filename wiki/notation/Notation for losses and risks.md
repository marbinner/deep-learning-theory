---
type: notation
summary: Symbols for the loss, the training objective, risks, and the complexity of a function class.
---

## Losses and risks

- $\ell(\hat y, y)$ — the loss on one example, for a prediction $\hat y$ and a label $y$.
- $\mathcal{L}(\theta)$ — the training objective, as a function of the parameters: the average loss on the training sample, plus the penalty if there is one.
- $R$ — the risk: the expected loss on a new example drawn from $\mathcal{D}$, $R(f) = \mathbb{E}\, \ell(f(x), y)$. A subscript or an argument says which risk is meant, as in $R_X$ for the risk given the training inputs.
- $\hat R$ — the empirical risk: the average loss on the training sample, $\hat R(f) = \frac{1}{n} \sum_{i=1}^{n} \ell(f(x_i), y_i)$.
- $\mathcal{B}$ — the squared bias term of a risk.
- $\mathcal{V}$ — the variance term of a risk.

## Complexity of a function class

- $\operatorname{Rad}_n(\mathcal{F})$ — the Rademacher complexity of the function class $\mathcal{F}$ on $n$ examples.
- $\operatorname{VCdim}(\mathcal{F})$ — the Vapnik–Chervonenkis dimension of $\mathcal{F}$.
