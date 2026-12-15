---
type: result
summary: Constant-step randomized stochastic gradient descent has expected squared gradient of order one over N plus noise over the square root of N and reaches squared gradient epsilon in order epsilon to the minus two steps.
rigor: proved
kind: corollary
provenance: published
source: "[[ghadimi2013stochastic]]"
locator: "Corollary 2 and Eq. (2.17)"
assumes: ["[[Randomized stochastic gradient method]]", "[[Lipschitz gradient of the training objective]]", "[[Objective bounded below by its smallest value]]", "[[The stochastic gradient is unbiased with bounded variance along the iterates]]"]
independent-of: [data, target, architecture, initialization, regime]
proof-uses: ["[[The expected squared gradient of randomized stochastic gradient descent is bounded by the initial gap and the gradient noise]]"]
about: ["[[Convergence of SGD on nonconvex objectives]]"]
review: draft
---

Let the training objective $\mathcal{L}$ have a $U$-Lipschitz gradient ([[Lipschitz gradient of the training objective]]) and be bounded below by $L_\star$ ([[Objective bounded below by its smallest value]]), and let its stochastic gradient be unbiased with variance at most $\nu^2$ at every iterate it evaluates (for every $t \ge 0$, as in Assumption A1; [[The stochastic gradient is unbiased with bounded variance along the iterates]]). Set $D$ as in [[The expected squared gradient of randomized stochastic gradient descent is bounded by the initial gap and the gradient noise|the general bound]]. Run the [[Randomized stochastic gradient method]] for $N$ steps with the constant step size

$$\eta_k = \min\left\{ \frac{1}{U}, \frac{\tilde{D}}{\nu \sqrt{N}} \right\}, \qquad k = 1, \dots, N,$$

for a chosen $\tilde{D} > 0$. Then the returned iterate $\theta_J$ satisfies

$$\frac{1}{U} \mathbb{E}\bigl[ \lVert \nabla_\theta \mathcal{L}(\theta_J) \rVert^2 \bigr] \le \frac{U D^2}{N} + \left( \tilde{D} + \frac{D^2}{\tilde{D}} \right) \frac{\nu}{\sqrt{N}} .$$

With the choice $\tilde{D} = D$ the right-hand side becomes $U D^2/N + 2 D \nu / \sqrt{N}$. Consequently, for any target accuracy $\varepsilon > 0$ there is a number of steps $N = O(1/\varepsilon^2)$ such that $\mathbb{E}[ \lVert \nabla_\theta \mathcal{L}(\theta_J) \rVert^2 ] \le \varepsilon$.

```quote
We show that such a solution satisfies
$\mathbb{E}[\|\nabla f(\bar{x})\|^{2}]\leq\epsilon$ after running the method for at most $N={\cal O}(1/\epsilon^{2})$
iterations 11

[...]

Suppose that the stepsizes $\{\gamma_{k}\}$ are set to

$$\gamma_{k}=\min\left\{\frac{1}{L},\frac{\tilde{D}}{\sigma\sqrt{N}}\right\},k=1,\ldots,N,$$

(2.13)

for some $\tilde{D}>0$. Also assume that the probability mass function $P_{R}(\cdot)$
is set to (2.3). Then, under Assumption A1, we have

$$\frac{1}{L}\mathbb{E}[\|\nabla f(x_{R})\|^{2}]\leq{\cal B}_{N}:=\frac{LD_{f}^{2}}{N}+\left(\tilde{D}+\frac{D_{f}^{2}}{\tilde{D}}\right)\frac{\sigma}{\sqrt{N}},$$

(2.14)

where $D_{f}$ is defined in (2.5).
```

> [!notation]
> - $D$ — the initial suboptimality scale, $\left[ 2(\mathcal{L}(\theta_0) - L_\star)/U \right]^{1/2}$.
> - $\tilde{D}$ — a positive scale in the step-size rule, chosen freely and set to $D$ for the sharpest stated bound.
> - $\varepsilon$ — the target accuracy on the expected squared gradient norm.

## Proof

In the source, Corollary 2 follows from Theorem 1(a) by inserting the source's step-size rule `\gamma_k = \min\{1/L, \tilde D/(\sigma\sqrt N)\}` into the bound and simplifying; the choice `\tilde D = D_f` gives Eq. (2.17). The complexity $N = O(1/\varepsilon^2)$ is stated in the source's Introduction and follows by solving the bound for the number of steps that makes the expected squared gradient at most $\varepsilon$.

## Remarks

- The source writes the objective `f`, the iterates `x_k`, the step sizes `γ_k`, the smoothness constant `L`, the noise scale `σ`, the scale `D_f`, the trial scale `\tilde{D}` and the iteration limit `N`; this note writes $\mathcal{L}$, $\theta_{k-1}$ for its $x_k$, $\eta_k$, $U$, $\nu$, $D$, $\tilde{D}$ and $N$. Its target accuracy $\varepsilon$ is the source's `\epsilon`.
- The constant in $O(1/\varepsilon^2)$ depends on $U$, $D$ and $\nu$; the source notes that the step-size rule uses the usually unknown $D_f$, and one sets $\tilde D$ to an upper bound on it in practice.
- The result gives an expected squared gradient at a randomly drawn iterate; it says nothing about the loss at that iterate or about the distance to a minimizer.
