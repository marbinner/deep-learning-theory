---
type: assumption
summary: Each step of the optimizer uses the gradient of the loss over the whole training set, not the gradient of a minibatch.
axis: algorithm
source: "[[cohen2022adaptive]]"
locator: "Section 4, Figure 1"
review: draft
---

Training is **full-batch**: each step of the optimizer uses the gradient of the training loss computed over the whole training set, and not the gradient of a minibatch drawn from it. The condition fixes what one step sees; it does not fix the optimizer, its step size or its momentum.

```quote
In Figure 1, we train a fully-connected network on the full CIFAR-10 dataset using full-batch Adam (no bias correction).
```

## Remarks

- The condition is one part of the algorithm: the optimizer is another, and a statement names both. [[Full-batch gradient descent on empirical task losses]] is the case of this condition together with [[Gradient descent (definition)|gradient descent]] at a fixed step size; this note does not name the optimizer, so that a statement about full-batch [[Adam]] can hold under it.
- The two papers that state this condition report that the picture is weaker in the minibatch setting: during SGD the sharpness does not settle at any fixed value, and in minibatch Adam the preconditioned sharpness stays below the full-batch threshold and is smaller at smaller batch sizes.
