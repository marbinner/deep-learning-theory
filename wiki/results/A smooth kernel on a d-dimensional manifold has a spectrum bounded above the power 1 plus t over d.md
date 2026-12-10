---
type: result
summary: A kernel that is t times continuously differentiable on a d-dimensional space has eigenvalues of the covariance operator that decay at least as fast as the index to the minus one minus t over d.
rigor: heuristic
provenance: published
source: "[[bahri2024explaining]]"
locator: "Section 2.3.4"
assumes: ["[[Inputs uniform on a compact manifold]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
models: ["[[Random features model]]"]
uses: ["[[The kernel spectrum sets the resolution-limited exponent]]"]
about: ["[[Theory of neural scaling laws]]"]
review: draft
---

Let $K$ be a kernel on a $d$-dimensional space that is $t$ times continuously differentiable, and let $\mu_i$ be the eigenvalues of its covariance operator, in decreasing order, with $i$ indexing them. Then

$$\mu_i \lesssim i^{-(1+t/d)},$$

up to a constant that does not depend on $i$: the spectrum has a bounded tail. The bound is what the source cites from the classical theory of smooth kernels on manifolds. In the generic case where the spectra of the covariance matrices of the [[random features model (definition)]] can be interpreted as kernels on a manifold and saturate this bound, the resolution-limited exponent of [[The kernel spectrum sets the resolution-limited exponent]] is proportional to $1/d$: linearized models inherit the scaling exponents from the dimension of the manifold.

```quote
The key point is that sufficiently smooth kernels must have an eigenvalue spectrum with a bounded tail. Specifically, a $C^{t}$ kernel on a $d$-dimensional space must have eigenvalues $\lambda_{n}\lesssim\frac{1}{n^{1+t/d}}$ [40]. In the generic case where the covariance matrices we have discussed can be interpreted as kernels on a manifold, and they have spectra saturating the bound, linearized models will inherit scaling exponents given by the dimension of the manifold.
```

## Remarks

- The source states the bound and cites it from the literature (its reference [40]); it presents no proof of the bound itself. The worked example it gives is the $d$-torus with a stationary kernel, whose Fourier coefficients must decay at a rate set by the smoothness for the kernel to be $t$ times differentiable, which bounds the tail of the eigenvalues by the same power (Section 2.3.4).
- The step from the bound on the spectrum to an exponent proportional to $1/d$ uses saturation: a spectrum that decays faster than the bound gives a smaller exponent. The source says that this is the generic case; it does not prove it.
- Together with [[The kernel spectrum sets the resolution-limited exponent]], this is how the paper connects the resolution-limited exponent to the dimension of the data manifold: the exponent is the decay exponent of the spectrum, and the spectrum of a smooth kernel is bounded above by a power that involves the dimension, $\mu_i \lesssim i^{-(1+t/d)}$.
- The bound restricts the kernel and the space it lives on, not the task: it holds whatever the target, the architecture, the initialization, the objective, the algorithm and the sizes are.
