---
type: result
summary: For binary classification, empirical risk minimization over a class is consistent if and only if the class has finite VC dimension.
rigor: proved
kind: theorem
provenance: published
source: "[[vonluxburg2008statistical]]"
locator: "Theorem 6"
assumes: ["[[Training set drawn independently from the data distribution]]", "[[Binary classification task]]", "[[Bounded loss on one example]]", "[[Empirical risk minimization]]", "[[Sample size tending to infinity]]"]
independent-of: [architecture, initialization]
shows: ["[[Consistency of a learning algorithm]]"]
review: draft
---

Let the training sample of $n$ examples be drawn independently from a distribution $\mathcal{D}$ ([[Training set drawn independently from the data distribution]]), let the task be [[binary classification task|binary classification]] with the 0--1 loss ([[Bounded loss on one example]], with $C = 1$), and let $\mathcal{F}$ be a class of binary functions. Then [[Empirical risk minimization]] over $\mathcal{F}$ is [[Consistency of a learning algorithm|consistent]] with respect to $\mathcal{F}$ and every distribution $\mathcal{D}$ if and only if $\operatorname{VCdim}(\mathcal{F})$ is finite.

```quote
Empirical risk minimization is consistent with respect to $\mathcal{F}$ if
and only if
$\text{VC}(\mathcal{F})$ is finite.
```

## Proof

In the source, Theorem 6 follows from the uniform convergence bound of Section 5.4 and the lemma of Vapnik, Chervonenkis, Sauer and Shelah in Section 5.6. The source states the necessity of uniform convergence as Theorem 3 and does not prove it, referring to Vapnik and Chervonenkis (1971), Mendelson (2003) and Devroye et al. (1996).

## Remarks

- The source states Theorem 6, as it states Theorem 3, without naming a distribution. The equivalence holds when consistency is asked for every distribution of the data: for one fixed distribution finite VC dimension is sufficient but not necessary, since for a distribution concentrated on a single point empirical risk minimization is consistent over any class.
- The source writes the VC dimension as `\text{VC}(\mathcal{F})`; here it is $\operatorname{VCdim}(\mathcal{F})$.
- The equivalence is stated for a fixed distribution. The condition on the class does not mention the distribution, so the answer is the same for every distribution from which the sample may be drawn.
- The theorem is about the risk of the returned function, not about its empirical risk: consistency says that the risk approaches the best risk in the class, and the empirical risk converges to it as a by-product.
- The class is the subject of the theorem, and the equivalence holds whatever the class is; the conclusion depends on the class only through whether its VC dimension is finite. That is why the class is not a condition here, unlike in the lemma that bounds its shattering coefficient.
