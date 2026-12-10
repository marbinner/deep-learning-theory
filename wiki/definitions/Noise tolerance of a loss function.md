---
type: definition
kind: property
summary: A loss is noise tolerant when its minimizer under noisy labels misclassifies with the same probability as its minimizer under clean labels.
source: "[[ghosh2017robust]]"
locator: "Section 2, Noise Tolerance of Loss Functions"
review: draft
---

Risk minimization under a loss function $\ell$ is **noise tolerant** if the classifier that minimizes the $\ell$-risk on the noisy labels has the same probability of misclassification on the clean data as the classifier that minimizes the $\ell$-risk on the clean labels. It is enough that the two minimizers coincide.

```quote
Risk minimization under loss function $L$, is said to be noise-tolerant if [18]

$${\Pr}_{\mathcal{D}}[\mbox{pred}\circ f^{*}(\mathbf{x})=y_{\mathbf{x}}]={\Pr}_{\mathcal{D}}[\mbox{pred}\circ f^{*}_{\eta}(\mathbf{x})=y_{\mathbf{x}}]$$

Risk minimization under a given loss function is
noise tolerant if the $f^{*}_{\eta}$ has the same probability of misclassification as
that of $f^{*}$ on the noise free data. When the above is satisfied we also say that the loss function $L$ is noise-tolerant. For this, it is sufficient if $f^{*}=f_{\eta}^{*}$.
```

## Remarks

- The property is about the minimizer of the risk over a fixed class of classifiers, not about the parameters that a training algorithm reaches on a finite sample.
- It says that the noise changes nothing about which classifier is best, not that the noisy risk is close to the clean one: under a symmetric loss the noisy risk is an increasing affine function of the clean risk (Proof of Theorem 1 of [[ghosh2017robust]]).
- The source writes the clean minimizer as `f^{*}`, the minimizer under noise as `f^{*}_{\eta}`, and the noise level as `\eta`.
