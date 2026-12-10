---
type: result
summary: "On the hidden manifold dataset, the generalisation error of a ridge-regularised linear model peaks where the training loss reaches zero: at one feature per sample for the square loss, and at linear separability for the logistic loss."
rigor: heuristic
provenance: published
source: "[[gerace2021generalisation]]"
locator: "Section 3.1, Figures 2-4"
assumes: ["[[Hidden manifold model (definition)]]", "[[Inputs on a folded low-dimensional manifold]]", "[[Ridge penalty on the weights]]", "[[Squared loss]]"]
shows: ["[[Double descent]]"]
models: ["[[Hidden manifold model]]"]
architectures: []
review: draft
---

Fit, by the ridge-regularised exact minimiser of a loss with a positive penalty $\lambda > 0$, a generalised linear predictor to the [[Hidden manifold model (definition)|hidden manifold dataset]], with a feature matrix $F$ satisfying the balance condition of [[gerace2021generalisation]], Eq. (1.7), and let the sizes grow with the ratios fixed as in [[The generalisation error of a ridge-regularised linear model on the hidden manifold dataset has a replica formula|the replica formula]]. Then the generalisation error, as a function of the number of features per sample $d/n$ — here $d$ is the number of random features and $n$ the number of samples, the source's letters — shows [[Double descent|double descent]]: for the square loss the peak sits at one feature per sample, where the system of $n$ linear equations in $d$ unknowns becomes solvable, and for the logistic loss at the value of that ratio where the data become linearly separable and the loss can be optimised down to zero. The separability threshold depends on the ratio of samples to input dimension: as it tends to zero it tends to Cover's $\alpha^\star = 2$, and for $n/d > 0$ the threshold $\alpha^\star$ grows, and the peak location $1/\alpha^\star$ decreases, as the correlations make the data easier to separate linearly.

```quote
For the square loss the peak appears at $1/\alpha\!=\!p/n\!=\!1$ when the system of $n$ linear equations with $p$ parameters becomes solvable. For the logistic loss the peak instead appears at a value $1/\alpha^{*}$ where the data ${\cal D}$ become linearly separable and hence the logistic loss can be optimised down to zero. [...] For very large dimension $d$, i.e. $n/d\to 0$ the data matrix $X$ is close to iid random matrix and hence the $\alpha^{*}(n/d=0)=2$ as famously derived in classical work by Cover [48].
```

## Proof

In the source, Section 3.1: the peak locations are read off the replica formula of [[The generalisation error of a ridge-regularised linear model on the hidden manifold dataset has a replica formula]], which diverges or peaks where the training loss goes to zero; the square-loss case reproduces the rigorous result known for Gaussian projections, and the separability threshold generalises the computation of the source it cites to the folded inputs.

## Remarks

- The peak locations follow from the replica formula, so they inherit its heuristic status; the source checks them against simulations (Figure 2). The plotted curves use a small penalty, $\lambda = 10^{-4}$, or the value optimised for every ratio, and the source's proof of the formula covers a positive penalty, $\lambda > 0$ (Appendix A.2); the source also reports the double descent behaviour for the non-regularized logistic regression loss (Section 1.2).
- The predictor is a generalised linear model, a single linear layer with a read-out, not a stack of dense layers with a pointwise non-linearity, so the note names no architecture ([[gerace2021generalisation]], Section 1.1, Eq. (1.5)).
- The training error plotted with the generalisation error shows that both peaks occur where the training loss goes to zero, which is the defining feature of the interpolation threshold ([[gerace2021generalisation]], Section 3.1).