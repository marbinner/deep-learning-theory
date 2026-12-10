---
type: result
kind: proposition
summary: Every continuous map that is equivariant to a compact group between finite-dimensional representations can be approximated uniformly on compact sets by equivariant networks built by averaging a one-hidden-layer network over the group.
rigor: proved
provenance: published
source: "[[yarotsky2022universal]]"
locator: "Proposition 2.2"
assumes: ["[[Equivariant network (definition)]]", "[[Continuous equivariant target between representations of a compact group]]"]
independent-of: [data, initialization, objective, algorithm, regime]
architectures: ["[[Equivariant networks]]"]
review: draft
---

Let $G$ be a compact group, and let $f: V \to U$ be a continuous $G$-equivariant map between finite-dimensional real vector spaces on which $G$ acts by linear maps $\rho_g$, as in [[Continuous equivariant target between representations of a compact group]]. Then for every compact set $K \subset V$ and every $\varepsilon > 0$ there is a $G$-equivariant map $\hat f: V \to U$ of the form
$$\hat f(x) = \int_G \rho_g^{-1}\Bigl(\sum_{j=1}^{m} v_j\,\varphi\bigl(w_j^\top \rho_g x + \beta_j\bigr)\Bigr)\,\mathrm{d}g,$$
with $v_j \in U$, $w_j \in V$, $\beta_j \in \mathbb{R}$ and width $m$, such that $\lVert \hat f(x) - f(x) \rVert \le \varepsilon$ for every $x \in K$. The activation $\varphi$ is any fixed continuous function that is not a polynomial, and the integral is over the normalized Haar measure of $G$.

```quote
Let $\Gamma$ be a compact group and $V$ and $U$ two finite-dimensional $\Gamma$-modules. Then, any continuous $\Gamma$-equivariant map $f:V\to U$ can be approximated by $\Gamma$-equivariant maps $\widehat{f}:V\to U$ of the form $$\widehat{f}(\mathbf{x})=\int_{\Gamma}\sum_{n=1}^{N}R_{\gamma}^{-1}\mathbf{y}_{n}\sigma(l_{n}(R_{\gamma}\mathbf{x})+h_{n})d\gamma,$$ (2.3) with some coefficients $h_{n}\in\mathbb{R}$, linear functionals $l_{n}\in V^{*}$, and vectors $\mathbf{y}_{n}\in U$.
```

> [!notation]
> - $v_j$ — the output vector of unit $j$ in $U$.
> - $\beta_j$ — the bias of unit $j$; the source writes it `h_n`.
> - $\hat f$ — the equivariant map that the construction produces: a group average of a one-hidden-layer network.
> - $\varepsilon$ — the accuracy of the approximation, uniform on the compact set.

## Proof

Proposition 2.2 of [[yarotsky2022universal]]. Take a compact set $K$ and $\varepsilon > 0$, and let the symmetrized set be the union of the images $\rho_g K$ over $g \in G$, which is compact. The universal approximation theorem for a continuous non-polynomial activation gives a one-hidden-layer network within $\varepsilon$ of $f$ on that set, applied to the components of $f$ in a basis of $U$. Its group average $\hat f(x) = \int_G \rho_g^{-1} f_1(\rho_g x)\,\mathrm{d}g$ is equivariant, and the error on $K$ is at most $\varepsilon$ times the largest operator norm of $\rho_g$, which is finite because $G$ is compact and the representation is continuous.

## Remarks

- The approximation is uniform on compact subsets of $V$, not an average over a distribution of inputs, and it is not a bound on the number of units $m$ that a given accuracy needs.
- For a finite group the integral is a finite sum, so the approximating map is a network that can be evaluated exactly; for an infinite group the source says that the integral can be approximated by sampling the group.
- The construction uses a single hidden layer and the group average as its only source of equivariance. It shows what the architecture can represent, not what training finds.
- The source's symbols are translated: its group `\Gamma` is written $G$, its activation `\sigma` is written $\varphi$, its linear functionals `l_n` are written as inner products with $w_j$, and its vectors `\mathbf{y}_n` are written $v_j$.
