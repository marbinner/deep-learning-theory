---
type: definition
kind: quantity
summary: The expected outer product of the gradient of the log model density with itself, the matrix that the natural gradient inverts.
source: "[[kunstner2019limitations]]"
locator: "Section 3.2, Equation (6)"
review: draft
---

Let $q_\theta(y \mid x)$ be the conditional density that a model assigns to a label $y$ given an input $x$, and let $\mathcal{D}$ be the distribution of the inputs. The **Fisher information matrix** is

$$F(\theta) = \mathbb{E}_{x \sim \mathcal{D}} \mathbb{E}_{y \sim q_\theta(\cdot \mid x)} \left[ \nabla_\theta \log q_\theta(y \mid x) \, \nabla_\theta \log q_\theta(y \mid x)^\top \right].$$

It is the expected outer product of the gradient of the log likelihood, with the label drawn from the model rather than from the data. The source writes the matrix for the empirical distribution over the training inputs as a sum over the training examples, which is $n$ times the per-example Fisher, the form above with that empirical distribution in place of $\mathcal{D}$.

```quote
This is what statisticians would call the “Fisher information” of the model $p_{\theta}(x,y)$. However, we typically do not know the distribution over inputs $p(x)$, so we use the empirical distribution over $x$ instead and compute the Fisher information of the conditional distribution $\prod_{n}p_{\theta}(y|x_{n})$;

$\displaystyle\textstyle\mathrm{F}_{\prod_{n}p_{\theta}(y|x_{n})}(\theta)=\sum_{n}\mathop{\mathbb{E}}_{y\sim p_{\theta}(y|x_{n})}\left[\nabla_{\theta}\log p_{\theta}(y|x_{n})\nabla_{\theta}\log p_{\theta}(y|x_{n})^{T}\right].$

(6)

This is Eq. (2), which we call the “Fisher”.
```

> [!notation]
> - $q_\theta(y \mid x)$ — the conditional density of the label under the model with parameters $\theta$.
> - $F(\theta)$ — the Fisher information matrix at $\theta$.

## Remarks

- The source writes the density as `p_{\theta}` and the matrix as `F`; the wiki writes $q_\theta$ for the model density so that $p$ keeps its meaning as the number of parameters.
- The second equality in the source's Equation (4), that the Fisher is also the negative expected Hessian of the log density, holds when the density is normalized and sufficiently regular; the definition above uses the outer-product form.
- With the empirical distribution over inputs the source's matrix is a sum over the training examples; that sum is $n$ times the per-example Fisher computed with the empirical distribution, and the per-example Fisher with $\mathcal{D}$ is the form above. The source's Equation (5), the Fisher for `N` samples from the population, carries the factor `N`.
- The matrix is symmetric and positive semidefinite, though not necessarily positive definite ([[bottou2018optimization]], Section 6.4, Equation (6.21) and the paragraph after it).