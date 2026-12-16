---
type: assumption
summary: "The circuit is discovered on, and its faithfulness is measured on, the same prompt pairs: both the estimation of the indirect effects and the verification of the circuit run on one distribution of clean and corrupted prompts."
axis: algorithm
source: "[[hanna2024faithfulness]]"
locator: "Section 2"
review: draft
---

The circuit is found and scored on one distribution of [[Clean and corrupted prompt pairs|clean and corrupted prompt pairs]]. The indirect effect of every edge is estimated by patching the corrupted activation into the clean input over that distribution, and the faithfulness of the found circuit is measured on inputs from the same distribution: the edges outside the circuit are replaced by their activation on the corrupted input, the edges inside keep the clean activation, and the score is computed on the same prompts. The setup names no second, held-out distribution of prompt pairs on which the circuit is scored.

```quote
Faithfulness: A circuit is faithful to model behavior on a task if we can corrupt all model edges outside the circuit while retaining the model’s original task performance. That is, we run our model on clean inputs $s$ but replace the activations of edges not in the circuit with activations from the model when run on corrupted inputs $s^{\prime}$; see Figure 2 for details. [...] We verify this by computing our metric $M$ on the model with interventions. This should be close to $M$’s value when running the model without interventions on clean inputs.
```

## Remarks

- The assumption is about the scoring distribution, not about the distribution the edges are attributed on: the two coincide in the setup, and a result could hold under either alone.
- A result that scores a circuit on prompt pairs other than the ones it was found on does not hold under this assumption; see the open problem "Generalization of circuit explanations".