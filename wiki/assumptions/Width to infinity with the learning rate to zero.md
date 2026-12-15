---
type: assumption
summary: The width of every layer of the fully connected network tends to infinity while the learning rate of its training tends to zero, so that its output converges to the kernel regression solution of its neural tangent kernel.
axis: regime
source: "[[tancik2020fourier]]"
locator: "Section 3"
review: draft
---

The width of every layer of the fully connected network tends to infinity, and the learning rate of its training tends to zero, with the training sample fixed. Under these limits, following Jacot et al. 2018 and the extensions [[tancik2020fourier]] names, the function the network computes converges over the course of training to the kernel regression solution of its [[neural tangent kernel]], and the output of the network during training is approximated by the linear dynamics of that kernel.

```quote
Theory proposed by Jacot et al. [16] and extended by others [2, 3, 20] shows that when the width of the layers in $f$ tends to infinity and the learning rate for SGD tends to zero, the function $f(\mathbf{x};\theta)$ converges over the course of training to the kernel regression solution using the neural tangent kernel (NTK)
```

## Remarks

- The source states the infinite-width limit and the learning rate tending to zero together as the setting of its analysis (Section 3), and invokes the asymptotic conditions of Lee et al. 2019 for the approximation of the training dynamics (their Equation 3); it does not prove a theorem of its own in this limit, and it does not say that each of the two limits alone would do, nor that either alone is enough.
- The networks of the experiments of Sections 5 and 6 are finite — 1,024 channels in the one-dimensional experiments and 256 in the task experiments — and are trained with Adam at a fixed learning rate; the source says the theoretical approximation only holds when training with SGD, and that in practice it trains with Adam (Appendix A.1). The limit is the lens through which the source reads them, not the setup they run in.
