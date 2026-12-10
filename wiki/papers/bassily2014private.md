---
type: paper
title: "Differentially Private Empirical Risk Minimization: Efficient Algorithms and Tight Error Bounds"
authors: [Raef Bassily, Adam Smith, Abhradeep Thakurta]
year: 2014
venue: "2014 IEEE 55th Annual Symposium on Foundations of Computer Science (FOCS 2014), pp. 464-473"
arxiv: "1405.7085"
summary: Gives differentially private algorithms for convex empirical risk minimization whose excess risk matches lower bounds, which show that privacy costs an excess risk that grows with the dimension and falls only with the privacy budget.
review: draft
---

## What it shows

- Section 1: the setting is empirical risk minimization over a convex set $\mathcal{C} \subset \mathbb{R}^p$, with a loss that is convex and Lipschitz in the parameters for every example; the performance measure is the expected excess empirical risk over the minimizer.
- Section 2, Theorem 2.4: for $(\varepsilon,\delta)$-differential privacy and a Lipschitz convex loss, a noisy variant of gradient descent reaches excess risk $\tilde{O}(\sqrt{p}/\varepsilon)$, which matches the lower bound up to logarithmic factors.
- Section 3, Theorem 3.1 and Theorem 3.2: for $(\varepsilon,0)$-differential privacy, the exponential mechanism and an efficient version of it reach excess risk $\tilde{O}(p/\varepsilon)$ for Lipschitz convex losses.
- Section 4, Theorem 4.3: for a $\Delta$-strongly convex loss, a localization argument gives excess risk $\tilde{O}(p^2/(\Delta \varepsilon^2 n))$ for $(\varepsilon,0)$-privacy; Section 2, Theorem 2.4(2) gives $\tilde{O}(p/(\Delta n \varepsilon^2))$ for $(\varepsilon,\delta)$-privacy.
- Section 5.1, Theorem 5.2: for every $\varepsilon$-differentially private algorithm there is a dataset on which the excess empirical risk is $\Omega(\min(n, p/\varepsilon))$.
- Section 5.1, Theorem 5.3: for every $(\varepsilon,\delta)$-differentially private algorithm with $\delta = o(1/n)$ there is a dataset on which the excess empirical risk is $\Omega(\min(n, \sqrt{p}/\varepsilon))$, so the upper bound above is tight.
- Section 5.2, Theorem 5.4 and Theorem 5.5: the corresponding lower bounds for strongly convex losses are $\Omega(\min(n, p^2/(\varepsilon^2 n)))$ and $\Omega(\min(n, p/(\varepsilon^2 n)))$.

> [!notation]
> - $\mathcal{C}$ — the convex set over which the parameters are optimized.
> - $\varepsilon$ — the privacy parameter: the bound on the multiplicative change in the probability of an output.
> - $\delta$ — the failure probability: the additive amount by which the multiplicative guarantee may be violated.
> - $\Delta$ — the strong convexity parameter of the loss.

## Limits

- The lower bounds are for the excess empirical risk on a worst-case dataset, not for the generalization error on a data distribution; the paper's Appendix F derives generalization bounds separately and reports a gap between its upper and lower bounds there.
- The bounds are asymptotic and ignore constant factors and, in the upper bounds, logarithmic factors.
- The lower bounds are proved for linear losses on the hypercube (and quadratic losses for the strongly convex case), so they do not by themselves say how much accuracy a particular network loses under privacy.
