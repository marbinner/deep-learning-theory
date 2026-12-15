---
type: assumption
summary: The inputs of the two stage datasets, of the forget set and of the test set are drawn from continuous distributions; the absolute continuity of the labels is used in the source's proof, not in the statement of its theorem.
axis: target
source: "[[yu2025impossibility]]"
locator: "Section 3"
review: draft
---

The two training datasets $S_A = (X_A, y_A)$ and $S_B = (X_B, y_B)$ have inputs independently drawn from different continuous distributions, the forget set $S_U = (X_U, y_U)$ has inputs that are i.i.d. draws from some continuous distribution, and each training stage fits its dataset with the squared loss of [[Two-stage ridge training with a proximal penalty|the two-stage ridge setting]], which fits the labels $y$ with no noise term stated. The test set has i.i.d. rows from a continuous distribution too (Theorem 3.1). The statement of Theorem 3.1 states no condition on the labels; the absolute continuity of the labels of $S_A$ and $S_B$ is used in the proof (Lemmas C.1 and C.2 of the source) to make the initial weight difference of the two orders nonzero almost surely.

> [!notation]
> - $U$ — the label of the forget set, as a subscript: $S_U$ is the forget set, $\hat R_U$ its average loss.

```quote
We assume two training datasets $S_{A}=(X_{A},y_{A})$ and $S_{B}=(X_{B},y_{B})$, where $X_{A}$ and $X_{B}$ are independently drawn from different, continuous distributions. Each training stage fits a different dataset with ridge regression loss regularized towards the previous iterate
```

## Remarks

- The source says nothing about the labels of the forget set $S_U$, and states no noise model anywhere; this note records the target the setting states, least-squares regression on the labels of the stage datasets, not a claim that the labels come from a linear function.
- The source draws the inputs of both training datasets from different continuous distributions and the inputs of the forget set from an i.i.d. continuous distribution, and Theorem 3.1 draws the test rows from a continuous distribution; the absolute continuity of the labels enters only in the proof, in the proofs of Lemma C.1 (the difference of the two orders' weight vectors is nonzero with probability one) and Lemma C.2 (its projection onto the forget span is nonzero with probability one). The theorem's own hypotheses are the full row rank of $X_U$, $m \ge k$ and the i.i.d. continuous test rows.
- The squared loss appears in the formula of [[Two-stage ridge training with a proximal penalty]], quoted there.