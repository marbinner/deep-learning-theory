---
type: assumption
summary: The transformer is trained with the Adam optimizer and a one-cycle triangle learning rate schedule with 50% warmup.
axis: algorithm
source: "[[raventos2023pretraining]]"
locator: "Section 3"
review: draft
---

The transformer is trained with the Adam optimizer and a one-cycle triangle learning rate schedule with $50\%$ warmup. The base model uses batch size 256 for 500 thousand training steps, with the batch size and number of steps varied in some experiments; the paper sweeps learning rates and takes the largest stable one.

```quote
We train with the Adam optimizer [16] and a one-cycle triangle learning rate schedule [17] with 50% warmup.
The base model is trained with batch size 256 for 500K training steps, though these hyperparameters are varied in our experiments.
We always sweep over a range of learning rates and choose the largest learning rate at which training is stable.
```

## Remarks

- The paper does not state the batch size in the definition of the objective; statements that vary the number of sequences per task say how they change the batch size or the number of training steps.
