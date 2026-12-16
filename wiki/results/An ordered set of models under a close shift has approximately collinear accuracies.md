---
type: result
summary: When a set of models is ordered on the original distribution and the two distributions are close on the correctness events of model triples, the accuracies under the shifted distribution lie near a line, so they are approximately collinear.
rigor: proved
kind: proposition
provenance: published
source: "[[mania2021linear]]"
locator: "Proposition 1 and Corollary 1"
assumes: ["[[Ordered models with small dominance probability]]"]
independent-of: [initialization, objective, architecture]
shows: ["[[Accuracy on the line]]"]
about: ["[[Distribution shift]]"]
supports: ["[[Conjecture 1 of Miller et al - ERM models have the approximate correlation property on common shifts]]"]
models: []
architectures: []
review: draft
---

Let $\mathbb{P}$ and $\mathbb{Q}$ be the original and shifted distributions and let $f_1, \dots, f_h$ be a set of models that is [[Ordered models with small dominance probability|ordered]] on $\mathbb{P}$, with accuracies $\mu_i = \mathbb{E}_{\mathbb{P}}[\mathbf{1}(f_i(x) = y)]$ and $\tilde\mu_i = \mathbb{E}_{\mathbb{Q}}[\mathbf{1}(f_i(x) = y)]$. Suppose $\mathbb{P}$ and $\mathbb{Q}$ are $(\varepsilon_1, \varepsilon_2, \kappa_1, \kappa_2)$-close, meaning that for every triple of distinct models and every pattern of correctness other than all-correct and all-wrong, the probability under $\mathbb{Q}$ of the event is within $\kappa_1$ below and $\kappa_2$ above a multiplicative factor of its probability under $\mathbb{P}$, with factors $1 - \varepsilon_1$ and $1 + \varepsilon_2$. Then for any three models with $\mu_i \le \mu_j \le \mu_k$, the residual $r$ of the middle point from the line through the other two satisfies

$$r \le \frac{\varepsilon_1 + \varepsilon_2}{2}\,\frac{2(\mu_k - \mu_j)(\mu_j - \mu_i)}{\mu_k - \mu_i} + \max\{\kappa_1, \kappa_2\} + \left(1 + \frac{\max\{\mu_k - \mu_j,\, \mu_j - \mu_i\}}{\mu_k - \mu_i}\right)\kappa_2,$$

and there is a line whose residuals to all three points are $r/2$. Over the whole set, Corollary 1 gives a single line whose residual from every point is at most $\frac{25}{64}(\mu_h - \mu_1)\frac{\varepsilon_1 + \varepsilon_2}{2} + 3\max\{\kappa_1, \kappa_2\}$.

```quote
Let $f_{1}$, $f_{2}$, …, $f_{h}$ be an ordered set of models and $\mathbb{P}$, $\mathbb{Q}$ two distributions that are $(\delta_{1},\delta_{2},\nu_{1},\nu_{2})$ close. Then, for any three models $f_{i}$, $f_{j}$, $f_{k}$ with $\mu_{i}\leq\mu_{j}\leq\mu_{k}$, if $\ell$ is the line defined by the points $(\mu_{i},\tilde{\mu}_{i})$ and $(\mu_{k},\tilde{\mu}_{k})$ and $r$ is the residual $|\ell(\mu_{j})-\tilde{\mu}_{j}|$, we have [...]

Let $f_{1}$, $f_{2}$, …, $f_{h}$ be an ordered set of models and $\mathbb{P}$, $\mathbb{Q}$ be two distributions that are $(\delta_{1},\delta_{2},\nu_{1},\nu_{2})$-close. Then, there exists a line such that the residual from any point $(\mu_{i},\tilde{\mu}_{i})$ to it is at most [...].
```

> [!notation]
> - $\mathbb{Q}$ — the shifted distribution; $\mathbb{P}$ is the original one.
> - $h$ — the number of models in the set.
> - $\mu, \tilde\mu$ — the accuracy of a model under $\mathbb{P}$ and under $\mathbb{Q}$; the source writes $\mu_i$, $\tilde\mu_i$ for the two accuracies of $f_i$.
> - $\varepsilon$ — the relative deviations $\varepsilon_1, \varepsilon_2$ of the closeness of $\mathbb{P}$ and $\mathbb{Q}$; the source writes them $\delta_1, \delta_2$.
> - $\kappa$ — the absolute deviations $\kappa_1, \kappa_2$ of the closeness of $\mathbb{P}$ and $\mathbb{Q}$; the source writes them $\nu_1, \nu_2$.
> - $\delta$ — the source's relative deviations $\delta_1, \delta_2$ of the closeness, which this note writes $\varepsilon_1, \varepsilon_2$.
> - $\nu$ — the source's absolute deviations $\nu_1, \nu_2$ of the closeness, which this note writes $\kappa_1, \kappa_2$.
> - $r$ — the vertical residual of an accuracy point from the line through two others.
> - $q$ — the correctness probabilities of a triple of models under $\mathbb{Q}$, as $p_{123}, p_{23}, p_3, p_1, p_{12}, p_2, p_{13}$ name them under $\mathbb{P}$: $q_{123}$ is the probability that models $1$, $2$, $3$ are all correct, $q_{23}$ that $f_2$ and $f_3$ are correct while $f_1$ is wrong, and so on; the source writes them ${q}_{1}$, ${q}_{12}$, ${q}_{13}$, ${q}_{2}$, ${q}_{23}$, ${q}_{3}$ and ${q}_{123}$.

## Proof

The source proves Proposition 1 in its Section 5.1 by writing the residual of the middle model from the line through the other two in terms of the eight correctness probabilities of the triple under $\mathbb{P}$ and $\mathbb{Q}$, where the ordering makes $p_1$, $p_{12}$, $p_{13}$ and $p_2$ zero, and applying the closeness bounds to the six $q$-probabilities the residual is written in, $q_1$, $q_{12}$, $q_{13}$, $q_2$, $q_{23}$ and $q_3$; Corollary 1 is proved in Appendix B by applying the three-model bound to overlapping triples.

## Remarks

- This is a sufficient condition for the linear trend, not a proof that empirical risk minimizers satisfy the [[Correlation property]]: it says when a given set of models lies near a line, under a model-dominance assumption that [[mania2021linear]] measures on ImageNet but does not prove, and a closeness of the two distributions that is itself measured empirically. On the 66 ImageNet models of Recht et al. the dominance probabilities are below $0.09$ and $76\%$ below $0.05$, and an empirical evaluation of the source suggests that ImageNet and ImageNetV2 are $(0.31, 0.38, 0.005, 0.008)$-close — ImageNet → ImageNetV2 being one of the shifts the [[Conjecture 1 of Miller et al - ERM models have the approximate correlation property on common shifts|conjecture]] names, on this reading: the source makes no statement about the conjecture.
- The bound is on the residual of the accuracy pairs from a line in the raw accuracy domain; the source discusses probit scaling in its Section 5.3 but does not prove the probit trend that the conjecture states.
- The source's Examples 1 and 2 show that neither condition alone suffices: ordered models need not be collinear under an unconstrained shift, and models that are not ordered need not be collinear under a close shift.