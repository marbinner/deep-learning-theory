---
type: result
summary: For a class whose losses on one example lie in [0,1], the expected generalization gap of the empirical risk minimizer is at most twice the Rademacher complexity of the loss class, plus a term that vanishes as the sample grows.
rigor: proved
kind: theorem
provenance: published
source: "[[chen2020group]]"
locator: "Theorem 4"
assumes: ["[[Bounded loss on one example]]", "[[Exact invariance in distribution]]", "[[Exact minimizer of the training objective]]"]
independent-of: [target, architecture, initialization, regime]
quantity: ["[[Rademacher complexity (definition)]]"]
about: ["[[Rademacher complexity]]"]
review: draft
---

Let the loss $L(\theta, x)$ of one example take values in $[0, 1]$ for every parameter $\theta \in \Theta$, and let $\hat\theta_n$ minimize the empirical risk over $\Theta$ on a sample $X_1, \ldots, X_n$ drawn independently from the data distribution. Then with probability at least $1 - \delta$ over the draw of the sample, the expected generalization gap of the empirical risk minimizer is bounded by the classical Rademacher bound,

$$\mathbb{E} L(\hat\theta_n, X) - \mathbb{E} L(\theta_0, X) \le 2\,\operatorname{Rad}_n(L \circ \mathcal{P}) + \sqrt{\frac{2 \log 2/\delta}{n}} ,$$

where $\theta_0$ is the parameter the loss is compared with and $\operatorname{Rad}_n$ is the [[Rademacher complexity (definition)|Rademacher complexity]] of the loss class.

```quote
Assume the loss $L(\cdot,\cdot)\in[0,1]$ and assume exact invariance holds. Then with probability at least $1-\delta$ over the draw of $X_{1},...,X_{n}$, we have [...] $\leq 2\mathcal{R}_{n}(L\circ\Theta)+\sqrt{\frac{2\log 2/\delta}{n}}\textnormal{ \,\,\,\,\,\, (Classical Rademacher bound)}$ [...] where the expectation is taken over both $\{\varepsilon_{i}\}_{1}^{n}$ and $\{X_{i}\}_{1}^{n}$.
```

> [!notation]
> - $\theta_0$ — the parameter the loss of the minimizer is compared with; the source writes it `$\theta_0$`.
> - $\hat\theta_n$ — the empirical risk minimizer over $\mathcal{P}$ on $n$ examples; the source writes it `$\widehat{\theta}_{n}$`.
> - $\delta$ — the probability with which the bound may fail.

## Proof

The source proves Theorem 4 as a special case of its Theorem 18, in Appendix B.3, by the standard decomposition of the generalization error into a concentration term and a Rademacher complexity term.

## Remarks

- The bound holds for every empirical risk minimizer of a loss class whose losses lie in $[0,1]$ and whose data are exactly invariant in distribution; the statement names no training algorithm, so it records the algorithm as a gap rather than a condition: the bound is about the minimizer, not about the iterates of an optimizer.
- The source states the bound for the generalization gap of the empirical risk minimizer of the loss $L$, not for the classification error; the classification error of the network is bounded through a margin, as [[A spectral-norm bound controls the margin error of a network]] does.
- The source states the bound for a parameter space and a loss, not for one architecture; it names no model system, so the note records no architecture for it.
- The same theorem bounds the gap of the orbit-averaged (augmented) empirical risk minimizer by twice the Rademacher complexity of the averaged loss class, and the source shows that averaging the loss over a group action decreases the Rademacher complexity. See [[Approximate invariance trades a Wasserstein bias for variance reduction]] for the approximate-invariance version.
- The theorem is stated with $\mathbb{E} L(\hat\theta_n, X)$ on the left and $2 \log 2/\delta$ inside the square root; the more common form of the classical bound bounds the uniform deviation $\sup_\theta |\hat R(\theta) - R(\theta)|$ by $2 \operatorname{Rad}_n + \sqrt{\log(2/\delta)/2n}$, as the source's own proof of Theorem 4 goes through ([[chen2020group]], Appendix B.3); [[dziugaite2017computing]]'s Theorem D.1 bounds the true error of a classifier by its $L$-truncated empirical risk plus $2L$ times the Rademacher complexity of the class plus the same confidence term, uniformly over the class.