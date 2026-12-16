---
type: result
summary: Once the two layers of the linear contrastive model are aligned, each pair of singular values of the two weight matrices grows at a rate proportional to itself.
rigor: proved
kind: theorem
provenance: published
source: "[[jing2022dimensional]]"
locator: "Theorem 3"
assumes: ["[[Two-layer linear contrastive embedding model]]", "[[InfoNCE loss]]", "[[Gradient flow (definition)]]", "[[Small augmentation in the two-layer contrastive model]]"]
uses: ["[[Weight matrices of a two-layer linear contrastive model align]]"]
about: ["[[Contrastive learning theory]]"]
review: draft
---

In the [[Two-layer linear contrastive embedding model|two-layer linear contrastive model]], when the two weight matrices are aligned ($V_2 = U_1^\top$), the singular values $\sigma_1^k$ of $W^{(1)}$ and $\sigma_2^k$ of $W^{(2)}$ under the [[InfoNCE loss]] evolve by

$$\frac{\mathrm{d}\sigma_1^k}{\mathrm{d}t} = \sigma_1^k (\sigma_2^k)^2 \, {v_1^k}^\top M v_1^k , \qquad \frac{\mathrm{d}\sigma_2^k}{\mathrm{d}t} = \sigma_2^k (\sigma_1^k)^2 \, {v_1^k}^\top M v_1^k ,$$

where $v_1^k$ is the $k$-th right singular vector of $W^{(1)}$ and $M$ the update matrix of the gradient flow.

```quote
Theorem 3. If $W_{2}$ and $W_{1}$ are aligned (i.e., $V_{2}=U_{1}^{T}$), then the singular values of the weight matrices $W_{1}$ and $W_{2}$ under InfoNCE loss evolve by:
```

```figure
id: two-layer-singular-value-rates
title: Growth rates of a singular-value pair against *σ*₁ᵏ
about: Theorem 3, equations (10) and (11), of Jing, Vincent, LeCun and Tian, "Understanding Dimensional Collapse in Contrastive Self-supervised Learning" (arXiv:2110.09348): when the two weight matrices of the two-layer linear contrastive model are aligned, dσ₁ᵏ/dt = σ₁ᵏ (σ₂ᵏ)² (v₁ᵏ)ᵀ M v₁ᵏ and dσ₂ᵏ/dt = σ₂ᵏ (σ₁ᵏ)² (v₁ᵏ)ᵀ M v₁ᵏ. The figure draws both rates against σ₁ᵏ from 0 to 3, with σ₂ᵏ and the coefficient (v₁ᵏ)ᵀ M v₁ᵏ set by the controls and defaulting to 1; each rate is proportional to its own singular value.
x: singular value *σ*₁ᵏ | 0 .. 3
y: rate of growth | 0 .. 10
control: s2 | partner singular value *σ*₂ᵏ | 0.2 .. 2 step 0.1 | 1
control: c | coefficient (*v*₁ᵏ)ᵀ *M* *v*₁ᵏ | 0.2 .. 2 step 0.1 | 1
series: rate of *σ*₁ᵏ | c * x * s2^2
series: rate of *σ*₂ᵏ | c * s2 * x^2
```

> [!notation]
> - $\sigma_1^k$, $\sigma_2^k$ — the $k$-th singular values of $W^{(1)}$ and of $W^{(2)}$.
> - $v_1^k$ — the $k$-th right singular vector of $W^{(1)}$.

## Remarks

- The source writes the two weight matrices as `W_{1}` and `W_{2}`, the update matrix as `X`, and the derivatives as `\dot{\sigma}`; this wiki writes them as $W^{(1)}$, $W^{(2)}$, $M$ and $\frac{\mathrm{d}\sigma}{\mathrm{d}t}$.
- Each singular value's rate is the singular value times the square of its partner's singular value times ${v_1^k}^\top M v_1^k$, which is non-negative with $M$ positive definite; the smallest group of singular values then grows significantly slower (Section 5.3 of the source).
- The source solves the dynamics analytically and reports the slow growth of the smallest singular values in its toy experiment (Figures 6(a) and 6(b)).
- This is the mechanism behind [[Dimensional collapse occurs by implicit regularization in an over-parametrized two-layer linear contrastive model]]: the product $W^{(2)} W^{(1)}$ becomes low rank because its smallest singular directions grow slowest.