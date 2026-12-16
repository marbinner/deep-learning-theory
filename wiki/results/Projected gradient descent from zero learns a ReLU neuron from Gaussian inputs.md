---
type: result
summary: "Projected gradient descent from zero recovers the weight vector of a noiseless ReLU neuron from Gaussian inputs in a linear rate when the sample size exceeds a constant times the Gaussian width of the descent cone."
rigor: proved
kind: theorem
provenance: published
source: "[[soltanolkotabi2017learning]]"
locator: "Theorem 3.1"
assumes: ["[[Bias-free single neuron]]", "[[Rectified linear activation of a single neuron]]", "[[Isotropic Gaussian covariates]]", "[[Labels from a single-neuron teacher]]", "[[Zero initialization]]", "[[Squared loss]]", "[[Projected gradient descent (definition)]]"]
independent-of: [regime]
about: ["[[Learning a single neuron]]"]
models: ["[[Learning a single neuron]]"]
review: draft
---

Let the inputs be independent draws from the standard Gaussian distribution in $\mathbb{R}^d$ ([[Isotropic Gaussian covariates]]) and let the labels be

$$y_i = \max(0, x_i^\top w^\star)$$

for a fixed weight vector $w^\star \in \mathbb{R}^d$ ([[Labels from a single-neuron teacher]]), with a bias-free ReLU neuron as model ([[Rectified linear activation of a single neuron]]). Let $\mathcal{R} : \mathbb{R}^d \to \mathbb{R}$ be a proper function, convex or nonconvex, and let

$$\mathcal{K} = \{w \in \mathbb{R}^d : \mathcal{R}(w) \le \mathcal{R}(w^\star)\}.$$

Run [[Projected gradient descent (definition)|projected gradient descent]] on the empirical squared loss ([[Squared loss]]) from [[Zero initialization|zero]], with step size $\eta = 1$ and projection onto $\mathcal{K}$:

$$w_{t+1} = \mathcal{P}_{\mathcal{K}}\bigl(w_t - \nabla \mathcal{L}(w_t)\bigr), \qquad w_0 = 0.$$

Let $n_0$ be the squared Gaussian width of the descent cone of $\mathcal{R}$ at $w^\star$ intersected with the unit ball. Then for every $n > c n_0$, with $c$ a numerical constant, there is an event of probability at least $1 - 9\exp(-\gamma n)$ on which, for every $t \ge 0$,

$$\lVert w_t - w^\star \rVert \le 2^{-t} \lVert w^\star \rVert.$$

```quote
Let $\bm{w}^{*}\in\mathbb{R}^{d}$ be an arbitrary weight vector and $\mathcal{R}:\mathbb{R}^{d}\rightarrow\mathbb{R}$ be a proper function (convex or nonconvex). Suppose the feature vectors $\bm{x}_{i}\in\mathbb{R}^{d}$ are i.i.d. Gaussian random vectors distributed as $\mathcal{N}(\bm{0},\bm{I})$ with the corresponding labels given by

$\displaystyle\bm{y}_{i}=\max\left(0,\langle\bm{x}_{i},\bm{w}^{*}\rangle\right).$

To estimate $\bm{w}^{*}$, we start from the initial point $\bm{w}_{0}=\bm{0}$ and apply the Projected Gradient (PGD) updates of the form

$\displaystyle\bm{w}_{\tau+1}=\mathcal{P}_{\mathcal{K}}\left(\bm{w}_{\tau}-\mu_{\tau}\nabla\mathcal{L}(\bm{w}_{\tau})\right),$

(3.3)

with $\mathcal{K}:=\{\bm{w}\in\mathbb{R}^{d}:\text{ }\mathcal{R}(\bm{w})\leq\mathcal{R}(\bm{w}^{*})\}$ and $\nabla\mathcal{L}$ defined via (3.1). Also set the learning parameter sequence $\mu_{\tau}=1$ for all $\tau=0,1,2,\ldots$ and let $n_{0}=\mathcal{M}(\mathcal{R},\bm{w}^{*})$, defined by 2.3, be our lower bound on the number of measurements. Also assume

$\displaystyle n>cn_{0},$

(3.4)

holds for a fixed numerical constant $c$. Then there is an event of probability at least $1-9e^{-\gamma n}$ such that on this event the updates (3.3) obey

$\displaystyle\left\|\bm{w}_{\tau}-\bm{w}^{*}\right\|_{\ell_{2}}\leq\left(\frac{1}{2}\right)^{\tau}\left\|\bm{w}^{*}\right\|_{\ell_{2}}.$
```

> [!notation]
> - $\mathcal{R}$ — the proper regularizing function that defines the constraint set.
> - $\mathcal{K}$ — the constraint set where $\mathcal{R}(w) \le \mathcal{R}(w^\star)$.
> - $\mathcal{P}_{\mathcal{K}}$ — the Euclidean projection onto $\mathcal{K}$.
> - $n_0$ — the squared Gaussian width of the descent cone of $\mathcal{R}$ at $w^\star$ intersected with the unit ball.
> - $c$ — a numerical constant in the sample-size condition.
> - $\gamma$ — a numerical constant in the probability bound.

## Proof

In the source, Theorem 3.1 is proved in Section 5.2: the proof bounds the objective decrease of the projected gradient steps on the event that the sample is well aligned with the descent cone, and combines this with the Gaussian width bound to obtain the linear convergence estimate (Section 5.2, Equations (5.14) and following). The proof is not reproduced here.

## Remarks

- The source writes the weight vector as `\bm{w}`, the target as `\bm{w}^{*}`, the step size as `\mu_\tau`, and the activation as `\max(0, \cdot)`. This note writes the target as $w^\star$ and the step size as $\eta = 1$.
- The source allows any proper regularizer, convex or nonconvex, and the constraint is the one used to define the descent cone. The theorem is stated for exact Gaussian inputs and noiseless labels; it does not cover agnostic labels, other input distributions, or a bias term.
- The sample condition is $n > c n_0$, where $n_0$ depends on the structure of $w^\star$ and $\mathcal{R}$; the source notes that $n_0$ is the minimal sample size for structured recovery with linear measurements and serves as a lower bound for the nonlinear ReLU observations (Section 2).
