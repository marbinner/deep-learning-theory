---
type: result
summary: "In the paper's transformer runs on C4, supervised pretraining always matches the best distillation at a large enough compute budget, and with the teacher's cost in the budget, supervised always wins."
rigor: empirical
provenance: published
source: "[[busbridge2025distillationlaws]]"
locator: "Section 5.1, Section 5.3, Table 2, Table 3"
assumes: ["[[C4]]", "[[Next-token prediction on text]]", "[[Knowledge distillation (definition)]]", "[[Cross-entropy of the next token]]"]
unreported: [initialization, algorithm]
architectures: ["[[Transformers]]"]
about: ["[[Distillation scaling laws]]"]
review: draft
---

In the comparison of the paper's Section 5.1 (Figure 6, six [[Transformers|transformer]] student sizes from 546 million to 7.75 billion parameters and token budgets from 1 billion to 10 trillion) and of its Section 5.3 (Figure 8, students of 300 million, 1, 3 and 10 billion parameters, as total compute is varied), distilled on the English subset of C4 and compared with supervised students of the same sizes:

- For a modest token budget distillation is favorable, but with a large number of tokens supervised learning outperforms distillation, because in the large-data regime supervised learning finds the best solution the model size allows, while distillation finds it only for the optimal teacher and is otherwise limited by the distillation process.
- Supervised learning always matches the best distillation setting at some total compute budget, and the compute transition point at which supervised learning becomes preferable increases with the student's size; smaller models are more likely to benefit from supervised pretraining and larger ones from distillation.
- When the cost of training the teacher is included in the compute budget — the paper's "teacher pretraining" and "teacher pretraining + inference" scenarios of its Table 2 — the best student cross-entropy is always higher than in the supervised setting, except at very large compute budgets, where the two produce similar cross-entropies (its Section 5.3 and Appendix D.4.2): if the aim is the best model of a target size and no teacher already exists, supervised learning should be used; if the aim is a family of students or a server model, distillation may be computationally preferable.

```quote
Supervised learning always matches the best case distillation setting at some total compute budget, as anticipated from the asymptotic analysis in Figure 40. The compute transition point at which supervised learning becomes preferable to distillation increases as a function of student size. [...] When teacher training is included in the compute, the best student cross-entropy is always higher than in the supervised setting. This means that if the only aim is to produce the best model of a target size and you do not already have access to a teacher, then supervised learning should be used, instead of training a teacher and then distilling.
```

## Method

The comparison is computed from the fitted supervised and distillation scaling laws: the best distilled student of each size over the four scenarios of the paper's Table 2 — whether the teacher's pretraining and logit-inference costs count against the budget — is found by constrained numerical minimization over the student's tokens, the teacher's size and the teacher's tokens, subject to a total compute budget. The runs, the models and the objective are those of [[The distilled student's cross-entropy follows a fitted law in the teacher's loss and the student's size|the distillation scaling law]].

## Remarks

- The paper notes that its finding that enough tokens or compute make supervised learning win only appears to contradict the patient-teacher finding of Beyer et al. (2022): Beyer et al. had no supervised baseline with access to both the large pretraining set and the target dataset, so they could not see where supervised learning becomes preferred, while this paper's supervised arm is a fitted scaling law, and patient teaching does work (its Sections 5.1 and D.1).
- The last statement is the paper's own reflection that the opposite would imply distillation beats maximum-likelihood training end to end; it is an inference from the fitted laws, not a measured run.
- The paper measures benefit by the student's cross-entropy under the data alone: it does not price in what a teacher costs to serve, and it studies pure distillation at temperature one, so the verdicts may change for sequence-level distillation or other objectives, which its Appendix A lists as out of scope.
