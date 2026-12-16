---
type: assumption
summary: "Data come from a structural causal model over an environment variable, predictors and a response whose graph is acyclic and faithful, and the environment has no parents."
axis: data
source: "[[mogensen2022ancestry]]"
locator: "Assumption 2.1"
review: draft
---

Data are sampled from a structural causal model over an environment variable $E$, predictors $z = (z_1, \dots, z_d)$ and a response $y$ whose graph is a directed acyclic graph. The joint distribution is faithful to this graph, and the environment is exogenous: it has no parents in the graph.

```quote
Data are sampled from
an SCM over nodes $(E,X,Y)$, such that the corresponding graph is a DAG, the distribution is faithful with respect to this DAG, and the environments are exogenous,
i.e., $\PA_{E}=\emptyset$.
```

> [!notation]
> - $E$ — the environment variable.
> - $z$ — the vector of predictors, with coordinates $z_1, \dots, z_d$.

## Remarks

- The source writes the predictors as `X` and the response as `Y`; this note writes $z$ and $y$ to match the wiki's symbols for inputs and labels.
- The assumption is used together with the definitions of an [[Invariant predictor set under environments]] and a [[Minimally invariant set of predictors]].
- The source extends some results to hidden variables and to environments that are ancestors of the response in Section 7; those extensions are not part of this assumption.
