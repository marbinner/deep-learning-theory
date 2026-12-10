---
type: assumption
summary: A fraction of the training labels is replaced by random labels, and the remaining labels are kept.
axis: target
source: "[[mingard2021sgd]]"
locator: "Section 6, Figure 6"
review: draft
---

A fraction of the training labels is replaced by random labels, and the remaining labels are kept. The corruption is in the training sample only; the test labels are those of the dataset.

```quote
To illustrate the effect of the amount of bias in the posterior, we randomise labels for MNIST and calculate the $P_{\textrm{B}}(f|S)$. [...] on MNIST with a 2-layer 1024 node wide FCN with MSE loss, test set size 50, and 20% of the training labels randomised
```

## Remarks

- The source says that it randomises the labels of MNIST and varies the fraction corrupted; it does not say how the replacement labels are drawn (Section 6, Figure 6).
- The source varies the fraction of corrupted labels and reports the posterior for 20% and 50% corruption (Section 6, Figure 6).
- The condition is a property of the target: the labels no longer follow the function that generated them, so the 0-1 likelihood is inconsistent with a large part of the sample.
