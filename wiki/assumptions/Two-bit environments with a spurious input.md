---
type: assumption
summary: "The label is a fair coin, and each of two inputs agrees with it with an environment-fixed probability: the two-bit abstraction of Colored MNIST."
axis: data
source: "[[kamath2021invariant]]"
locator: "Section 3"
review: draft
---

An environment fixes two parameters $\alpha, \beta \in [0,1]$. The label $y$ takes the values $+1$ and $-1$ with equal probability, and the two inputs agree with it with the probabilities $1 - \alpha$ and $1 - \beta$: an input $x$ equals $y \cdot \mathrm{Rad}(\delta)$, where $\mathrm{Rad}(\delta)$ takes the value $-1$ with probability $\delta$ and $+1$ with probability $1 - \delta$. The family of environments with the first parameter fixed at $\alpha$ is written $\mathcal{E}_{\alpha}$ and takes $0 < \beta < 1$; $x_1$, the input with the smaller disagreement probability, is the feature correlated with the label in every environment; $x_2$ is the spurious feature.

```quote
We represent each environment $e$ with two parameters $\alpha_{e},\beta_{e}\in[0,1]$. The distribution $\mathcal{D}_{e}$ is defined as [...] Following the experiments with Colored-MNIST as done by Arjovsky et al. (2019), we consider a set of environments $\mathcal{E}_{\alpha}\coloneqq\left\{(\alpha,\beta_{e}):0<\beta_{e}<1\right\}$.
```

> [!notation]
> - $\alpha$, $\beta$ — the two parameters of an environment: the probabilities that $x_1$ and $x_2$ disagree with the label.
> - $\mathrm{Rad}(\delta)$ — the source's two-point random variable: it takes the value $-1$ with probability $\delta$ and $+1$ with probability $1 - \delta$.
> - $\delta$ — the probability argument of $\mathrm{Rad}$: the probability that it takes the value $-1$.
> - $\mathcal{E}_{\alpha}$ — the family of all environments with the first parameter fixed at $\alpha$.

## Remarks

- The source abstracts Colored MNIST: $x_1$ corresponds to the label of the handwritten digit (0-4 or 5-9) and $x_2$ to the colour, which in the original environments of [[arjovsky2019invariant]] agrees with the label with probability $0.8$ or $0.9$ (flip probabilities $0.2$ and $0.1$) and is reversed in the test environment, where it agrees with probability $0.1$.
- The only invariant predictors of $\mathcal{E}_{\alpha}$ are the trivial zero predictor and the predictors that depend on $x_1$ alone (proof of Proposition 5 of the source).
- This is the condition the two results of [[kamath2021invariant]] on these environments hold under; the loss and the algorithm are named by those results.