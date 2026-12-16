---
type: assumption
aliases: [Model dominance, Ordered models]
summary: For any pair of models in the set, the probability that the less accurate one is correct while the more accurate one is wrong is at most a small constant, so the more accurate model dominates the less accurate one.
axis: data
source: "[[mania2021linear]]"
locator: "Assumption 1"
review: draft
---

Let $\mathbb{P}$ be the distribution the models are evaluated on, and let $f_i$, $f_j$ be two models of the set with accuracies $\mu_i \le \mu_j$ under $\mathbb{P}$. The **dominance probability** of $f_j$ over $f_i$ is the probability that $f_i$ is correct and $f_j$ is wrong on a draw from $\mathbb{P}$. The set of models is **ordered** when every such probability is zero, and satisfies the dominance condition with level $\zeta$ when every such probability is at most $\zeta$:

$$\mathbb{P}\bigl(\{f_i(x) = y\} \cap \{f_j(x) \neq y\}\bigr) \le \zeta \qquad \text{for all } i, j \text{ with } \mu_i \le \mu_j.$$

```quote
For any pair of models $f_{i}$ and $f_{j}$ with $\mu_{i}\leq\mu_{j}$, we have

$\displaystyle\mathbb{P}(\{f_{i}(x)=y\}\cap\{f_{j}(x)\neq y\})\leq\zeta.$
```

> [!notation]
> - $\zeta$ — the dominance level: the largest probability, over pairs of models of the set, that the less accurate one is correct while the more accurate one is wrong.
> - $\mu$ — the accuracy of a model under the distribution $\mathbb{P}$; the source writes $\mu_i$ for the accuracy of $f_i$ and $\tilde\mu_i$ for its accuracy under a second distribution.

## Remarks

- The condition is a form of model similarity: when $\zeta = 0$ the higher-accuracy model is never wrong where the lower-accuracy one is right, so the accuracies rank the models on every input. The source measures the dominance probabilities on the 66 ImageNet models of Recht et al. and finds them below $0.09$, with $76\%$ below $0.05$ (Section 3).
- The condition alone does not force the accuracies of the models to lie near a line under a second distribution: the source's Example 1 has ordered models that are not collinear when the two distributions are unconstrained, and its Example 2 has models far from collinear under a close shift when they are not ordered. It is the combination with a closeness of the two distributions that gives the trend.
- The source writes the accuracy of $f_i$ as $\mu_i$ and its accuracy under the second distribution as $\tilde\mu_i$; this note uses $\mu$ for the accuracy under $\mathbb{P}$ only.