---
type: assumption
summary: "The orthogonal projection onto the weights that an architecture allows commutes with the orthogonal projection onto the weights that a group leaves unchanged."
axis: architecture
source: "[[nordenfors2025optimization]]"
locator: "Definition 3.2 and Lemma 3.3"
uses: ["[[Equivariant layers of an admissible architecture]]"]
review: draft
---

In the setting of [[Equivariant layers of an admissible architecture]], let $\Pi_{\mathcal{A}}$ be the orthogonal projection onto the directions of the space $\mathcal{A}$ of admissible weights, and let $\Pi_G$ be the orthogonal projection onto all weights that the group $G$ leaves unchanged, admissible or not. The two projections commute:

$$\Pi_{\mathcal{A}}\,\Pi_G=\Pi_G\,\Pi_{\mathcal{A}} .$$

Equivalently, their product is the orthogonal projection onto the directions of $\mathcal{A}_G$, the equivariant layers of the architecture.

```quote
We say that the compatibility condition is satisfied for a space of admissible maps $\mathcal{L}$ if $\Pi_{\mathcal{L}}$ commutes with the orthogonal projection $\Pi_{G}$ onto $\mathcal{H}_{G}$.
```

> [!notation]
> - $\Pi_{\mathcal{A}}$ — the orthogonal projection onto the directions of the admissible weights. $\Pi_G$ is the one onto the weights that the group leaves unchanged.
> - $G$ — the group that acts on every layer.

## Remarks

- It holds if the group maps admissible weights to admissible weights ([[Admissible layers closed under the group action on the weights]]). Fully connected layers always meet that. So do convolutions with square filters, for quarter turns of the image.
- It fails for convolutions whose filters have a support that the quarter turns do not preserve (Example 3.6 and Appendix B of the source).
