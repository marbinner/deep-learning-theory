---
type: assumption
axis: initialization
summary: Training starts at weights that treat all vertices alike, so each trained matrix of the search layer has one value on the diagonal and one off it.
source: "[[ma2026transformers]]"
locator: "Proposition 4.1"
review: draft
---

The four trained matrices of the [[Two-head linear attention search layer on a fixed copy layer|two-head search layer]] start in the set of [[Relabelling-symmetric weights of the search layer|relabelling-symmetric weights]]: each has one value on its diagonal and one value everywhere else.

```quote
In particular, matrices initialized in ${\mathcal{F}}$ remain of the form Equation 15 for all $t\geq 0$.
```

## Remarks

- [[Zero initialization]] meets the condition. Independent random entries do not.
