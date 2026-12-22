---
type: result
summary: "A two-layer network trained on fresh Gaussian examples with the correlation loss keeps its loss for about d to the power of the information exponent minus one steps, up to logarithms of the width and other parameters."
rigor: proved
kind: theorem
provenance: published
source: "[[barzilai2026limitations]]"
locator: "Theorem 5"
models: ["[[Two-layer network]]", "[[Single-index models]]"]
assumes: ["[[Isotropic Gaussian covariates]]", "[[Correlation loss]]", "[[One-pass SGD]]"]
about: ["[[Information exponent]]", "[[Computational cost of weak recovery]]"]
review: draft
---

Let $f(x)=\sum_{i=1}^m\varphi(\langle w_i,x\rangle)$ be a two-layer network with a bounded derivative of the activation. Its weights start as independent Gaussian vectors with covariance matrix $I_d/d$. It is trained by [[One-pass SGD|plain one-pass SGD]] with the [[Correlation loss]] on [[Isotropic Gaussian covariates|standard Gaussian inputs]], and the target is a bounded function of one direction with information exponent $\kappa$. Let $\varepsilon,\delta\in(0,1)$. For $d$ large enough and any learning rate up to $(d\kappa)^{-1/2}$, divided by logarithms, the population loss changes by at most $\varepsilon$ times a sum of the norms of the neurons' outputs for all steps up to

$$\Bigl(\frac d{\tilde\Theta(\kappa)}\Bigr)^{\kappa-1}+\Theta(d\,\varepsilon^2)$$

with probability at least $1-\delta$. The factor $\tilde\Theta$ hides powers of logarithms, also of $1/\delta$ and of the width $m$.

```quote
In words, for vanilla SGD, the sample complexity is governed by the information exponent, where roughly [...] iterations are needed for SGD to converge. This matches the bounds of Ben Arous et al. (2021) for spherical SGD and small learning rates.
```

> [!notation]
> - $\kappa$ — the information exponent of the target.
> - $\varepsilon$ — the size of the change of the loss that counts as progress.
> - $\delta$ — the probability with which the bound may fail.

## Proof

The source bounds the overlap of a set of weights with the hidden direction under SGD (Theorem 2). As long as the overlap is of the order $d^{-1/2}$ up to logarithms, the population gradient is of the order of its power $\kappa-1$. The noise adds up to no more than the same order over the stated number of steps. For the correlation loss the neurons do not influence each other. So the source applies the bound to each neuron and takes a union over the neurons.

## Remarks

- The source writes `k⋆` for the information exponent, `ϵ` for $\varepsilon$, `σ` for the activation and `W` for the matrix of the weights. The hidden constants also depend on bounds on the activation and the target.
