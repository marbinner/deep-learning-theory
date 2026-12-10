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

> [!notation]
> - $\sigma_1^k$, $\sigma_2^k$ — the $k$-th singular values of $W^{(1)}$ and of $W^{(2)}$.
> - $v_1^k$ — the $k$-th right singular vector of $W^{(1)}$.

```quote
Theorem 3. If $W_{2}$ and $W_{1}$ are aligned (i.e., $V_{2}=U_{1}^{T}$), then the singular values of the weight matrices $W_{1}$ and $W_{2}$ under InfoNCE loss evolve by:
```

## Remarks

- The source writes the two weight matrices as `W_{1}` and `W_{2}`, the update matrix as `X`, and the derivatives as `\dot{\sigma}`; this wiki writes them as $W^{(1)}$, $W^{(2)}$, $M$ and $\frac{\mathrm{d}\sigma}{\mathrm{d}t}$.
- Each singular value's rate is the singular value times the square of its partner's singular value times ${v_1^k}^\top M v_1^k$, which is non-negative with $M$ positive definite; the smallest group of singular values then grows significantly slower (Section 5.3 of the source).
- The source solves the dynamics analytically and reports the slow growth of the smallest singular values in its toy experiment (Figures 6(a) and 6(b)).
- This is the mechanism behind [[Dimensional collapse occurs by implicit regularization in an over-parametrized two-layer linear contrastive model]]: the product $W^{(2)} W^{(1)}$ becomes low rank because its smallest singular directions grow slowest.