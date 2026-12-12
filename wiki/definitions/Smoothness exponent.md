---
type: definition
kind: quantity
summary: The largest order of derivative a function has continuously, read off from its expression in the charts of a manifold.
source: "[[wang2025expressive]]"
locator: "Eq. (3) and Definition 4.5"
review: draft
---

For a function $f^\star$ on a compact set in the ambient space $\mathbb{R}^D$, its **smoothness exponent** $\kappa(f^\star)$ is the largest order $r$ with $f^\star$ in the class $\mathcal{C}^r$: the largest number of derivatives that exist and are continuous on the set,

$$\kappa(f^\star) := \sup\{r \in \mathbb{N} : f^\star \in \mathcal{C}^r\}.$$

For a function on a compact smooth manifold $\mathcal{M}$, its smoothness is read off from any smooth atlas of charts $(U_a, \psi_a)$ as the infimum over the charts $a$ of the smoothness of $f^\star$ composed with the chart map: the smoothness of the worst chart, so that the value is well defined. The exponent is infinite for a function with derivatives of every order.

> [!notation]
> - $\kappa(f^\star)$ — the smoothness exponent of the target $f^\star$: the largest order of derivative of $f^\star$ that is continuous, $\kappa(f^\star) := \sup\{r \in \mathbb{N} : f^\star \in \mathcal{C}^r\}$.
> - $D$ — the ambient dimension: the dimension of the space $\mathbb{R}^D$ in which the manifold is embedded.
> - $\mathcal{C}^r$ — the class of functions with $r$ continuous derivatives, as the [[Target with bounded derivatives up to order s]] assumption uses it.
> - $r$ — the order of the derivatives of the class $\mathcal{C}^r$, a positive integer.
> - $\mathcal{M}$ — the compact smooth manifold on which the function is defined.
> - $U_a$ — a chart of the smooth atlas of the manifold: the open set on which its coordinate map is defined.
> - $\psi_a$ — the coordinate map of the chart $U_a$: the source writes it `\phi`, which this wiki renames because $\varphi$ is the activation function.
> - $a$ — the index of a chart of the atlas.

```quote
$$\kappa(f):=\sup\{K\in\mathbb{N}:f\in\mathcal{C}^{K}(\Omega)\}.$$ [...] Let a function $f:\mathcal{M}\to\mathbb{R}$, and $\{(U_{\alpha},\phi_{\alpha})\}_{\alpha\in\mathcal{A}}$ be a smooth atlas of $\mathcal{M}$. Its smoothness $\kappa(f)$ is defined by $\kappa(f):=\inf_{\alpha\in\mathcal{A}}\kappa(f\circ\phi_{\alpha}^{-1})$, where the smoothness of each $f\circ\phi_{\alpha}^{-1}$ is defined as Equation (3).
```

## Remarks

- The source writes the target as `f` and the derivative order as `K`; here the target is $f^\star$, the target function, because $f$ is the output of a model throughout this wiki, and the order is $r$ because $K$ is a kernel. The source writes the coordinate map as `\phi`; here it is $\varphi$, the wiki's spelling.
- The exponent is the smoothness that the approximation rates of [[Approximation rates]] measure; [[wang2025expressive]] use it for the local smoothness of the target on each chart, $\kappa(f^\star|_{U_i})$, and for the smoothness of the chart maps themselves, $\kappa(\varphi_i)$.
- For a target on a manifold the smoothness is a property of the charts as much as of the target: the same $f^\star$ can have different exponents on different charts, and the infimum over the atlas is the conservative reading. A target that is smooth inside each piece of a partition but not across its borders has a low exponent, which is the situation the [[Compositional functions|compositional-sparsity]] class of [[wang2025expressive]] exploits.