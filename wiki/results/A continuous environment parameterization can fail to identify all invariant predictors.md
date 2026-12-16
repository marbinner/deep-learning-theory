---
type: result
summary: "There is a continuous parameterization of a family of environments on a finite input and label space for which an uncountable set of training environments does not identify the invariant predictors of the full family."
rigor: proved
kind: proposition
provenance: published
source: "[[kamath2021invariant]]"
locator: "Proposition 7"
assumes: ["[[Finite input and label spaces]]", "[[The label space is a subset of the real numbers]]", "[[The loss is squared or logistic]]"]
uses: ["[[Invariant predictor]]"]
about: ["[[Environments needed to identify an invariant rule]]", "[[Out-of-distribution generalization]]"]
models: []
independent-of: [architecture, initialization, algorithm, regime]
review: draft
---

There exists a continuous map $\Pi$ from the open interval $(0,1)$ to probability distributions over the finite input and label spaces of [[Finite input and label spaces]] such that the set of [[Invariant predictor|invariant predictors]] of the training environments indexed by $(0, 1/4)$ differs from the set of invariant predictors of all environments indexed by $(0, 1)$.

```quote
There exists a continuous map $\Pi:(0,1)\to\Delta_{\mathcal{X}\times\mathcal{Y}}$ such that for $\Theta_{\mathrm{tr}}=\left(0,\frac{1}{4}\right)$ and $\mathcal{E}_{\mathrm{tr}}=\Pi(\Theta_{\mathrm{tr}})$, it holds that $\mathcal{I}(\mathcal{E}_{\mathrm{tr}})\neq\mathcal{I}(\mathcal{E}_{\Pi})$.
```

> [!notation]
> - $\Pi$ — the continuous map from a parameter in $(0,1)$ to a probability distribution over inputs and labels.

## Proof

The source proves the statement in Appendix E by constructing the continuous map; the map changes direction outside the training interval $(0,1/4)$, so the invariance found on the uncountable training set does not extend to all of $(0,1)$.

## Remarks

- The training set here is uncountable, so the failure is not a shortage of environments in the sense of a finite count; continuity alone does not determine the behavior of the environment family outside the training parameter interval.
- Analyticity rules out this failure under the conditions of [[Almost any two environments with an analytic parameterization identify all invariant predictors]].
- The statement is about the set of invariant predictors of the population distributions; it does not concern finite samples or optimization.
