---
type: assumption
summary: The gender adversary is an SVM with one of the source's kernels or a one-hidden-layer ReLU MLP with 128 hidden units, fitted with scikit-learn.
axis: [architecture, algorithm]
source: "[[ravfogel2022kernelized]]"
locator: "Section 5 and Appendix A.3"
review: draft
---

The adversary that predicts gender is either an SVM with one of the kernels the source considers, or a one-hidden-layer MLP with 128 hidden units and ReLU activations; all classifiers are fitted with the scikit-learn implementation.

```quote
We consider the following non-linear predictors: SVMs with different kernels, as well as an MLP with 128 hidden units and ReLU activations. We use the sklearn implementation of predictors. [...] All classifiers were trained using sklearn.
```

## Remarks

- The kernels considered are polynomial, RBF, Laplace, linear and sigmoid, and convex combinations of them; the source also uses a one-hidden-layer MLP with 128 hidden units and ReLU activations as an adversary (Section 5 and Appendix A.3).
