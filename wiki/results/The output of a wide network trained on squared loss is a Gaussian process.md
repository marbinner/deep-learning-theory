---
type: result
summary: In the infinite-width limit the output of the linearization of a network trained by gradient flow on the squared loss is Gaussian at every time, with a mean and covariance given by the neural tangent kernel and the kernel at initialization.
rigor: proved
kind: theorem
provenance: published
source: "[[lee2019wide]]"
locator: "Corollary 1 and Theorem 2.2"
assumes: ["[[NTK parameterization]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Wide hidden layers]]"]
architectures: ["[[Multilayer perceptron]]"]
uses: ["[[Neural tangent kernel (definition)]]", "[[The tangent kernel of a wide network converges to a deterministic limit at initialization]]"]
frameworks: ["[[Neural tangent kernel]]"]
review: draft
---

Let the hidden widths tend to infinity, let $\Theta$ be the limiting neural tangent kernel and $K$ the kernel of the network output at initialization, the [[Neural network Gaussian process]] covariance. Let $q_t$ be the output of the first-order Taylor expansion of the network around its initialization, trained by gradient flow on the squared loss with learning rate $\eta$. For every test input $x$ and every $t \ge 0$, $q_t(x)$ converges in distribution to a Gaussian with mean

$$\mu_t(x) = \Theta(x, X)\,\Theta(X, X)^{-1}\bigl(I - \exp(-\eta t\,\Theta(X, X))\bigr)y$$

and covariance

$$V_t(x, x) = K(x, x) + \Theta(x, X)\Theta(X, X)^{-1}\bigl(I - \exp(-\eta t \Theta(X, X))\bigr)K(X, X)\bigl(I - \exp(-\eta t \Theta(X, X))\bigr)\Theta(X, X)^{-1}\Theta(X, x) - \bigl(\Theta(x, X)\Theta(X, X)^{-1}\bigl(I - \exp(-\eta t \Theta(X, X))\bigr)K(X, x) + \text{h.c.}\bigr).$$

If moreover the limiting kernel $\Theta$ is positive definite and $\eta < 2\left(\lambda_{\min}(\Theta) + \lambda_{\max}(\Theta)\right)^{-1}$, then the same holds for the output $f_t(x)$ of the trained network itself, for every test input $x$ with $\lVert x \rVert \le 1$.

```quote
For every test points in $x\in\mathcal{X}_{T}$, and $t\geq 0$, $f^{\textrm{lin}}_{t}(x)$ converges in distribution as width goes to infinity to a Gaussian with mean and covariance given by88
[...]
If $\eta<\eta_{\rm critical}$, then for every $x\in\mathbb{R}^{n_{0}}$ with $\|x\|_{2}\leq 1$,
as $n\to\infty$, $f_{t}(x)$ converges in distribution to the Gaussian with mean and variance given by Equation 14 and Equation 15.
```

> [!notation]
> - $q_t$ — the output of the first-order Taylor expansion of the network at time $t$.
> - $\mu_t$ — the mean of the network output at time $t$.
> - $V_t$ — the covariance of the network output at time $t$.

## Proof

In the source, Corollary 1 follows because the linearized output is an affine transform of the Gaussian output at initialization; Theorem 2.2 couples the linearized dynamics to the true dynamics with Theorem 2.1.

## Remarks

- The source writes `f^{\mathrm{lin}}_t` for $q_t$ and `\mathcal{K}` for $K$; it writes `h.c.` for the Hermitian conjugate of the preceding term.
- This distribution is not the Bayesian posterior of a probabilistic model, unlike the distribution obtained by training only the readout layer, with one exception the source names: when the NNGP kernel and the neural tangent kernel are the same up to a scalar multiplication, the identity activation without a bias term (footnote 9 of Section 2.3.1 of the source).
- On the training inputs the covariance is $\exp(-\eta t\,\Theta(X, X))\,K(X, X)\,\exp(-\eta t\,\Theta(X, X))$ at finite $t$, which is $K(X, X)$ at $t = 0$: this is the note's own derivation from Equation 15, the paper stating no simplification. It vanishes only as $t \to \infty$, the limiting kernel being positive definite (Appendix G, assumption 2 of the source's proof of Theorem 2.1), where the mean reaches the value $\Theta(x, X)\Theta(X, X)^{-1}y$ of Equation 16, the kernel regression of the labels.
