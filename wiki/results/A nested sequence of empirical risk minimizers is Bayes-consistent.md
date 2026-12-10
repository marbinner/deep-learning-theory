---
type: result
summary: A sequence of empirical risk minimizers over a slowly growing sequence of classes is Bayes-consistent when the VC dimension times log n over n tends to zero and the best risk in the n-th class tends to the Bayes risk.
rigor: proved
kind: theorem
provenance: published
source: "[[vonluxburg2008statistical]]"
locator: "Theorem 8"
assumes: ["[[Supervised learning problem]]", "[[Hypothesis class]]", "[[Loss function]]", "[[Empirical risk minimization]]", "[[Sample size tending to infinity]]"]
independent-of: [initialization]
shows: ["[[Consistency of a learning algorithm]]"]
about: ["[[Statistical learning theory]]"]
review: draft
---

Let $\mathcal{F}_1, \mathcal{F}_2, \dots$ be a sequence of [[Hypothesis class|hypothesis classes]] on the input space of a [[Supervised learning problem|supervised learning problem]], and let $f_n$ be a minimizer of the [[Empirical risk|empirical risk]] over $\mathcal{F}_n$, returned by [[Empirical risk minimization]] on the sample of $n$ examples; the source's standard construction makes the sequence increasing, $\mathcal{F}_1 \subset \mathcal{F}_2 \subset \dots$ (Section 7.1), though the theorem does not require it. Suppose that for every distribution $\mathcal{D}$:

1. the [[VC dimension (definition)|VC dimensions]] of the classes satisfy $\operatorname{VCdim}(\mathcal{F}_n) \log n / n \to 0$ as $n \to \infty$ ([[Sample size tending to infinity]]), and
2. $\inf_{f \in \mathcal{F}_n} R(f)$ converges to the [[Bayes risk|Bayes risk]].

Then for every $\varepsilon > 0$, the probability that $R(f_n)$ exceeds the [[Bayes risk]] by more than $\varepsilon$ tends to zero as $n \to \infty$: the sequence of classifiers is Bayes-consistent.

> [!notation]
> - $\varepsilon$ — the accuracy of consistency: the risk of the returned function has to come within it of the best risk in the class, with probability tending to one.
```quote
An example how those two points can be stated in a formal way is the following theorem, adapted from Theorem 18.1 of Devroye et al. (1996): [...] Let $\mathcal{F}_{1},\mathcal{F}_{2},...$ be a sequence of function spaces, and consider the classifiers [...] Assume that for any distribution $P$ the following two conditions are satisfied: [...] The VC-dimensions of the spaces $\mathcal{F}_{n}$ satisfy $VC(\mathcal{F}_{n})\cdot\log n/n\to 0$ as $n\to\infty$. [...] Then, the sequence of classifiers $f_{n}$ is Bayes-consistent.
```

## Proof

In the source, Theorem 8 is stated without proof and is adapted from Theorem 18.1 of Devroye, Györfi and Lugosi (1996). The two conditions act on the two terms of the decomposition of the excess risk over the Bayes risk into the estimation error $R(f_n) - \inf_{f \in \mathcal{F}_n} R(f)$ and the approximation error $\inf_{f \in \mathcal{F}_n} R(f) - \text{Bayes risk}$ of Section 2.4: the first condition controls the estimation error through the uniform convergence bound of Section 5.5, and the second is the approximation error.

## Remarks

- The source writes the VC dimension as `VC` and the risk of the Bayes classifier with a subscript; here they are $\operatorname{VCdim}$ and the [[Bayes risk]], and the accuracy is written $\varepsilon$ as in the source.
- The source states Theorem 8 for a sequence of function spaces without requiring them nested; the nesting is the "standard construction" of the surrounding Section 7.1, where the spaces are chosen increasing, and the source notes that the second condition "can only be achieved for an increasing sequence of function classes". The statement above keeps that setting but marks the nesting as coming from the construction, not from the theorem's hypotheses.
- The theorem does not say how to choose the sequence of classes: the second condition has to be checked against the distribution, and the source notes in Section 7.4 that the rate at which the approximation error falls can be arbitrarily slow without further assumptions on it.
- This is the place where the framework's worst-case bounds meet the distribution: the estimation error is controlled for every distribution at once, but the approximation error is a property of the target.
