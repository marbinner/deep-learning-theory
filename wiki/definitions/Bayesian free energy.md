---
type: definition
kind: quantity
summary: Minus the logarithm of the marginal likelihood of the training sample, the quantity whose expansion in the sample size carries the learning coefficient.
source: "[[watanabe2022recent]]"
locator: "Section 2, Eq. (9)"
review: draft
---

Let the training set be a sample $S$ of $n$ examples drawn from the true distribution $\mathcal{D}$ of the data, let the model assign to the labels a conditional density that the parameter $\theta \in \mathbb{R}^p$ fixes, and let $\varrho(\theta)$ be a prior density on the parameters. The **marginal likelihood** of the sample is the likelihood of its labels under the model, averaged over the prior,

$$\mathbb{P}(S) = \int \varrho(\theta) \, \mathbb{P}(S \mid \theta) \, \mathrm{d}\theta ,$$

where $\mathbb{P}(S \mid \theta)$ is the probability of the labels of the sample under the model at $\theta$. The **Bayesian free energy** of the model and the prior on that sample is

$$F_n := -\log \mathbb{P}(S) .$$

It is a function of the sample alone, so it is a random variable; its expectation is the divergence of the sample's distribution under the model from its distribution under the truth, plus $n$ times the entropy of the truth, and it is that expectation whose expansion in $n$ the framework computes ([[watanabe2022recent]], Section 2, Eqs. (11), (12)).

```quote
where

$$p(X^{n})=\int\pi(\theta)\prod_{i=1}^{n}p(X_{i}|\theta)d\theta$$

is the marginal likelihood. [...] The free energy $F_{n}$, which is equal to the minus log marginal likelihood, and the generalization loss $G_{n}$ are defined respectively by

$\displaystyle F_{n}$
$\displaystyle=-\log p(X^{n}),$
```

> [!notation]
> - $F_n$ — the Bayesian free energy of a model and a prior on a sample of $n$ examples.
> - $\varrho(\theta)$ — the prior density on the parameters.

## Remarks

- The source writes the sample as $X^{n}=\{X_{1},\dots,X_{n}\}$ and the model as `p(x|\theta)`, and its $p(X^{n})$ is this note's $\mathbb{P}(S)$; it writes the prior as `\pi(\theta)`, which this wiki reserves for the constant, so the prior here is $\varrho(\theta)$. The source's parameter dimension is `d`, which is this wiki's $p$.
- The free energy is minus the log of the evidence that the model gives the data, so minimizing it over models is model selection by marginal likelihood ([[watanabe2022recent]], Section 2). It is not a training loss: nothing in it is minimized over the parameters, which are integrated out.
- Its expansion in the sample size is [[The Bayesian free energy expands with the learning coefficient in place of half the parameter count]], and that is where it enters this wiki.
