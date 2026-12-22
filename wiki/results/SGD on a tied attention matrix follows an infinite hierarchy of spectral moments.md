---
type: result
summary: For attention-indexed models with tied matrices, online SGD over at least order d^2 log d steps converges to an infinite system of differential equations in which the equation of each spectral moment needs moments one degree higher.
rigor: proved
kind: theorem
provenance: published
source: "[[xu2026highdimensional]]"
locator: "Theorem 2"
assumes: ["[[Attention-indexed model]]", "[[Tied attention matrix]]", "[[Smooth loss of attention scores with weight decay above a threshold]]", "[[Attention factors with bounded operator norm and converging spectral moments]]", "[[One fresh sequence per step with learning rate at most of order one over d log d]]", "[[Token dimension tends to infinity at a fixed number of tokens and heads]]"]
quantity: "[[Joint spectral moments of attention matrices]]"
models: ["[[Teacher-student setup]]"]
architectures: ["[[Transformers]]"]
about: ["[[Training dynamics of attention]]"]
review: draft
---

Train the [[Tied attention matrix|tied matrices]] of an [[Attention-indexed model]] by [[One fresh sequence per step with learning rate at most of order one over d log d|SGD with a fresh sequence at every step]], with a [[Smooth loss of attention scores with weight decay above a threshold|smooth loss and enough weight decay]], from [[Attention factors with bounded operator norm and converging spectral moments|bounded factors]]. Let $\tau=4\eta t/d$ be the rescaled time after $t$ steps. As $d\to\infty$, every [[Joint spectral moments of attention matrices|joint spectral moment]] $\mu_\kappa$ converges in probability, uniformly on $[0,\tau_{\max}]$ for every fixed $\tau_{\max}$, to the unique admissible solution of

$$\frac{\mathrm{d}\mu_\kappa}{\mathrm{d}\tau}=-\sum_{i:\,k_i\text{ trained}}\ \sum_{l=1}^{M}\left[\nabla\Phi(q)\right]_{k_il}\left(\mu_{\kappa\,\text{with } l \text{ put before } k_i}+\mu_{\kappa\,\text{with } l \text{ put after } k_i}\right)-\frac{\lambda}{2}\,\lvert\kappa\rvert_{\text{trained}}\,\mu_\kappa .$$

Here $\Phi(q)$ is the limit of the population loss, a function of the second moments $q_{kl}$ alone. The equation of a moment of degree $\lvert\kappa\rvert$ contains moments of degree $\lvert\kappa\rvert+1$, so the system does not close at any finite degree.

```quote
Under Assumption 2, the online SGD trajectory is governed by an infinite-dimensional ODE driven by the gradients of $\Phi$: [...] has a unique admissible solution and the empirical trajectory uniformly converges to it in probability.
```

> [!notation]
> - $\tau$ — rescaled training time.
> - $\tau_{\max}$ — the end of the interval of rescaled time, fixed as $d$ grows.
> - $\kappa$ — a word of indices of attention matrices, whose $i$-th index is $k_i$. Its length is $\lvert\kappa\rvert$, and $\lvert\kappa\rvert_{\text{trained}}$ of its indices belong to trained matrices.
> - $\mu_\kappa$ — the joint spectral moment of the word $\kappa$.
> - $\Phi$ — the limit of the population loss as a function of the second moments.
> - $M$ — the number of attention matrices, trained and fixed together.


## Proof

Appendix D.1. The source shows that the hierarchy has a solution for a short time in a scale of weighted spaces of moment sequences. A stopping-time argument with matrix Freedman inequalities bounds the spectra of the weights along the path of SGD. The paths of the moments are then tight, every limit solves the hierarchy, and the solution is unique and exists for all time.

## Remarks

- **Training time.** The interval $[0,\tau_{\max}]$ is fixed, which is $\tau_{\max}d/(4\eta)$ steps, at least of order $d^2\log d$ of them. This is the order of the number of entries of the matrices times a logarithm. The theorem says nothing about times that grow with $d$ in the rescaled unit.
- The loss of the model is a function of finitely many numbers, but its training is not. The source stresses this contrast: gradient descent on the second moments is not what gradient descent on the factors does.
- An admissible solution is one whose second moments stay positive semi-definite and whose moments grow at most geometrically with their degree.
- The hierarchy can be cut at a finite degree with a small error: [[Truncating the moment hierarchy of tied attention has an exponentially small error]]. It cannot in general be replaced by finitely many equations: [[No fixed finite system of equations reproduces the training of a tied attention matrix]].
- The matrices trained here are query-key products only. The authors write that they do not derive the full dynamics of all query, key and value matrices of a deep transformer (Section 5).
