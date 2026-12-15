---
type: assumption
summary: The activation of the network is the hyperbolic tangent or a smooth version of the rectifier, the two cases in which the paper proves the classification of parametrizations.
axis: architecture
source: "[[yang2021feature]]"
locator: "Assumption 3.1"
architectures: ["[[Multilayer perceptron]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The activation $\varphi$ of the network is either the hyperbolic tangent or a smooth version of the rectifier that the paper calls `\sigma`-gelu, for a sufficiently small positive `\sigma`, so that it approximates the rectifier arbitrarily well.

```quote
Assumption 3.1 . Our main results in this section (and this section only) will assume $\phi$ is either tanh or a smooth version of relu called $\sigma$-gelu (see Definition H.1), for sufficiently small $\sigma>0$ (which means $\sigma$-gelu approximates relu arbitrarily well).
```

## Remarks

- The source says the assumption is needed only for the classification of parametrizations, and that the much weaker Assumption H.22, a polynomially bounded weak second derivative of the activation, suffices for deriving the infinite-width limits. It also says it expects the dichotomy to hold for generic nonlinearities but does not prove it (Section 3.2, Remark H.15).
- The paper says Assumption 3.1 is necessary for the dichotomy of Corollary 3.9: for a linear activation the dichotomy fails, because a one-hidden-layer linear network that trains only its first layer would both admit feature learning and be in the kernel regime (Corollary 3.9 and the paragraph after it).
- Section 5.3 adopts the assumption again for the formal results on the maximal update parametrization.
- The paper writes the activation as `\phi` and its smoothing parameter as `\sigma`; this wiki writes $\varphi$ for the activation and reserves $\sigma$ for a standard deviation.
