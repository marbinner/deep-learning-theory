---
type: assumption
axis: data
summary: A feature takes values in a subspace of dimension at least two, with activations of fixed norm on a sphere or on a locally rich part of one.
source: "[[dalili2026subspace]]"
locator: "Section 3.1, Assumption 1; Section 3.2"
review: draft
---

Fix a feature $i$ with subspace $\mathcal{W}_i \subset \mathbb{R}^d$ of dimension $D_i \ge 2$. Its activations lie on a single-feature slice $\mathcal{M}_i(r) \subseteq \{h \in \mathcal{W}_i : \lVert h \rVert_2 = r\}$ of vectors of norm $r$. For the covering bound, $\mathcal{M}_i(r)$ contains a local angular cap $A_\delta(u_0,\rho)$ around some unit direction $u_0 \in \mathcal{W}_i$, with radius $\rho \in (0,\pi/2)$, where the antipodal angular distance is $\delta(u,v) = \arccos|\langle u,v\rangle|$. For the risk results, $\mathcal{M}_i(r)$ is the full sphere of radius $r$ in $\mathcal{W}_i$, and inputs are drawn uniformly from it. In either case the feature's activation distribution varies over more than one direction of a subspace of dimension at least two.

```quote
To analyze a single feature in isolation, we write $\mathcal{M}_{i}(t)\subseteq\{\boldsymbol{h}\in\mathcal{V}_{i}:\ \|\boldsymbol{h}\|_{2}=t\}$ for the idealized noiseless single-feature slice of feature $i$, consisting of its possible realizations at radius $t>0$. [...] Here the angular ball is $B_{\gamma}(\boldsymbol{u}_{0},\rho):=\{\boldsymbol{u}\in\mathbb{S}^{d-1}:\gamma(\boldsymbol{u},\boldsymbol{u}_{0})\leq\rho\}$, where $\gamma(\boldsymbol{u},\boldsymbol{v}):=\arccos|\langle\boldsymbol{u},\boldsymbol{v}\rangle|$. To lower bound the $k$-dimensional spans needed to cover the feature slice, we apply this local cap. [...] Throughout this subsection, we take $\mathcal{M}_{i}(t)$ to be the full radius-$t$ sphere in $\mathcal{V}_{i}$.
```

> [!notation]
> - $\mathcal{W}_i$ — the subspace in which feature $i$ takes its values.
> - $D_i$ — the dimension of the feature subspace, at least two.
> - $r$ — the norm of an activation on the feature slice.
> - $h$ — an activation vector in the feature slice.
> - $\mathcal{M}_i(r)$ — the slice of activations of feature $i$ with norm $r$.
> - $u_0$ — a unit direction around which the local cap lies.
> - $\rho$ — the angular radius of the local cap.
> - $\delta$ — the angular distance between two unit directions, $\arccos|\langle u,v\rangle|$ for unit directions $u$ and $v$.
> - $u$, $v$ — unit directions in the feature subspace.
> - $A_\delta(u_0,\rho)$ — the angular ball of unit directions $u$ with $\delta(u,u_0)\le\rho$.

## Remarks

The source writes the subspace as `\mathcal{V}_{i}`, its dimension as `d_i`, the slice radius as `t`, and the angular distance as `\gamma`; this page writes $\mathcal{W}_i$, $D_i$, $r$ and $\delta$. The source states in its Section 3 that the feature is irreducible to a smaller dimension under this assumption, and says the results concern a single multi-dimensional feature or a superposition in which its component lies on such a slice.
