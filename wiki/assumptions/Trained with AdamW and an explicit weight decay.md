---
type: assumption
summary: The network is trained with AdamW and an explicit weight decay whose coefficient is fixed and nonzero.
axis: algorithm
review: draft
---

The training algorithm is [[AdamW]], and the objective carries an explicit penalty on the parameters, weight decay, with a coefficient that is fixed during training and nonzero.

## Remarks

- The condition names the optimizer and the presence of the penalty; it does not fix the learning rate, the schedule or the coefficient's value. The statements that assume it list those in their `Method` section when they matter.
- It is the opposite of [[No explicit regularization]]: where that condition removes the penalty, this one requires it.