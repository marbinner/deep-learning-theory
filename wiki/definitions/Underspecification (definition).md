---
type: definition
kind: property
summary: "A machine-learning pipeline is underspecified when it could return many distinct predictors with similar predictive risk on held-out data from the training distribution."
source: "[[damour2020underspecification]]"
locator: "Section 2.1"
review: draft
---

An ML pipeline takes in training data $\mathcal{D}$ drawn from a training distribution $\mathbb{P}$ and produces a predictor $f$ from a function class $\mathcal{F}$, usually by approximately minimizing the predictive risk on $\mathbb{P}$, and validates that $f$ achieves low expected risk on $\mathbb{P}$ by evaluating on an independent and identically distributed test set. The pipeline is **underspecified** if there are many predictors $f$ that it could return with similar predictive risk; the set of risk-equivalent near-optimal predictors is written $\mathcal{F}^{\star} \subset \mathcal{F}$. The difficulty that the source studies arises when the predictors in $\mathcal{F}^{\star}$ encode substantially different inductive biases that result in different generalization behaviour on distributions that differ from $\mathbb{P}$: then, even when $\mathcal{F}^{\star}$ contains a predictor with credible inductive biases, a pipeline may return a different predictor because it cannot distinguish between them.

```quote
We say that an ML pipeline is underspecified if there are many predictors $f$ that a pipeline could return with similar predictive risk. We denote this set of risk-equivalent near-optimal predictors $\mathcal{F}^{*}\subset\mathcal{F}$. However, underspecification creates difficulties when the predictors in $\mathcal{F}^{*}$ encode substantially different inductive biases that result in different generalization behavior on distributions that differ from ${\sf P}$. When this is true, even when $\mathcal{F}^{*}$ contains a predictor with credible inductive biases, a pipeline may return a different predictor because it cannot distinguish between them.
```

> [!notation]
> - $\mathcal{F}^{\star}$ — the set of risk-equivalent near-optimal predictors of an underspecified pipeline: the predictors it could return with similar predictive risk; the source writes it `$\mathcal{F}^{*}$`.

## Remarks

- The definition is a property of the pipeline — the model specification, the training data and the evaluation procedure — and not of any one trained model: the pipeline can be underspecified even if its model specification and training data are held constant (Section 2.1), and the wiki reads this as making underspecification a question about the pipeline before any run of it (this reading is the wiki's, not the source's).
- Overparameterization is one source of underspecification: when there are more degrees of freedom than datapoints, many predictors fit the training data (Section 2.1). The source names deep ensembles, [[Double descent]], Bayesian deep learning and loss landscape analysis as places where underspecification was documented before, with its implications for the gap between in-distribution and application-specific generalization left neglected (Section 1).
- The source relates the definition to the notions of Rashomon sets, predictive multiplicity, and predictors that are "right for the right reasons" (Section 2.1).
- The phenomenon the definition names is [[Underspecification]]; the source distinguishes it from structural failure modes, in which no predictor with credible inductive biases can achieve optimal in-distribution risk because of spurious features in the training data (Section 2.2).