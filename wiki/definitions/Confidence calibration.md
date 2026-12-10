---
type: definition
kind: property
aliases: [Perfect calibration, Confidence calibration of a classifier]
summary: A classifier is confidence calibrated when the probability it reports for its predicted class equals the frequency with which that prediction is right.
source: "[[guo2017calibration]]"
locator: "Section 2, Eq. (1)"
review: draft
---

Let a [[Calibration of a probabilistic classifier|probabilistic classifier]] return, on an input $x$, a predicted class $\hat y$ and a confidence $\hat p$, the probability it gives to $\hat y$. It is **confidence calibrated** when, for every $p \in [0, 1]$,

$$\mathbb{P}\bigl(\hat Y = Y \mid \hat P = p\bigr) = p ,$$

where $\hat Y$ and $\hat P$ are the predicted class and the confidence as random variables over inputs and labels, and the probability is over their joint distribution. In words, among all the inputs on which the classifier reports confidence $p$, the fraction whose predicted class is right is $p$.

```quote
We would like the confidence estimate $\hat{P}$ to be calibrated, which intuitively means that $\hat{P}$ represents a true probability. For example, given 100 predictions, each with confidence of $0.8$, we expect that $80$ should be correctly classified.
```

> [!notation]
> - $\hat y$ — the class that the classifier predicts for an input.
> - $\hat p$ — its confidence: the probability it gives to the predicted class.
> - $\hat Y$ — the predicted class as a random variable over inputs.
> - $\hat P$ — the confidence as a random variable over inputs.

## Remarks

- The source calls this *perfect calibration*, and it is the condition that [[Expected calibration error]] estimates and that reliability diagrams display.
- It conditions only on the largest predicted probability. A classifier can satisfy it while the rest of its predicted distribution is wrong, as [[Confidence calibration does not imply calibration]] shows for three classes.
- For two classes it is equivalent to [[Calibration of a probabilistic classifier]]; for more classes it is the special case of a calibration lens that keeps the predicted class and its probability.
