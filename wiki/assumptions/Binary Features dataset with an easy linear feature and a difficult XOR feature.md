---
type: assumption
summary: "The Binary Features dataset has 32 binary inputs split into an easy linear feature and a difficult XOR feature, with the difficult feature more predictive than the easy one when the easy one is below 0.9."
axis: [data, target]
source: "[[hermann2020what]]"
locator: "Section 4, Binary Features datasets, and Section 4.3"
review: draft
---

Each input is a 32-element binary vector. The first 16 coordinates instantiate an easy feature extractable by a linear layer; the second 16 instantiate a difficult feature requiring an XOR computation. The label is probabilistically determined by the two features: the predictivity of the difficult feature is fixed at $0.9$, while that of the easy feature is varied from $0.5$ (chance) to $1$ (perfect).

```quote
The inputs in our dataset were 32-element binary (1 or 0) vectors in which the first 16 elements instantiated the easy/linear feature, and the second 16 instantiated difficult/nonlinear feature. The label was probabilistically determined by these two features — that is, the inputs were sampled so that each feature matched the label a certain percentage of the time. Specifically, we varied the predictivity of the easy feature ($p\left(\text{label}|\text{easy feature}\right)$) between 0.5 (chance) and 1 (perfectly predictive). We fixed the predictivity of the harder feature at 0.9.
```

## Remarks

The difficult feature is fixed at predictivity $0.9$, so in the range where the easy feature has predictivity below $0.9$ the difficult feature is the more predictive one. How the label is sampled given the two features is described in Appendix B.3.1 of the source.
