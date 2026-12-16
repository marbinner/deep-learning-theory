---
type: result
summary: "For an overparameterized two-layer physics-informed neural network with a smooth analytic activation, randomly initialized implicit gradient descent converges to a globally optimal solution at a linear rate with a free learning rate."
rigor: proved
kind: theorem
provenance: published
source: "[[xu2024convergence]]"
locator: "Theorem 3.12"
assumes: ["[[Activation smooth, analytic and not a polynomial, with bounded Lipschitz derivatives up to the third order]]", "[[Overparameterized width of a two-layer physics-informed neural network]]"]
uses: ["[[The residual loss of a physics-informed neural network]]"]
independent-of: [data, target]
architectures: ["[[Physics-informed neural networks]]"]
review: draft
---

Consider a two-layer physics-informed neural network $u(x; w, a) = \frac{1}{\sqrt{m}} \sum_{r=1}^{m} a_r \varphi(w_r^\top x)$ with the [[The residual loss of a physics-informed neural network|residual loss]] of the source's Equations (2) and (3), on $n_{\mathrm{in}}$ interior and $n_{\mathrm{b}}$ boundary sample points, trained by implicit gradient descent: at each step the parameters move by the inverse of $I + \eta \mathbf{G}(k+1)$ against the gradient, the implicit step of the source's Equation (3.7). Let $\varphi$ satisfy [[Activation smooth, analytic and not a polynomial, with bounded Lipschitz derivatives up to the third order]], let no two of the sample points be parallel, and let the width satisfy [[Overparameterized width of a two-layer physics-informed neural network]]. Then with probability at least $1 - \delta$ over the random initialization, the loss $\mathcal{L}_k$ after $k$ steps obeys

$$\mathcal{L}_k \le \left( 1 + \frac{\eta \lambda_0}{2} \right)^{-k} \mathcal{L}_0 ,$$

where $\lambda_0$ is the smallest eigenvalue of the limiting Gram matrix of the network, and the learning rate $\eta$ can be chosen arbitrarily: the convergence is linear at a rate that grows with $\eta \lambda_0$, with no upper bound on $\eta$ from the sample size or from $\lambda_0$.

```quote
Theorem 3.12. Under Assumption 2.1 for the activation function and the non-parallel condition in Lemma 3.2 for the training samples, we have that with probability at least $1-\delta$ over the random initialization, the implicit gradient descent algorithm satisfies that for all $k\in\mdmathbb{N}$ [...] and $\eta$ can be chosen arbitrarily.
```

> [!notation]
> - $\mathbf{G}$ — the Gram matrix of the network at the parameters of the current step, the source's `\bm{G}`.
> - $\lambda_0$ — the smallest eigenvalue of the limiting Gram matrix $\mathbf{G}^\infty$ of the network at initialization, as the source's Lemma 3.3 defines it.
> - $n_{\mathrm{in}}$, $n_{\mathrm{b}}$ — the numbers of interior and boundary sample points of the training loss; the source writes them `n_1` and `n_2`.
> - $r$ — the index over the hidden units of the two-layer network.

## Proof

In the source, Section 3: the training dynamics of implicit gradient descent (its Lemma 3.1), the concentration of the Gram matrix at its limit under the overparameterization (its Lemmas 3.3 to 3.7), and the bound on the residual terms of the recursion (its Lemma 3.11), combined in the proof of Theorem 3.12.

## Remarks

- The result is for a two-layer network in the overparameterized regime; the source contrasts its width requirement, polynomial in $\log((n_{\mathrm{in}} + n_{\mathrm{b}})/\delta)$, with the polynomial-in-$n$ requirement of the gradient-descent analyses of the literature (its Remark 3.14 and Section 1.1).
- The freedom of the learning rate is the source's point of contrast with gradient descent, which needs $\eta = O(\lambda_0)$ for its linear convergence: the implicit step makes $I + \eta \mathbf{G}(k+1)$ positive definite for every $\eta$, so no stability ceiling binds (its Section 3, before Lemma 3.3).
- The source validates the theory with its own experiments on Poisson-type equations, reporting that implicit gradient descent converges at learning rates where gradient descent and Adam diverge (its Section 4).