---
type: assumption
summary: The enforced class of functions keeps a fraction of the ambient set of transformations to within an allowed error; the condition is on the class, and the source's bounds hold for any data distribution.
axis: architecture
source: "[[petrache2023approximation]]"
locator: "Section 3.2, the epsilon-stabilizer, and the classes C_{epsilon,lambda}"
review: draft
---

A set $G$ of transformations acts on the inputs and on the labels, bijectively on each, and need not be a group. The **equivariance error** $\mathrm{ee}$ of a function $\mathsf{f}$ of the class under a transformation $\tau$ of $G$ is the supremum distance between the transformed function and the function itself,

$$\mathrm{ee}(\mathsf{f}, \tau) = \lVert \tau \cdot \mathsf{f} - \mathsf{f} \rVert_\infty,$$

and $\mathrm{Stab}(\mathsf{f})$ at an allowed error $\varepsilon_{\mathrm{eq}}$ is the set of transformations whose equivariance error on $\mathsf{f}$ is at most $\varepsilon_{\mathrm{eq}}$. The **enforced symmetry keeps a fraction of the group** when the class-level stabilizer $\mathrm{Stab}_{\varepsilon_{\mathrm{eq}}}$, the transformations that hold to within the error on *every* function of the class, keeps at least a fraction $\sigma_{\mathrm{sym}}$ of $G$: this is the condition that puts the class in the family of model classes the source bounds over, indexed by the allowed error and the fraction, and it is a condition on the enforced class and not on the data. A fraction $\sigma_{\mathrm{sym}} = 1$ with $\varepsilon_{\mathrm{eq}} = 0$ is exact equivariance of the class, and a smaller fraction is a partial or approximate symmetry the class enforces.

```quote
Error to equivariance function. [...] $\mathsf{ee}:\mathcal{F}\times G\to[0,+\infty),\quad\mathsf{ee}(f,g)=\|g\cdot f-f\|_{\infty}$. [...] The crucial property here is that $\mathsf{ee}(f,g)=0$ iff $g\cdot f=f$. [...] We consider the general case where the underlying transformations on $(X,Y)$ still have a common label set $G$ and are assumed to be bijective over $\mathcal{X}$ and $\mathcal{Y}$, but don’t necessarily form a group. For $\epsilon>0$ and $f\in\mathcal{F}$ we consider the $\epsilon$-stabilizer [...] $$\mathsf{Stab}_{\epsilon}(f):=\{g\in G:\ \mathsf{ee}(f,g)\leq\epsilon\}.$$ [...] $$\mathsf{Stab}_{\epsilon}=\mathsf{Stab}_{\epsilon}(\mathcal{F}):=\bigcap_{f\in\mathcal{F}}\mathsf{Stab}_{\epsilon}(f).$$ [...] $$\mathcal{C}_{\epsilon,\lambda}:=\left\{\mathcal{F}\subset\mathcal{M}^{\prime}:\ \mathsf{Dens}(\epsilon)=\frac{|\mathsf{Stab}_{\epsilon}(\mathcal{F})|}{|G|}\geq\lambda\right\}.$$ [...] The most interesting parameter in the above definition of $\mathcal{C}_{\epsilon,\lambda}$ is $\lambda$, which actually bounds from below the "amount of prescribed symmetries" for our models.
```

> [!notation]
> - $G$ — the set of transformations of the inputs and of the labels; a group when $\varepsilon_{\mathrm{eq}} = 0$, and in general not.
> - $\mathrm{ee}$ — the equivariance error of a function under a transformation: the supremum distance between the transformed function and the function itself.
> - $\mathsf{f}$ — a function of the class: the object whose equivariance error is measured.
> - $\mathrm{Stab}_{\varepsilon_{\mathrm{eq}}}$ — the set of transformations whose equivariance error on the class is at most $\varepsilon_{\mathrm{eq}}$; for $\varepsilon_{\mathrm{eq}} = 0$ it is a subgroup.
> - $\tau$ — a single transformation of $G$: one of the maps the set of transformations holds.
> - $\varepsilon_{\mathrm{eq}}$ — the equivariance error the enforced symmetry allows, written by the source with the plain epsilon of its own notation.
> - $\sigma_{\mathrm{sym}}$ — the fraction of the group the enforced symmetry keeps, written $\lambda$ by the source.

## Remarks

- The condition is on the enforced class and not on the data: the source's bounds hold for any data distribution, "not affected by whether the data distribution is $G$-equivariant or not", and require no symmetry of the data at all. The data's symmetry enters only through the approximation error, and what [[Approximate equivariance and sample size]] asks is at which sample size the enforced fraction should match the symmetry the data carry.
- The equivariance error is a supremum over the whole space of input–label pairs (equation B.1 of the source), so a class whose symmetry holds only on most of its inputs still has a large equivariance error; the condition is worst-case, not typical-case.
- $\mathrm{Stab}(\mathsf{f})$ at $\varepsilon_{\mathrm{eq}} = 0$ is always a subgroup, so exact equivariance is the case $\varepsilon_{\mathrm{eq}} = 0$ of this condition and nothing more; the source uses one machinery for both.
- [[Group-invariant target]] is the exact case: it asks that every transformation leave the target unchanged, which is this condition with $\varepsilon_{\mathrm{eq}} = 0$ and $\sigma_{\mathrm{sym}} = 1$. [[Approximate invariance in Wasserstein distance]] is another relaxation of it, on the distribution of the inputs rather than on a function.
