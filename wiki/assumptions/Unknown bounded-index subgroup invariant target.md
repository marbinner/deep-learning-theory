---
type: assumption
summary: "The target is invariant under an unknown subgroup of a known finite group, with bounded index and isotropic draw from the invariant subspace."
axis: target
source: "[[soleymani2026efficient]]"
locator: "Section 4.3"
review: draft
---

Let $G$ be a known finite reference group. The true invariance group is an unknown subgroup $G_0\le G$ such that $|G_0|\ge\kappa|G|$ for some $\kappa\in(0,1]$. The target $f^\star\in\mathcal{H}$ is invariant under $G_0$ and under no larger subgroup, and is drawn isotropically from the subspace of $G_0$-invariant functions in $\mathcal{H}$. In the Sobolev setting, isotropy is defined with respect to the truncated function class of dimension $r=O(\sqrt n)$. Two subgroups that induce the same invariant function class are identified.

```quote
We now extend the previous setting to the case where the invariance group is unknown. Specifically, we assume that there exists an unknown subgroup
$H\subseteq G$ such that the target function $f^{\star}\in\mathcal{H}$ is invariant under $H$ and under no larger subgroup. Here, $G$ denotes a known reference finite group.

More precisely, to ensure that information about the subgroup $H$ is sufficiently present in the target function, we assume that $f^{\star}$ is drawn isotropically from the subspace of $H$-invariant functions within $\mathcal{H}$. In the Sobolev setting, isotropy is defined with respect to the truncated function class of dimension $r\coloneqq\mathcal{O}(\sqrt{n})$.
This assumption rules out pathological target functions for which the underlying symmetry would be statistically undetectable. Moreover, to avoid identifiability issues, we identify any two subgroups that induce the same invariant function class.

[...]

To make this problem tractable, we assume that $H$ has bounded index in $G$, namely that

$\displaystyle|H|\geq\kappa|G|\quad\text{for some }\kappa\in(0,1].$
```

> [!notation]
> - $G$ — the known finite reference group.
> - $G_0$ — the unknown subgroup whose invariance the target has; the source writes it `H`.
> - $\kappa$ — the lower bound on the index fraction $|G_0|/|G|$.
> - $r$ — the dimension of the truncated function class in the Sobolev setting.

## Remarks

- The source writes the unknown subgroup as `H`; this note writes $G_0$, because the wiki uses $H$ for the Hessian.
- The source calls the isotropy assumption necessary for statistical identifiability of the subgroup; it says the assumption is needed only for discovery, not for invariant regression once a subgroup is specified.
