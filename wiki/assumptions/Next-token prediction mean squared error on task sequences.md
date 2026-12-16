---
type: assumption
summary: The transformer is pretrained to minimize the mean squared error of its next-target predictions over sequences of data-target pairs from the pretraining task.
axis: objective
source: "[[raventos2023pretraining]]"
locator: "Section 2, Eq. (1)"
review: draft
---

The transformer is pretrained from scratch to minimize the mean squared error of its predictions on sequences of input-target pairs drawn from the pretraining task distribution: for each position in a sequence, it predicts the target from the preceding context, and the loss is the mean squared error between these predictions and the observed targets, averaged over the positions in the sequence.

```quote
Pretraining.
The transformer is pretrained to minimize the next token prediction mean squared error (MSE) on sequences of data and target pairs.
[...]
Since the transformer makes a prediction for every data point in the sequence, its loss, $L^{\mathcal{T}_{\text{Pretrain}}}$, is just the MSE for each prediction, averaged over the predictions in the sequence:
```

## Remarks

- The target is the next entry of the data-target sequence, a real-valued scalar, and the loss is the squared error; the source calls this next token prediction because the entries of the sequence are tokens of a sequence model.
