---
type: result
summary: "Under the paper's distillation law, the teacher cross-entropy that minimizes the student's loss falls as a power law in the student's size, until the student's own loss matches it."
rigor: empirical
provenance: published
source: "[[busbridge2025distillationlaws]]"
locator: "Section 5.2, Figure 7"
assumes: ["[[C4]]", "[[Next-token prediction on text]]", "[[Knowledge distillation (definition)]]", "[[Cross-entropy of the next token]]"]
unreported: [initialization, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Distillation scaling laws]]"]
review: draft
---

Under the distillation scaling law, given a fixed student size and a fixed token budget for distillation, the teacher cross-entropy that minimizes the student's cross-entropy decreases as a power law in the student's size, until the student's own cross-entropy matches the teacher's, where the minimizing teacher cross-entropy has an inflection after which its decrease with student size sharpens. The paper presents this as a generalization of the observation of Zhang et al. (2023a) that the optimal teacher scale almost consistently follows a linear scaling with the student scale across architectures and data scales, which is the special case of the power law when the teachers are compute optimal.

```quote
We see that the optimal teacher loss $L_{T}^{*}$ (red line) decreases as a power law with student size $N_{S}$ until $L_{S}$ matches $L_{T}^{*}$, when there is an inflection point in $L_{T}^{*}$, causing the teacher loss decrease to sharpen with $N_{S}$. [...] Note that our findings consistently show that teacher cross-entropy $L_{T}$ determines student cross-entropy $L_{S}$, not $N_{T}$ itself (which leads to a given $L_{T}$).
```

## Method

The contours of the paper's Figure 7 are computed from the fitted distillation scaling law, over four distillation token budgets from 250 billion to 16 trillion tokens and a range of student sizes; the red line is the minimizing teacher cross-entropy found for each student size and token budget by constrained numerical minimization. The runs, the models and the objective are those of [[The distilled student's cross-entropy follows a fitted law in the teacher's loss and the student's size|the distillation scaling law]].

## Remarks

- This is a consequence of the fitted law, not an independent experiment: the statement is as strong as the law behind it, and the paper notes that it says the teacher acts through its cross-entropy, not through its size.
- The finding is about choosing among teachers that already exist or that are fixed at compute optimality; the paper's Section 5.3 asks what the optimal teacher is when the cost of training it counts against the total compute budget.
