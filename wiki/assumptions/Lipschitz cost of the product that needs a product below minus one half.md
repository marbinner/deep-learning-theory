---
type: assumption
summary: The loss is a differentiable Lipschitz function of the product of the weights, increasing from minus one half up to some positive value, whose infimum is lower than any value it takes at a product of at least minus one half.
axis: objective
source: "[[shamir2019exponential]]"
locator: "Assumption 1"
review: draft
---

The training objective is $C(w_1 w_2 \cdots w_L)$ for a [[Deep linear network of width one|network of width one]]. The cost $C$ is differentiable and Lipschitz continuous, and it is strictly increasing from $-1/2$ up to some positive value. Its infimum over the products of at least $-1/2$ lies strictly above its infimum over all products, so getting close to the optimum takes a product below $-1/2$.

```quote
$f:\mathbb{R}\rightarrow\mathbb{R}$ is differentiable, Lipschitz continuous and strictly monotonically increasing on any interval $[-\frac{1}{2},z)$ where $z>0$. Moreover, $\inf_{p\in[-\frac{1}{2},\infty)}f(p)-\inf_{p\in\mathbb{R}}f(p)>0$.
```

> [!notation]
> - $C$ — the cost as a function of the product of the weights of a network of width one.

## Remarks

- The source writes the cost as `f`. Its examples are $(p+1)^2$ and $\log(1 + \mathrm{e}^{p})$ as functions of the product $p$: the squared loss and the logistic loss for the input $1$ with the label $-1$. It notes that the asymmetry between positive and negative products is arbitrary and that the results hold with the roles reversed.
