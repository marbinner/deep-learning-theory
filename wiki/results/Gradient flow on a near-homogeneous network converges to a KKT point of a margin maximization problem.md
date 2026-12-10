---
type: result
summary: "For a near-homogeneous network, gradient flow under the exponential loss increases a modified margin and converges in direction; under an added gradient condition the limit meets the KKT conditions of the homogenized margin problem."
rigor: proved
kind: theorem
provenance: published
source: "[[cai2025implicit]]"
locator: "Theorem 3.4"
assumes: ["[[Near-homogeneous network]]", "[[Strong separability condition]]", "[[Weak-homogeneous gradient]]", "[[Exponential loss]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
independent-of: [initialization]
uses: ["[[Implicit bias]]"]
shows: ["[[Implicit bias]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let $f$ be a near-$M$-homogeneous network with $M \ge 1$ under [[Near-homogeneous network]], and let the data be separable in the sense of the [[Strong separability condition]]: gradient flow reaches an empirical risk below $\exp(-\mathsf{p}_{\mathrm{a}}(\lVert \theta_s \rVert))/n$ at some time $s$, where $\mathsf{p}_{\mathrm{a}}$ is the polynomial the near-homogeneity defines. Run [[Gradient flow (definition)|gradient flow]] on the [[Exponential loss]] from such a point. Then, by Theorem 3.2 of the source, the loss falls as $1/\big(t(\log t)^{2-2/M}\big)$ and the parameter norm grows as $(\log t)^{1/M}$, each up to constants that depend on $M$, on the modified margin at time $s$ and on the coefficients of $\mathsf{q}$, and the modified margin $\gamma^{\mathrm{GF}}(\theta_t)$ is positive, increasing and bounded above, and approximates the normalized margin $\gamma(\theta) = \min_i y_i f(\theta; x_i) / \lVert \theta \rVert^M$ up to a factor that tends to one. By Theorem 3.4, the curve swept by the direction $\tilde\theta_t = \theta_t / \lVert \theta_t \rVert$ has finite length, so the directional limit $\theta_\ast = \lim_{t\to\infty} \tilde\theta_t$ exists. The KKT part of the claim is Theorem 3.5: under the added condition [[Weak-homogeneous gradient]] (Assumption 3 of the source), the rescaled limit $\theta_\ast / \big(\min_i y_i f(\theta_\ast; x_i)\big)^{1/M}$ satisfies the Karush–Kuhn–Tucker conditions of the margin maximization problem of the homogenized network, the degree-$M$ homogeneous part of $f$ at large parameters.

> [!notation]
> - $M$ — the order of homogeneity of the network, the minimum degree for which near-homogeneity holds.
> - $\mathsf{p}_{\mathrm{a}}$ — the polynomial that the near-homogeneity of the network defines, which measures the homogeneous error.
> - $\gamma^{\mathrm{GF}}$ — the modified margin of gradient flow, which approximates the normalized margin $\gamma$ from below up to a vanishing factor; $\gamma$ is the smallest data margin divided by $\lVert \theta \rVert^M$.
> - $\tilde\theta_t$ — the direction of the iterates, $\theta_t / \lVert \theta_t \rVert$.
> - $s$ — a time at which the gradient flow iterate satisfies the stated empirical risk.
> - $r$ — the scalar by which the parameters are scaled in the limit that defines the homogenized network.
> - $\mathrm{GF}$ — the label of the modified margin of gradient flow, in $\gamma^{\mathrm{GF}}$.

```quote
Theorem 3.2 (Risk convergence and margin improvement). Suppose that 1 and 2 hold. [...] $\displaystyle\mathcal{L}(\bm{\theta}_{t})\eqsim\frac{1}{t(\log t)^{2-2/M}},\quad\|\bm{\theta}_{t}\|\eqsim(\log t)^{\frac{1}{M}},$ [...] where $\eqsim$ hides constants that depend on $M$, $\gamma^{\scriptstyle\mathsf{GF}}(\bm{\theta}_{s})$, and coefficients of $\mathsf{q}$. [...] The modified margin $\gamma^{\scriptstyle\mathsf{GF}}(\bm{\theta}_{t})$ is positive, increasing, and upper bounded. [...]

Theorem 3.4 (Directional convergence). Under the setting of Theorem 3.2, let $\tilde{\bm{\theta}}_{t}\coloneqq\bm{\theta}_{t}/\|\bm{\theta}_{t}\|$ be the direction of Equation GF. Then the curve swept by $\tilde{\bm{\theta}}_{t}$ has finite length. Therefore, the directional limit $\bm{\theta}_{*}\coloneqq\lim_{t\to\infty}\tilde{\bm{\theta}}_{t}$ exists. [...]

Theorem 3.5 (KKT convergence). Under the same setting of Theorem 3.4, and additionally assume Assumption 3 hold. Then the rescaled limiting direction [...] satisfies the KKT conditions of Equation P, where $\bm{\theta}_{*}$ is the directional limit in Theorem 3.4.
```

## Proof

In the source, Theorems 3.2, 3.4 and 3.5, whose proofs extend the desingularization tools of Ji and Telgarsky from homogeneous to near-homogeneous networks. The paper states that Theorem 3.2 generalizes Theorem 4.1 of Lyu and Li and that Theorem 3.4 extends Theorem 3.1 of Ji and Telgarsky; this note keeps the source's own numbering. The KKT characterization is Theorem 3.5, which adds Assumption 3 (the [[Weak-homogeneous gradient]] condition) to Theorem 3.4.

## Remarks

- The class is networks that are near-homogeneous in the sense of Definition 1 of the source, which the abstract says covers networks with residual connections and non-homogeneous activation functions; the paper's worked example is a two-layer network with residual connections and leaky-ReLU activations, for which gradient flow from zero initialization reaches the strong separability condition (Theorem 5.4).
- The source states that normalization layers and the softmax map violate its near-homogeneity definitions, so the softmax attention architecture is outside the class and needs a different treatment.
- The result is asymptotic: it describes the limit of the iterates as the empirical risk falls to zero, not the finite-time behaviour, and the KKT statement is about the homogenized margin problem, not about the finite-parameter network.
- The paper's example shows that the strong separability condition cannot be dropped for a generic near-homogeneous network: without it the margin need not increase.