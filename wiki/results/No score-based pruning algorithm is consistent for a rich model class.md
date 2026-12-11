---
type: result
summary: For binary classification with a rich model class and a proper loss, every score-based pruning algorithm has hyper-parameters at which the loss on its coreset does not converge to the risk on the data.
rigor: proved
kind: theorem
provenance: published
source: "[[ayed2023data]]"
locator: "Theorem 1"
assumes: ["[[Binary classification with a continuous input distribution]]", "[[A model class with the universal approximation property]]", "[[A loss that is non-negative and vanishes only at the true label]]", "[[Sample size tending to infinity]]"]
independent-of: ["algorithm", "initialization"]
excludes: ["[[Consistency of a pruning algorithm]]"]
review: draft
---

Let the task be [[Binary classification with a continuous input distribution|binary classification with a continuous input distribution]], let the model class have the [[A model class with the universal approximation property|universal approximation property]], and let the loss be [[A loss that is non-negative and vanishes only at the true label|non-negative and zero only at the true label]]. Then every [[Score-based pruning algorithm]] with an adapted score function has a hyper-parameter setting at which it is not [[Consistency of a pruning algorithm|consistent]]: as the number of examples grows, the average loss on its coreset does not converge to the risk of the model on the full data distribution.

```quote
Consider any generating process for binary classification $\mu\in\mathcal{P}_{B}$. Let $\mathcal{A}$ be any SBPA algorithm with an adapted score function. If $\cup_{\theta}\mathcal{M}_{\theta}$ has the universal approximation property and the loss satisfies assumption (i), then there exist hyper-parameters $\theta\in\Theta$ for which the algorithm is not consistent.
```

## Proof

The source proves it in Appendix A.3 for the binary classification setting of Section 3.3. It starts from a point $x_0$ at which both labels occur and at which the score separates them, and from a compression level $r_0$ at which a small ball around $x_0$ with one label is kept while a small ball with the other is not. The universal approximation property then gives a model whose loss is close to that of a continuous function that takes one label near $x_0$ and the other label far from it. The proof shows by contradiction that the average loss of this model on the coreset differs from its loss on the full distribution, so the algorithm cannot be consistent.

## Remarks

- The theorem is asymptotic in the number of examples, with the model class fixed. The source says the limitation could require very large models, and that it proves a general statement of that kind rather than a finite-size bound.
- The conclusion is that the algorithm is not consistent, which is weaker than being worse than random pruning: a non-consistent algorithm may still give a small excess error at a finite sample size or for a particular model class.
- The result is about the loss on the coreset at every parameter, so it holds however the parameters are found. That is why the statement does not depend on the training algorithm or the initialization.
- The source also proves that a score-based algorithm with an adapted score that depends on the labels is not valid, that is, its excess error does not vanish, below some compression level when the model class is rich and the loss has a unique increasing minimizer (Theorem 2), and that at any hyper-parameter at which two examples have disjoint sets of loss minimizers, there is a data distribution on which the algorithm is not valid (Theorem 3).
