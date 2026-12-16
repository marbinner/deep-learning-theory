---
type: assumption
axis: algorithm
summary: The parameters are found by gradient descent on the cross-entropy loss with batch size 1, one sequence at a time.
source: "[[ghosal2025memorization]]"
locator: "Appendix H.1"
review: draft
---

The parameters are updated by gradient descent on the cross-entropy loss of the next token, with a batch size of one: each step sees a single sequence, and the sequence the step is taken on is the one whose logit is tracked. The learning rate is constant across the steps the analysis counts. The condition says nothing about the architecture of the layer being trained or about the initialization.

```quote
In standard training, we study the training trajectory (with learning rate $\gamma$) of minimizing the cross entropy loss with respect to the parameter $\mathbf{W_{\text{proj}}}$. We consider training with batch size 1.
```

## Remarks

- The condition is the training process of [[ghosal2025memorization]]'s Appendix H.1; the architecture it trains is [[Two-layer linear model on a block-partitioned MLP]].
- The batch size of one is what makes every intervening step an interference step: the gradient of each once-seen sequence touches the shared parameters, which is the mechanism [[Standard training forgets a memorized sequence in proportion to the intervening steps]] bounds.