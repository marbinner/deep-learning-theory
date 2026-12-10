---
type: assumption
axis: target
summary: The target is a continuous map between finite-dimensional representations of a compact group that commutes with the group action.
source: "[[yarotsky2022universal]]"
locator: "Section 2.1 and Proposition 2.2"
review: draft
---

The target is a continuous map $f: V \to U$ between finite-dimensional real vector spaces on which a compact group $G$ acts by linear maps $\rho_g$, and it is $G$-equivariant: $f(\rho_g x) = \rho_g f(x)$ for every $g \in G$ and $x \in V$.

```quote
We call a map $f:V\to U$ $\Gamma$-equivariant if $f(R_{\gamma}\mathbf{x})=R_{\gamma}f(\mathbf{x})$ for all $\gamma\in\Gamma$ and $\mathbf{x}\in V$. [...] Let $\Gamma$ be a compact group and $V$ and $U$ two finite-dimensional $\Gamma$-modules. Then, any continuous $\Gamma$-equivariant map $f:V\to U$ can be approximated by $\Gamma$-equivariant maps $\widehat{f}:V\to U$ of the form [...]
```

> [!notation]
> - $V$ — the vector space of inputs: a finite-dimensional real space on which $G$ acts.
> - $U$ — the vector space of outputs, on which $G$ acts in the same way.
> - $\rho_g$ — the linear map by which $g$ acts on $V$ and on $U$; the source writes it `R_\gamma`.
> - $G$ — the group whose action is respected.
> - $g$ — an element of the group $G$.

## Remarks

- The condition is on the target and not on the architecture: the result that holds under it says which maps an equivariant network can approximate, and it does not hold for a target that is not equivariant.
- A target that is invariant is the special case in which the action on $U$ is trivial.
- The source states the condition for a compact group and a finite-dimensional representation, the setting in which the group carries a normalized Haar measure and its continuous representations decompose into irreducibles.
