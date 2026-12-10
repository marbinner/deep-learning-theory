---
type: assumption
aliases: [Realizable target distribution, Truth realizable by the model]
summary: The true distribution of the data is one of the distributions that the model can produce, so that the set of parameters at which the divergence from the truth vanishes is not empty.
axis: target
source: "[[watanabe2022recent]]"
locator: "Section 3"
review: draft
---

The true distribution $\mathcal{D}$ of the data is **realizable** by the model: there is a parameter $\theta^\star$ at which the model's conditional density of the label given the input is the true one, so that the set of parameters at which the model reproduces the truth is not empty. The divergence from the truth then vanishes at those parameters and is positive at every other one.

```quote
If there exists $\theta_{0}\in\Theta_{0}$ such that
$q(x)=p(x|\theta_{0})$, then $q(x)$ is said to be realizable by $p(x|\theta)$,
or if otherwise it is said unrealizable.
```

> [!notation]
> - $\theta^\star$ — a parameter at which the model reproduces the true distribution.

## Remarks

- The source writes the parameter space as `\Theta`, the parameter as `\theta_{0}` and the true density as `q(x)`; here the parameter is $\theta^\star$ and the truth is $\mathcal{D}$. The source's $x$ is the whole observation, which in a regression model is an input and a label.
- The condition is on the target and not on the data: it says that the model class contains the true conditional distribution of the label, and says nothing about the distribution of the inputs.
- Realisability is what makes the divergence from the truth vanish at a parameter, which is the case in which the source states the theory. The source's results are derived under the weaker condition that the divergence has a relatively finite variance, which holds when the truth is regular or realizable; where the truth is neither realizable nor regular, so that the condition can fail, it reports that the free energy behaves differently and refers to other work ([[watanabe2022recent]], Section 4.2).
- The bound that the learning coefficient is at most half the parameter count in a strictly singular model is stated under realisability ([[murfet2023deep]], Section 3), and the coefficient itself is defined in [[Learning coefficient (definition)]].
