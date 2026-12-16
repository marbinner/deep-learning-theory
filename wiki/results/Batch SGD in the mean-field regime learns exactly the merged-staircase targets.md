---
type: result
summary: A two-layer network trained by batch SGD in the mean-field regime learns a sparse Boolean target from O(d) samples only if its Fourier monomials form a merged staircase, and such a target is learnable almost surely.
rigor: proved
kind: theorem
provenance: published
source: "[[abbe2022merged]]"
locator: "Theorem 6, with Theorems 7, 9 and 10"
models: ["[[Two-layer network]]"]
assumes: ["[[Sparse Boolean target with a merged staircase]]"]
about: ["[[Feature learning in deep non-linear networks]]"]
review: draft
---

Let $f_\star(x) = h_\star(x_{\mathcal{I}})$ be a target that depends on $P$ of the $d$ Boolean input coordinates through a latent function $h_\star : \{-1,+1\}^P \to \mathbb{R}$, and let a two-layer network be trained by batch SGD in the mean-field regime. Then $h_\star$ is learnable to any accuracy from $O(d)$ samples, uniformly over the choice of the $P$ relevant coordinates and over $d$, if and only if the dimension-free limit dynamics of the network reaches zero risk (Theorem 6). The merged staircase is necessary for this: for a target whose non-zero Fourier coefficients cannot be ordered as sets $S_1, \dots, S_r$ with $\lvert S_i \setminus \bigcup_{j < i} S_j \rvert \le 1$, the limit dynamics stays bounded away from zero risk (Theorem 7). It is nearly sufficient: a target that satisfies it is learnable almost surely over a random choice of its non-zero Fourier coefficients, for the activation $(1+x)^L$ with $L = 2^{8P}$ truncated outside $(-1,1)$ (Theorem 9), and every vanilla staircase $z_1 + z_1 z_2 + \dots + z_1 \cdots z_P$ is learnable for any activation with non-vanishing derivatives up to order $P$ at zero (Theorem 10). Some symmetric merged-staircase targets have degenerate dynamics and are not learnable; they form a measure-zero set, which the paper's examples show the sufficiency half cannot exclude. A parity $z_1 z_2 \cdots z_P$ is not a merged staircase.

```quote
A function $h_{*}:\{+1,-1\}^{P}\to\mathbb{R}$ is strongly $O(d)$-SGD-learnable if and only if for any $\varepsilon>0$, there exists $\lambda^{a},\lambda^{w}\geq 0$ and Lipschitz $\xi^{a},\xi^{w}:\mathbb{R}_{>0}\to\mathbb{R}_{>0}$, such that $\inf_{t\geq 0}R(\overline{\rho}_{t})<\varepsilon$.
```

> [!notation]
> - $P$ — the number of relevant Boolean coordinates of the target. Here $P$ counts coordinates, not parameters.
> - $\mathcal{I}$ — the set of the $P$ relevant coordinates of the target.
> - $h_\star$ — the latent function of the target, on the $P$ relevant coordinates.
> - $r$ — the number of relevant directions of the target.
> - $z$ — a Boolean coordinate of the target; $z_1, \dots, z_P$ are the $P$ relevant Boolean coordinates, each $\pm 1$.
> - $S_1$ — the first support of a Fourier monomial; $S_1, \dots, S_r$ are the ordered supports of the Fourier monomials of the target.
> - $a$ — the index of the output-layer weights in the mean-field dynamics.
> - $\varepsilon$ — the accuracy allowed at the end of training.
> - $\xi^{a}, \xi^{w}$ — the step sizes of the mean-field dynamics.

## Proof

The equivalence is Theorem 6 of the source, through a dimension-free dynamics (Theorem 5) that tracks batch SGD as the dimension grows. Necessity of the merged staircase is Theorem 7: for a non-merged-staircase target the dynamics stays bounded away from zero risk. Sufficiency is Theorems 9 and 10: merged-staircase targets reach zero risk almost surely over a random choice of their non-zero Fourier coefficients, with the degenerate symmetric targets — a measure-zero set whose dynamics the paper's examples show is genuinely not learnable — excluded.

## Remarks

- The result is a tight characterization in one regime: it says which sparse Boolean targets a mean-field two-layer network learns from $O(d)$ samples. The paper positions itself as a first attempt at a tight necessary and sufficient characterization of what SGD learns.
- The "nearly sufficient" half excludes a measure-zero set of symmetric targets whose dynamics is degenerate; the paper shows this exclusion is unavoidable.
- The statement holds under the conditions the source states for strong learnability (conditions A0–A3: a smooth bounded activation, fresh samples each step, a bounded symmetric initialization, and regular hyperparameters) with the first layer of the limit dynamics initialized at zero. The result does not extend to finite width or to online SGD, which the other results on this page treat.
- The source writes the penalties as `λ^a, λ^w` and the risk as `R`; this note leaves those inside the quote and describes them in prose, because the wiki reserves $\lambda$ and $R$.