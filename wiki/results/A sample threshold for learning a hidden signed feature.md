---
type: result
summary: For an unknown signed orthogonal feature, a correlation search attains the sample threshold for recovering more than half the predictable squared loss, with a converse for every learner.
rigor: proved
kind: theorem
assumes: ["[[One noisy signed feature from an orthogonal family]]", "[[Squared loss]]"]
independent-of: [architecture, initialization, algorithm, regime]
quantity: ["[[Fraction of predictable squared loss recovered]]"]
uses: ["[[Fraction of predictable squared loss recovered]]", "[[Largest empirical correlation over a finite feature list]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Sparse parity]]"]
review: draft
---

Under [[One noisy signed feature from an orthogonal family|one hidden signed feature]], success means [[Fraction of predictable squared loss recovered|recovering strictly more than half the available loss reduction]], $G(g)>1/2$. Use natural logarithms and put

$$D_\beta=\tfrac{1+\beta}{2}\log(1+\beta)+
\tfrac{1-\beta}{2}\log(1-\beta),\qquad n_\star=\frac{\log(2M)}{D_\beta}.$$

As $M\to\infty$, for any fixed $0<\delta<1$,

- if $n\le(1-\delta)n_\star$, the success probability of **any learner** tends to zero, even if it knows $\beta$,
- if $n\ge(1+\delta)n_\star$, the [[Largest empirical correlation over a finite feature list|largest absolute empirical correlation]] with its signed empirical coefficient succeeds with probability tending to one, without knowing $\beta$.

The noise level can vary with $M$. For weak signal, $D_\beta\sim\beta^2/2$ as $\beta\downarrow0$. The threshold describes a relative scale. It does not specify the success probability at equality.

**Finite samples.** Let $P_k$ and $Q_k$ be the probabilities of exactly $k$ successes in $n$ independent trials with probabilities $(1+\beta)/2$ and $1/2$, respectively. Put $T_k=\sum_{i=k}^n Q_i$ and $a_k=2k/n-1$. A lower bound for the empirical search is

$$\sum_{k:\,(a_k-\beta)^2<\beta^2/2}
 P_k\max\{0,1-2(M-1)T_k\}.$$

An upper bound for any learner is $\sum_k P_k u_k$, where $0\le u_k\le1$ are set from $k=n$ down to zero, each as large as possible subject to $\sum_k Q_k u_k\le1/(2M)$.

> [!notation]
> - $D_\beta$, $n_\star$, $\delta$ — mean log likelihood ratio per example, predicted sample scale and fixed relative margin.
> - $P_k$, $Q_k$, $T_k$ — planted and fair binomial probabilities and the inclusive fair upper tail.
> - $a_k$, $u_k$ — signed agreement average and fraction of the fair probability at a count included in the upper bound.

## Proof

**Why a useful prediction identifies a feature.** In the squared-mean norm on the input law, distinct candidate regression functions are at distance at least $\sqrt2\,\beta$ by orthogonality. Success places $g$ at distance strictly less than $\beta/\sqrt2$ from the true regression function. These open balls are disjoint. A predictor with many nonzero coefficients is subject to the same restriction.

**Upper bound.** Consider a reference experiment keeping the uniform hidden choice but drawing the observed labels as independent fair signs. Under this law $g$ is independent of the hidden choice. Conditional on $g$, the chance that its ball contains the correct center is at most $1/(2M)$.

Let $N$ count matches of the observed labels to the hidden signed function. The likelihood ratio of the true experiment to the reference experiment is

$$\exp(\Lambda)=(1+\beta)^{N}(1-\beta)^{n-N}.$$

The ratio is constant conditional on the count. Thus the conditional probabilities of success are identical under the two experiments given that count. Their weighted average with weights $Q_k$ is at most $1/(2M)$. To maximize the average with weights $P_k$, spend this probability budget on counts in decreasing order. Indeed $P_k/Q_k$ increases strictly with $k$, so shifting any fair mass from a lower count to an incompletely used higher count increases the objective. This proves the finite upper bound.

**Lower bound.** Conditional on the true signed choice and the entire noise sequence, the true signed score is $a_k$ when there are $k$ matches. Each wrong unsigned feature times the true feature is a fair sign by orthogonality. Across examples these products are independent. Multiplication by the fixed signs leaves each competing signed match count fair binomial. A union bound over the $2(M-1)$ signed competitors charges ties as failures. The displayed constraint on $a_k$ implies it is positive, so the opposite orientation of the true feature cannot win. On a strict win the fitted coefficient in the true orientation is $a_k$, proving the lower bound.

**Concentration on the sample scale.** Under the true law $\Lambda$ has mean $nD_\beta$ and variance

$$n\frac{1-\beta^2}{4}\log^2\left(\frac{1+\beta}{1-\beta}\right).$$

This variance is at most a constant times $nD_\beta$ uniformly in $\beta$. Indeed the ratio tends to two at zero by expanding the logarithms, tends to zero at one and is continuous in between. Also $D_\beta/\beta^2$ is bounded by continuity with finite endpoint limits.

Take $\gamma=(nD_\beta+\log(2M))/2$. Below the proposed threshold with the fixed margin, Chebyshev's inequality gives vanishing probability of $\Lambda>\gamma$. On $\Lambda\le \gamma$ the true probability of success is at most $\exp(\gamma)/(2M)$ by the reference bound, which tends to zero.

Above the threshold with the fixed margin, the probability of $\Lambda<\gamma$ tends to zero by the same variance estimate. For a count $k$ with log likelihood ratio at least $\gamma$, monotonicity of the ratio gives $T_k\le\exp(-\gamma)\sum_{i\ge k}P_i\le\exp(-\gamma)$. Thus the union bound vanishes. The probability that the fitted coefficient fails its constraint is at most $2/(n\beta^2)$ by the variance of the signed agreement average. This vanishes because $nD_\beta$ diverges and $D_\beta/\beta^2$ is bounded. ∎

> [!notation]
> - $N$, $\Lambda$, $\gamma$ — match count for the hidden sign, total log likelihood ratio and midpoint used in the proof.

## Remarks

The converse averages over a uniform hidden choice. It says nothing about an especially easy fixed target known to the learner. The upper side of the threshold is achieved by searching a supplied family, which can be expensive. The proof gives no convergence guarantee for gradient descent on freely trained hidden weights.
