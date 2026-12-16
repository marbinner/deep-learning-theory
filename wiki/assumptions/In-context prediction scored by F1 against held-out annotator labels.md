---
type: assumption
summary: In-context predictions of an annotator's held-out labels are scored by F1, and a score below a threshold marks the annotator as inconsistent.
axis: objective
source: "[[dutta2024annotator]]"
locator: "Section 3.1"
review: draft
---

The in-context predictions on an annotator's held-out comments are scored by the F1 score against that annotator's labels, and an annotator is marked inconsistent and removed when the score is below a threshold $\kappa$.

```quote
Then, we compute the F1-score to evaluate the model’s performance. A high F1 score indicates the annotator is easy to model and, hence, consistent, and a low score indicates the opposite. We define a hyperparameter ($k$) that acts as a threshold. If, for a given annotator, the F1-score is less than $k$, we mark them as inconsistent and remove them from the dataset.
```

> [!notation]
> - $\kappa$ — the F1 threshold below which an annotator is removed; the source writes it `k`.
