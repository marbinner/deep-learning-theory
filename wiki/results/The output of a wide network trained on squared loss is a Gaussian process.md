---
type: result
summary: In the infinite-width limit the output of a network trained by gradient flow on the squared loss is Gaussian at every time, with a mean and covariance given by the neural tangent kernel and the kernel at initialization.
rigor: proved
kind: theorem
provenance: published
source: "[[lee2019wide]]"
locator: "Corollary 1 and Theorem 2.2"
assumes: ["[[Wide hidden layers]]"]
uses: ["[[Neural tangent kernel (definition)]]", "[[The tangent kernel of a wide network converges to a deterministic limit at initialization]]"]
frameworks: ["[[Neural tangent kernel]]"]
review: draft
---

Let the hidden widths tend to infinity, let $\Theta$ be the limiting neural tangent kernel and $K$ the kernel of the network output at initialization, the [[Neural network Gaussian process]] covariance. Let $q_t$ be the output of the first-order Taylor expansion of the network around its initialization, trained by gradient flow on the squared loss with learning rate $\eta$. For every test input $x$ and every $t \ge 0$, $q_t(x)$ converges in distribution to a Gaussian with mean

$$\mu_t(x) = \Theta(x, X)\,\Theta(X, X)^{-1}\bigl(I - \exp(-\eta t\,\Theta(X, X))\bigr)y$$

and covariance

$$V_t(x, x) = K(x, x) + \Theta(x, X)\Theta(X, X)^{-1}\bigl(I - \exp(-\eta t \Theta(X, X))\bigr)K(X, X)\bigl(I - \exp(-\eta t \Theta(X, X))\bigr)\Theta(X, X)^{-1}\Theta(X, x) - \bigl(\Theta(x, X)\Theta(X, X)^{-1}\bigl(I - \exp(-\eta t \Theta(X, X))\bigr)K(X, x) + \text{h.c.}\bigr).$$

If moreover $\eta < 2\left(\lambda_{\min}(\Theta(X, X)) + \lambda_{\max}(\Theta(X, X))\right)^{-1}$, then the same holds for the output $f_t(x)$ of the trained network itself, for every test input $x$ with $\lVert x \rVert \le 1$.

> [!notation]
> - $q_t$ — the output of the first-order Taylor expansion of the network at time $t$.
> - $\mu_t$ — the mean of the network output at time $t$.
> - $V_t$ — the covariance of the network output at time $t$.

## Proof

In the source, Corollary 1 follows because the linearized output is an affine transform of the Gaussian output at initialization; Theorem 2.2 couples the linearized dynamics to the true dynamics with Theorem 2.1.

## Remarks

- The source writes `f^{\mathrm{lin}}_t` for $q_t$ and `\mathcal{K}` for $K$; it writes `h.c.` for the Hermitian conjugate of the preceding term.
- This distribution is not the Bayesian posterior of a probabilistic model, unlike the distribution obtained by training only the readout layer (Section 2.3.1 of the source).
- On the training inputs the covariance is $\exp(-\eta t\,\Theta(X, X))\,K(X, X)\,\exp(-\eta t\,\Theta(X, X))$ at finite $t$, which is $K(X, X)$ at $t = 0$; it vanishes only as $t \to \infty$, where the mean then interpolates the labels.
