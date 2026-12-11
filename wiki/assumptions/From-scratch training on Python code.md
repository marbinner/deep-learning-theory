---
type: assumption
summary: The model is trained from scratch on a corpus of Python source code, without a pretraining stage.
axis: data
source: "[[hernandez2021scaling]]"
locator: "Section 2"
review: draft
---

The training distribution is a corpus of Python source code, and the model is trained on it alone: there is no pretraining stage, and the training set is the only in-domain data.

```quote
The models pre-trained on language, fine-tuned on code, and trained on code from-scratch were all trained to convergence to the optimal early stopping point, with learning rates and optimization parameters similar to those from [KMH+20].
```

## Remarks

- The source's Python corpus is 22 billion characters from public GitHub repositories, with 3% held out for evaluation (Section 2).
- Training from scratch also fixes the initialization to a random draw, but the source does not report how the weights were drawn; the results that use this condition list the initialization as unreported.
