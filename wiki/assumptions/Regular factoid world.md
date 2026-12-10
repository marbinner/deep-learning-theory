---
type: assumption
summary: After the training data are seen, all unobserved factoids are equally likely to be facts and have the same posterior mean probability.
axis: target
source: "[[kalai2024calibrated]]"
locator: "Definitions 3 and 4"
review: draft
---

Write $T$ for the training data, the $n$ documents and the factoids they carry, and let the probability and the expectation be over the world distribution given $T$. Let $\rho$ be the fact distribution of [[Semantic calibration of a language model]]. The world has **regular [[Hallucination|facts]] and regular probabilities** when, for every training sample and every pair of unobserved factoids $z, z'$,

$$\mathbb{P}\bigl[z \in F \mid T\bigr] = \mathbb{P}\bigl[z' \in F \mid T\bigr], \qquad \mathbb{E}\bigl[\rho(z) \mid T\bigr] = \mathbb{E}\bigl[\rho(z') \mid T\bigr] .$$

So after the training data are seen, no unobserved factoid is more likely than another to be a fact, and none has a larger expected probability of occurring.

```quote
Definition 3 (Regular facts) . $D_{\mathrm{world}}$ has regular facts if for all ${\bf x}_{\mathrm{train}}\in\mathrm{supp}(D_{\mathrm{train}})$: [...] Definition 4 (Regular probabilities) . $D_{\mathrm{world}}$ has regular probabilities if for all ${\bf x}_{\mathrm{train}}\in\mathrm{supp}(D_{\mathrm{train}})$: [...] Finally, we say $D_{\mathrm{world}}$ is regular if it has regular facts and regular probabilities.
```

> [!notation]
> - $T$ — the training data: the $n$ documents and the factoids they carry.

## Remarks

- The source also states a relaxed version, in which the two equalities hold only up to a constant factor, and calls the relaxed condition semi-regular; its Corollaries 2 and 3 use it. The results on this page are stated for the regular case.
- The condition rules out a world in which one unobserved factoid is far more likely than the rest, such as a world in which a particular unseen fact is far more likely to be true than its neighbours. The source's example of a world that meets the relaxed condition is a set of who-ate-what-where factoids, in which the meals of one person are mutually exclusive.
- The condition concerns the world distribution and not the learning algorithm. The probability is over the world given the training data, so it is a statement about which facts the training data leave open.
