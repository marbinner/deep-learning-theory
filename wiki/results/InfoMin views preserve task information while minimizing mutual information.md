---
type: result
kind: proposition
summary: For minimal sufficient encoders, views that retain all task information and minimize the information shared between them yield a representation optimal for the task.
rigor: proved
provenance: published
source: "[[tian2020what]]"
locator: "Proposition 3.1"
assumes: ["[[Minimal sufficient view encoder]]", "[[Views contain all task information]]"]
independent-of: [initialization, algorithm]
about: ["[[Contrastive learning theory]]"]
review: draft
---

Let $e_1$ and $e_2$ be minimal sufficient encoders ([[Minimal sufficient view encoder]]) of two views $v_1,v_2$ of input $x$. For a downstream task $\mathcal{T}$ with label $y$, among pairs of views satisfying [[Views contain all task information]], $\mathrm{I}(v_1;y)=\mathrm{I}(v_2;y)=\mathrm{I}(x;y)$, the views

$$(v_1^\star,v_2^\star)=\arg\min_{v_1,v_2} \mathrm{I}(v_1;v_2)$$

are optimal. The representation $z^\star_1$ (or $z^\star_2$) learned by contrastive learning from them is an [[Optimal representation of a task]] for $\mathcal{T}$.

```quote
Suppose $f_{1}$ and $f_{2}$ are minimal sufficient encoders. Given a downstream task $\mathcal{T}$ with label $\mathbf{y}$, the optimal views created from the data $\mathbf{x}$ are $(\mathbf{v_{1}}^{*},\mathbf{v_{2}}^{*})=\argmin_{\mathbf{v_{1}},\mathbf{v_{2}}}I(\mathbf{v_{1}};\mathbf{v_{2}})$, subject to $I(\mathbf{v_{1}};\mathbf{y})=I(\mathbf{v_{2}};\mathbf{y})=I(\mathbf{x};\mathbf{y})$. Given $\mathbf{v_{1}}^{*},\mathbf{v_{2}}^{*}$, the representation $\mathbf{z_{1}^{*}}$ (or $\mathbf{z_{2}^{*}}$) learned by contrastive learning is optimal for $\mathcal{T}$ (Def 3), thanks to the minimality and sufficiency of $f_{1}$ and $f_{2}$.
```

> [!notation]
> - $v$ — a view of the input; $v_1,v_2$ are the two views. The source writes `\mathbf{v_1},\mathbf{v_2}` and `\mathbf{x}`.
> - $\mathrm{I}$ — the mutual information between two random variables, in nats ([[Mutual information]]).
> - $\mathcal{T}$ — the downstream task.
> - $z$ — a representation; $z_1^\star,z_2^\star$ are the representations learned by contrastive learning. The source writes `\mathbf{z_1^{*}},\mathbf{z_2^{*}}`.

## Proof

The proposition is proved in Appendix A.2 of [[tian2020what]] from the definition of minimal sufficient encoders, the mutual-information chain rule and nonnegativity, and the characterization of optimal views in Proposition A.1; Propositions A.2 and A.3 show that the learned representation is sufficient and minimal for $y$.

## Remarks

- The result is conditional on knowing the downstream task: the constraint $\mathrm{I}(v_i;y)=\mathrm{I}(x;y)$ fixes the information the views must share, and minimizing $\mathrm{I}(v_1;v_2)$ then removes only information irrelevant to $y$. Section 3.2 of the source calls the opposite case, $\mathrm{I}(v_1;v_2)<\mathrm{I}(x;y)$, the missing-information regime, in which task-relevant information is discarded by the views and performance degrades.
- The source uses the result as the InfoMin principle: a good set of views shares the minimal information needed for the downstream task; it does not give a way to satisfy the constraint without labels, and the source notes this difficulty in Section 3.2.
