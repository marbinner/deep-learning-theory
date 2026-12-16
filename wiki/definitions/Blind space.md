---
type: definition
kind: object
summary: The blind space of an intervention family on a mechanism class is the set of hypotheses that vanish on every reachable state; the resolving preorder orders families by containment of their blind spaces.
source: "[[kadu2026what]]"
locator: "Section 2, Definition 1"
review: draft
---

Let $Q$ be an intervention family with reachable set $\mathcal{R}_Q$ in a [[Patching chart|patching chart]], and let $\mathcal{M}$ be a mechanism class of hypotheses $h$. The **blind space** of $Q$ on $\mathcal{M}$ is the kernel

$$N(Q,\mathcal{M}) := \ker\bigl(\mathrm{Res}_Q|_{\mathcal{M}}\bigr)$$

of the evidence map $\mathrm{Res}_Q : \mathcal{M} \to \mathbb{R}^{\mathcal{R}_Q}$ that restricts each hypothesis to $\mathcal{R}_Q$. Two hypotheses are indistinguishable under $Q$ exactly when their difference lies in $N(Q,\mathcal{M})$. The **resolving preorder** is the relation

$$Q_1 \succeq_{\mathcal{M}} Q_2 \iff N(Q_1,\mathcal{M}) \subseteq N(Q_2,\mathcal{M}),$$

which says that $Q_1$ distinguishes every pair that $Q_2$ distinguishes; two families are incomparable when each distinguishes a pair the other cannot.

```quote
The evidence map $\mathrm{Res}_{Q}:\mathcal{F}\to\mathbb{R}^{R_{Q}}$, $f\mapsto f|_{R_{Q}}$, restricts each hypothesis to the reachable set. Define

$$N(Q,\mathcal{F})=\ker\bigl(\mathrm{Res}_{Q}|_{\mathcal{F}}\bigr),\qquad Q_{1}\succeq_{\mathcal{F}}Q_{2}:\iff N(Q_{1},\mathcal{F})\subseteq N(Q_{2},\mathcal{F}).$$

Two hypotheses are indistinguishable under $Q$ exactly when their difference lies in the blind space $N(Q,\mathcal{F})$. So $Q_{1}\succeq_{\mathcal{F}}Q_{2}$ means that $Q_{1}$ distinguishes every pair that $Q_{2}$ distinguishes. Families are incomparable when each distinguishes a pair the other cannot.
```

> [!notation]
> - $\mathrm{Res}_Q$ — the evidence map that restricts a hypothesis to the reachable set $\mathcal{R}_Q$.
> - $N(Q,\mathcal{M})$ — the blind space of the family $Q$ on the mechanism class $\mathcal{M}$; the source writes `N(Q,\mathcal{F})`.
> - $\succeq_{\mathcal{M}}$ — the resolving preorder between intervention families on $\mathcal{M}$; the source writes `\succeq_{\mathcal{F}}`.

## Remarks

The definition uses only the geometry of the reachable set and the mechanism class, never the readouts, so designs can be compared before an experiment is scored (Section 2). Pooling evidence can only shrink the blind space: $N(Q_1 \cup Q_2, \mathcal{M}) = N(Q_1,\mathcal{M}) \cap N(Q_2,\mathcal{M})$ (Section 2). The source writes hypotheses as `f`, the mechanism class as `\mathcal{F}` and the reachable set as `R_Q`; this note writes $h$, $\mathcal{M}$ and $\mathcal{R}_Q$.
