---
type: result
summary: For every sample size and every classifier there is a distribution with zero Bayes risk on which the expected risk of that classifier is no better than random guessing.
rigor: proved
kind: theorem
provenance: published
source: "[[vonluxburg2008statistical]]"
locator: "Theorem 9"
assumes: ["[[Supervised learning problem]]"]
independent-of: [architecture, initialization, algorithm, regime]
excludes: ["[[Consistency of a learning algorithm]]"]
about: ["[[Statistical learning theory]]"]
review: draft
---

Fix a tolerance $\alpha > 0$. For every sample size $n$ and every classifier $f_n$ built on $n$ examples of a [[Supervised learning problem|supervised learning problem]], there exists a distribution $\mathcal{D}$ with [[Bayes risk|Bayes risk]] $0$ such that the expected risk of $f_n$ is larger than $\tfrac{1}{2} - \alpha$.

```quote
Fix some $\varepsilon>0$. For every $n\in\mathbb{N}$ and every classifier $f_{n}$ there exists a distribution $P$ with Bayes risk 0 such that the expected risk of $f_{n}$ is larger than $1/2-\varepsilon$.
```

> [!notation]
> - $\alpha$ — the tolerance of the guarantee: the risk of the classifier has to stay within it of random guessing.

## Proof

In the source, the theorem is stated after the finite example of Section 8, a data space of $m$ points on which the labels are split at random, without proof, and is attributed to Section 7 of Devroye, Györfi and Lugosi (1996): with the sample smaller than the data space, the points the classifier has not seen can carry any labels, and a distribution can be chosen on which they are wrong.

## Remarks

- The source writes the distribution as `P` and the classifier as $f_n$ with the sample size as a subscript; here they are $\mathcal{D}$ and $f_n$ as in the statement. The source writes the tolerance as `\varepsilon`; here it is $\alpha$.
- The theorem says what happens at every finite sample size, where the consistency results of [[Empirical risk minimization]] speak of the limit $n \to \infty$; the source contrasts the two explicitly.
- Its conclusion is that learning with guarantees requires assumptions on the distribution, just as consistency requires assumptions on the class ([[vonluxburg2008statistical]], Section 8): the two restrictions go together.
- The bound $1/2 - \alpha$ is the risk of random guessing in the binary setting of the source's surrounding example; the theorem itself names no loss function and is stated for classifiers generally.