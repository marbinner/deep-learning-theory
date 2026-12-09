---
type: result
summary: In the two-layer linear contrastive model with positive-definite update matrix, the right and left singular vectors of the two weight matrices align, so the alignment matrix tends to the identity.
rigor: proved
kind: theorem
provenance: published
source: "[[jing2022dimensional]]"
locator: "Theorem 2"
assumes: ["[[Two-layer linear contrastive embedding model]]", "[[InfoNCE loss]]", "[[Gradient flow (definition)]]", "[[Small augmentation in the two-layer contrastive model]]"]
uses: ["[[InfoNCE loss]]"]
about: ["[[Contrastive learning theory]]"]
review: draft
---

In the [[Two-layer linear contrastive embedding model|two-layer linear contrastive model]] trained by [[Gradient flow (definition)|gradient flow]], if the product $W^{(2)}(t) W^{(1)}(t)$ never vanishes, the update matrix $M(t)$ is positive definite at every time, and the limits $W^{(1)}(+\infty)$ and $W^{(2)}(+\infty)$ have distinct singular values, then the alignment matrix $A = V_2^\top U_1$ of the singular vector matrices of $W^{(1)} = U_1 S_1 V_1^\top$ and $W^{(2)} = U_2 S_2 V_2^\top$ tends to the identity.

> [!notation]
> - $U_1$, $V_1$, $U_2$, $V_2$ — the orthogonal factors of the singular value decompositions of $W^{(1)}$ and $W^{(2)}$.
> - $A$ — the alignment matrix $V_2^\top U_1$: its $(k, k')$-entry is the overlap of the $k$-th right singular vector of $W^{(2)}$ with the $k'$-th left singular vector of $W^{(1)}$.

```quote
Theorem 2 (Weight matrices align) . If for all $t$, $W_{2}(t)W_{1}(t)\neq 0$, $X(t)$ is positive-definite and $W_{1}(+\infty)$, $W_{2}(+\infty)$ have distinctive singular values, then the alignment matrix $A=V_{2}^{T}U_{1}\rightarrow I$.
```

## Remarks

- The source proves it in Appendix B.5 and notes that the alignment effect has been studied in other settings (Ji & Telgarsky, 2019; Radhakrishnan et al., 2020).
- The source writes the two weight matrices as `W_{1}` and `W_{2}`, the update matrix as `X`, and the orthogonal factors as `U_{1}`, `V_{1}`, `U_{2}`, `V_{2}`; this wiki writes them as $W^{(1)}$, $W^{(2)}$, $M$ and $U_1$, $V_1$, $U_2$, $V_2$.
- When the singular values are degenerate, the singular decomposition is not unique and the alignment converges only to a block-diagonal matrix, one block per group of degenerate singular values (Section 5.3 of the source).
- With the two weight matrices aligned, the dynamics of the singular values of each pair decouples, and each singular value evolves at a rate proportional to itself; this is what the implicit-regularization mechanism rests on (Section 5.3 of the source).
- The source derives the alignment from Lemma 3 and the gradient flow of the product.