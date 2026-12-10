---
type: definition
kind: procedure
summary: A learning algorithm that memorizes the observed factoids and generates observed and unobserved factoids at rates set by the monofact estimate.
axis: algorithm
source: "[[kalai2024calibrated]]"
locator: "Section 7"
review: draft
---

Given $n$ training documents, let $V$ be the set of factoids they carry, including the empty factoid, and $U = \mathcal{Z} \setminus V$ the rest. Compute the [[Monofact estimate|monofact estimate]] $\widehat{\mathrm{MF}}$ of the training data. The **monofact sampler** generates a factoid from the generated fact distribution $q$ of [[Semantic calibration of a language model]], which gives every unobserved factoid the probability $\widehat{\mathrm{MF}}/|U|$ and every observed factoid the probability $(1-\widehat{\mathrm{MF}})/|V|$:

$$q(z) := \begin{cases} \widehat{\mathrm{MF}}/|U| & \text{if } z \in U, \\ (1-\widehat{\mathrm{MF}})/|V| & \text{if } z \in V, \end{cases}$$

and then emits a document that carries that factoid, fixed once for each factoid.

```quote
The algorithm memorizes the facts in the training data and generates random facts from the training data and random unseen factoids uniformly at random, but at different rates. [...] Let $O,U=Y\setminus O$ be the sets of observed and unobserved factoids in the training data, respectively, as defined in Eq. 4 and compute $\widehat{MF}$, the fraction of factoids that appear exactly once in the training data, as defined in Eq. 5. [...] For each factoid $y\in Y$, select a corresponding document $d(y)\in X$ such that $f(d(y))=y$.
```

> [!notation]
> - $V$ — the observed factoids: the factoids that the training data contain, with the empty factoid.
> - $U$ — the unobserved factoids: the factoids that the training data do not contain.

## Remarks

- The sampler is a construction for the upper bound and not a language model that anyone would train. The source says that it is neither efficient nor a good language model, and that it suffices to show that no better lower bound than the monofact estimate is possible in general.
- Its fact distribution depends on the training data only through the sets of observed and unobserved factoids and the monofact estimate. It gives no probability to the possibility that an unobserved factoid is a fact or a hallucination; it generates both at the same rate.
