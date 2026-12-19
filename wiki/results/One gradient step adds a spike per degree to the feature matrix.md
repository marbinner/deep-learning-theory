---
type: result
summary: One gradient step on the first layer of a two-layer network adds one spike per polynomial degree to the feature matrix and characterizes the training and test errors it removes.
rigor: proved
kind: theorem
provenance: published
source: "[[moniri2023theory]]"
locator: "Theorem 3.1"
models: ["[[Two-layer network]]"]
assumes: ["[[Single-index teacher with a Hermite expansion]]", "[[Two-step training one step on the first layer then the output layer]]", "[[Isotropic Gaussian covariates]]", "[[Proportional asymptotics]]"]
about: ["[[Feature learning in deep non-linear networks]]", "[[Gaussian equivalence after feature learning]]"]
review: draft
---

Let the inputs be isotropic Gaussian with $d/n \to \varphi_1 > 0$ and width $N_1$ with $d/N_1 \to \psi_3 > 0$, and let the teacher be a single-index model whose link has a Hermite expansion starting at degree $1$. Take one gradient step of size $\eta \asymp n^{\alpha}$ on the first layer, with $\frac{s - 1}{2s} < \alpha < \frac{s}{2s + 2}$ for some $s \in \mathbb{N}$, and fit the output layer by ridge regression on a disjoint half of the samples. Then the trained feature matrix $F_s$ splits as $F_s = F_0 + \sum_{k=1}^{s} a_1^k a_k\, \eta^k (\tilde X v)^{\circ k} (z^{\circ k})^\top + \Delta$, where $F_0$ is the untrained feature matrix, $v$ is the direction the gradient step estimates from the data, and each term of the sum is one spike, the $k$-th power of that estimated direction against the $k$-th Hermite coefficient of the activation, and the operator norm of the remainder $\Delta$ is $o(\sqrt{n})$ with probability $1 - o(1)$. The training loss drops by a non-negative amount that Theorem 4.3 characterizes in the proportional limit when the activation's coefficients $a_1, \dots, a_s$ are non-zero and the step size is in the window of $s$, and Corollaries 4.4 and Theorem 4.5 show the drop grows with the strength of the teacher's corresponding Hermite components, which is how the source shows the teacher's non-linear components are learned.

```quote
Let $\eta\asymp n^{\alpha}$ with $\frac{\ell-1}{2\ell}<\alpha<\frac{\ell}{2\ell+2}$ for some $\ell\in\mathbb{N}$. [...] the gradient update will add $\ell$ separated singular values to the initial feature matrix spectrum corresponding to different nonlinear features. [...] $\mathbf{F}=\mathbf{F}_{0}+\sum_{k=1}^{\ell}c_{1}^{k}c_{k}\eta^{k}(\tilde{\mathbf{X}}\boldsymbol{\beta})^{\circ k}({\bm{a}}^{\circ k})^{\top},$
```

> [!notation]
> - $\varphi_1$ — the limit of $d/n$ in the proportional asymptotics of the one gradient step.
> - $\psi_3$ — the limit of $d/N_1$ in the proportional asymptotics of the one gradient step.
> - $N_1$ — the width of the hidden layer. Here $N_1$ is a width, not an embedding dimension.
> - $s$ — the number of polynomial degrees whose spikes appear. Here $s$ is a count of degrees, not the loss.
> - $F_0$ — the untrained feature matrix at initialization.
> - $F_s$ — the trained feature matrix after the gradient step, the activations of the first layer on the second half of the samples.
> - $\Delta$ — the remainder of the trained feature matrix, of operator norm $o(\sqrt{n})$.
> - $g$ — the link function of the single-index target, a Hermite series.
> - $v$ — the direction the gradient step estimates from the data, the noisy estimate of the target direction.
> - $v_\star$ — the direction of the single-index target.
> - $a_j$ — the $j$-th Hermite coefficient of the network's activation; its first few are written $a_1, a_2, \dots$ and $a_1 \ne 0$.
> - $z$ — the output weight of a unit, whose $k$-th power weights the $k$-th spike.
> - $\tilde X$ — the second, disjoint half of the training inputs, on which the output layer is fitted.

## Proof

The spectrum of the feature matrix is Theorem 3.1 of the source; the equivalence theorems (Theorems 4.1 and 4.2) replace the trained features by the untrained features plus the spikes without changing the errors, and Theorem 4.3 characterizes the training loss drop in the proportional limit.

## Remarks

- The step size $\eta \asymp n^{\alpha}$ is what makes the spikes appear: for $\alpha$ in the window $\bigl(\frac{s-1}{2s}, \frac{s}{2s+2}\bigr)$ exactly $s$ separated singular values are added, each aligned with a power of the direction the gradient step estimates from the data; the source shows that this estimated direction aligns with the target direction as the sample size grows.
- The result is for a single gradient step and a two-step procedure with sample splitting; the paper leaves the boundary step size and the case where both steps use the same data as future work.
- The source writes the width as `N`, the limiting ratios as `φ` and `ψ`, the spike count as `ℓ`, the activation coefficients as `c` with a subscript, the output weight as `a`, the estimated direction as a beta and the teacher direction as a beta with a star. This note renames the width to $N_1$, the ratios to $\varphi_1$ and $\psi_3$, the spike count to $s$, the activation coefficients to $a_j$, the output weight to $z$, the estimated direction to $v$ and the teacher direction to $v_\star$, because the wiki reserves those letters for other quantities.
- On [[Gaussian equivalence after feature learning]]: The problem asks for which targets and under which training rules the learned feature vector can be replaced by a Gaussian with matching first two moments without changing the limiting test risk; in the proportional regime with isotropic Gaussian inputs, a single-index teacher with a Hermite expansion, and one gradient step of size $\eta \asymp n^{\alpha}$ in the window of $s$ on the first layer, this theorem gives the trained feature matrix $F_s$ as the untrained $F_0$ plus one spike per degree aligned with a power of the direction $v$, up to an $o(\sqrt{n})$ remainder. The source reports that the Gaussian equivalence property fails when the weight matrix is updated with a large gradient descent step, and it computes the limiting training and test errors by replacing the trained features with the spike approximation and applying Gaussian equivalence to the untrained part $F_0$ alone, so in this setting the trained features are not replaced by a Gaussian themselves and the equivalence that does hold is the spike approximation together with Gaussian equivalence of the untrained part.