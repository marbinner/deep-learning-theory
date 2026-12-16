---
type: assumption
summary: "Within each fixed-depth contest subgroup the solver and regularization hyperparameters vary as Table 4 lists, while selected widths and weight-matrix shapes may also differ."
axis: [algorithm, objective]
source: "[[martin2021postmortem]]"
locator: "Section 2, Models from a contest, and Table 4"
review: draft
---

In each model subgroup of the contest corpus — one row of Table 4 — all models have the same depth and differ in the solver and regularization hyperparameters that Table 4 lists for that subgroup; for example, Task1 2xx varies batch size and dropout but has weight decay fixed at 0.0, and Task2 9xx varies dropout and weight decay but has batch size fixed at 1024.

```quote
The approximately 150 CV models were organized into two architectural types, VGG-like models and Network-in-Network models, each with several sub-groups,
trained with different batch sizes, dropout, and weight decay.
[...]
In every model sub-group (each row in Table 4), all models have the same depth (number of layers),
and only solver hyperparameters are varied.
```

## Remarks

- Within a subgroup the architecture is not fully held fixed either: selected convolutional widths vary (for example 256 and 512 in each Task1 subgroup) and weight matrices may differ in shape, for example $256\times 256$ or $512\times 512$ (Section 2, Table 4).
- The assumption fixes the axes along which training varies, not its optimizer or learning rate, which the source does not report for the contest models. A result under this assumption lists those parts of the setup as unreported.
