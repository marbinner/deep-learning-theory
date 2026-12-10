---
type: result
summary: As the width of a deep linear Bayesian network grows at a fixed sample, the posterior measure over the random kernel obeys the prior's large-deviation principle, with a rate that does not depend on the labels.
rigor: proved
kind: proposition
provenance: published
source: "[[bassetti2025feature]]"
locator: "Proposition 8"
assumes: ["[[Deep linear network (definition)]]", "[[Gaussian prior on the weights]]", "[[Gaussian likelihood with an inverse temperature]]", "[[Width to infinity with the sample size fixed]]"]
independent-of: ["data", "target", "algorithm"]
about: ["[[Bayesian feature learning at finite width]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Take a [[Deep linear network (definition)|deep linear network]] with $L-1$ hidden layers of a common width $m$ and one output, [[Gaussian prior on the weights|independent Gaussian weights]] of variance one, and the [[Gaussian likelihood with an inverse temperature|Gaussian likelihood]] at inverse temperature $\beta$. Let the width go to infinity with the sample size and the depth fixed, as in [[width to infinity with the sample size fixed]].

Then the measure over the random scales $Q_1, \dots, Q_{L-1}$ of the kernel, and the posterior measure over them that Proposition 6 of the source gives, both satisfy a large-deviation principle with the same rate function

$$I(Q_1, \dots, Q_{L-1}) = \frac{1}{2}\sum_{l=1}^{L-1}\bigl(Q_l - \log Q_l\bigr) - \frac{L-1}{2},$$

which does not depend on the labels $y$ or on the inverse temperature $\beta$. In this limit the random scales $Q_l$ concentrate at the identity, so the kernel tends to the fixed Gaussian process kernel, the input Gram matrix with unit prior variance, which is the same for every draw of the posterior.

> [!notation]
> - $Q_l$ — the random scale of the kernel contributed by layer $l$, the average of $m_l$ squared standard normal variables.

```quote
The sequence of measures $\mathcal{Q}_{L,N}$,
satisfies an LDP
on $({\mathcal{S}^{+}_{D}})^{L}$ as $N\to+\infty$ ($L$ fixed)
with rate function

$$I(Q_{1},\dots,Q_{L}):=\frac{1}{2}\sum_{\ell=1}^{L}\Big(\tr(Q_{\ell})-\log(\det(Q_{\ell})\Big)-\frac{DL}{2}.$$

Moreover, the sequence of measures $\mathcal{Q}_{L,N}(dQ_{1}\dots dQ_{L}|\mathbf{y}_{1:P},\beta)$
defined in Proposition 6,
satisfies an LDP with the same rate function,
independently from $\beta$ and $\mathbf{y}_{1:P}$.
```

## Proof

In the source, Proposition 8, by a large-deviation principle for the Wishart matrices that appear in Proposition 1, and Varadhan's lemma for the reweighted measure; the rate function does not depend on the data because the reweighting term is of lower order in the width.

## Remarks

- The source states the result for $c$ outputs, where $Q_l$ are $c \times c$ matrices and the rate function is $\frac{1}{2}\sum_l(\operatorname{tr} Q_l - \log\det Q_l) - cL/2$; this note writes the one-output case, where $Q_l$ are scalars and the trace and determinant are the number and its logarithm.
- The result is the complement of the finite-width statements: it says that the data-dependence of the posterior kernel, and hence the feature learning that the other results describe, disappears as the width grows at a fixed sample. The source recovers in this way the Gaussian process limit.
- The source writes the width as `N`, the sample size as `P`, the output dimension as `D`, and its `L` is the number of hidden layers, which is the wiki's $L-1$.