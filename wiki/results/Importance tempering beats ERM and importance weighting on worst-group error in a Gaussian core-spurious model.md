---
type: result
summary: "On a Gaussian core-spurious-noise model, a suitable minority inverse temperature makes the minimum-norm classifier use the core feature, and it beats random where ERM and importance weighting fail."
rigor: proved
kind: theorem
provenance: published
source: "[[lu2022importance]]"
locator: "Theorem 4 and Theorem 5"
assumes: ["[[Importance tempering]]", "[[Groups given by label and spurious attribute]]"]
independent-of: [architecture, initialization, regime]
models: []
architectures: []
shows: []
quantity: []
review: draft
---

Let the features of a data point be $\mathrm{v} = [\mathrm{v}_{\mathrm{c}}, \mathrm{v}_{\mathrm{s}}, \mathrm{v}_{\mathrm{n}}]$: a core feature $\mathrm{v}_{\mathrm{c}}$ drawn from $\mathcal{N}(\mathrm{m}_{\mathrm{c}} y, (\mathrm{m}_{\mathrm{c}} \mathrm{s}_{\mathrm{c}})^2)$, a spurious feature $\mathrm{v}_{\mathrm{s}}$ from $\mathcal{N}(\mathrm{m}_{\mathrm{s}} a, (\mathrm{m}_{\mathrm{s}} \mathrm{s}_{\mathrm{s}})^2)$ tied to the spurious attribute $a$, and $N$ noise features $\mathrm{v}_{\mathrm{n}} \sim \mathcal{N}(0, \tfrac{\mathrm{s}_n^2}{N} I_N)$ through which the model can memorize; let the labels and attributes be $\pm 1$, and let the interpolating family (the source's `\mathcal{F}_{\text{interpolate}}`) be the classifiers that separate the majority points at margin $1$ and the minority points at margin $\mu$ (the source's Equation 9). If the noise is not too large, so memorizing is expensive, and the core feature is informative enough, then there is a choice of the minority inverse temperature $\mu$ and a classifier with zero weight on the spurious feature whose norm is no larger than that of every classifier with zero weight on the core feature (Theorem 4): the minimum-norm solution uses the core feature. And on the earlier example of the source's reference [2], where ERM and importance weighting have worst-group error larger than $2/3$, there is a $\mu$ for which importance tempering achieves strictly better than random worst-group error, below $1/2$ (Theorem 5, formalized as its Theorem 10 for margins $\mu$ in an explicit range) ([[lu2022importance]], Section 4.2).

```quote
Suppose that $\sigma_{n}$ is not too large (so memorizing points is expensive) and $\sigma_{c}$ is also not too large (so that the core feature is reasonably informative). Then there exists a selection of inverse temperature $\lambda$ for the minority group and an estimator $w^{\mathrm{use-core}}=[w_{c}^{c},w_{s}^{c},w_{n}^{c}]\in\mathcal{F}_{\text{interpolate}}$ with $w^{\mathrm{use-core}}_{s}=0$ such that for $\forall w^{\mathrm{use-spu}}=[w_{c}^{s},w_{s}^{s},w_{n}^{s}]\in\mathcal{F}_{\text{interpolate}}$ with $w^{\mathrm{use-spu}}_{c}=0$ we have $\|w^{\mathrm{use-core}}\|\leq\|w^{\mathrm{use-spu}}\|$. [...] Using IT, the inverse temperature $\lambda$ can be selected so that the resulting classifier achieves strictly better than random (i.e., less than error $1/2$) worst-group performance on [2]'s example, while ERM and importance weighting cannot.
```

> [!notation]
> - $\mathrm{v}$ — the feature vector of a data point of the source's model, indexed by the feature: $\mathrm{v}_{\mathrm{c}}$, $\mathrm{v}_{\mathrm{s}}$, $\mathrm{v}_{\mathrm{n}}$ its core, spurious and noise parts; the source writes the vector `x`, and the wiki reserves $x$ for its own inputs; upright because a bare `v` names other quantities elsewhere.
> - $\mathrm{m}$ — the scale of a feature, indexed by the feature: $\mathrm{m}_{\mathrm{c}}$ and $\mathrm{m}_{\mathrm{s}}$ the scales of the core and of the spurious feature.
> - $\mathrm{s}$ — the noise level of a feature, indexed by the feature: $\mathrm{s}_{\mathrm{c}}$, $\mathrm{s}_{\mathrm{s}}$, $\mathrm{s}_{\mathrm{n}}$ the noise levels of the core, spurious and noise features.
> - $\mu$ — the inverse temperature (margin) of the minority group; the source writes it `\lambda`, which the wiki reserves for a penalty strength, and it is the margin $1/\vartheta$ that tempering enforces, as in [[Importance tempering assigns each group its own margin in the minimum-norm problem]].
> - $\rho$ — the fraction of majority-group points in the example of Theorem 5; the source writes it `p`, which the wiki reserves for the number of parameters.

## Remarks

- The two theorems are about the minimum-norm separator of the Gaussian model, not about trained networks: the argument compares the expected squared norm of the minimum-norm classifier under each choice of feature, and the source proves Theorem 5 by concentration of $\lVert w \rVert^2 / n$ around its expectation (Appendix D.2).
- The temperature is not given by a formula: the source's Remark 5 says the optimal $\mu$ grows when the spurious feature carries more information or the spurious task is easier, and its experiments conclude that the temperature "should be tuned manually, rather than simply setting it to only depend on the imbalance ratio" (Section 4.2) — in tension with the clean square-root-of-group-size rule of [[Importance tempering with square-root-of-group-size temperatures minimizes the worst-group bound]], which is stated for label shift.
- The model is a parameterized generalization of the example of the source's reference [2], the synthetic core–spurious dataset that [[labonte2026sgd]] analyze with SGD on a two-layer network; the XOR results of that paper and this one are two analyses of the same phenomenon at different levels of abstraction.