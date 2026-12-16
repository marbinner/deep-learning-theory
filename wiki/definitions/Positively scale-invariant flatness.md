---
type: definition
kind: quantity
summary: A flatness measure of a ReLU network defined on the vector of basis path values, which is invariant to positive rescaling of hidden neurons.
aliases: [PSI-flatness]
source: "[[yi2019positively]]"
locator: "Definition 4.1"
about: ["[[Flat minima]]"]
review: draft
---

Let $v$ be the vector of basis path values of a ReLU network, a set of quantities that is invariant to positive rescaling of hidden neurons and that determines the network output. For a non-negative loss function $\mathcal{L}$ on the network output and a radius $\varepsilon > 0$, the **positively scale-invariant flatness** (PSI-flatness) of $v$ is one of three quantities:

$$F_{\mathrm{PSI},\varepsilon}(v) = \frac{\max_{v' : \lVert v' - v \rVert_2 \le \varepsilon} \bigl(\mathcal{L}(v') - \mathcal{L}(v)\bigr)}{1 + \mathcal{L}(v)},$$

$$F_{\mathrm{PSI},\mathrm{tr}}(v) = \operatorname{tr}\bigl(\nabla_v^2 \mathcal{L}(v)\bigr), \qquad F_{\mathrm{PSI},\mathrm{exp}}(v) = \bigl|\mathbb{E}_u[\mathcal{L}(v+u)] - \mathcal{L}(v)\bigr|,$$

where $u$ is a random perturbation vector. They are called PSI-$\varepsilon$ flatness, PSI-trace flatness and PSI-expected flatness.

> [!notation]
> - $v$ — the vector of basis path values of a ReLU network.
> - $\varepsilon$ — the radius of the Euclidean ball around $v$.
> - $u$ — a random perturbation vector.
> - $F_{\mathrm{PSI},\varepsilon}$ — the PSI-$\varepsilon$ flatness.
> - $F_{\mathrm{PSI},\mathrm{tr}}$ — the PSI-trace flatness.
> - $F_{\mathrm{PSI},\mathrm{exp}}$ — the PSI-expected flatness.

```quote
Representing ReLU NN by values of basis paths as $f_{v}$. Let $B_{2}(v,\varepsilon)$ be an Euclidean ball centered on a minimum $v$ with radius $\varepsilon$. Then, for a non-negative valued loss function $l(f_{v};x,y)$, the PSI-$\varepsilon$-flatness is defined as

$$F_{\emph{PSI-}\epsilon}(v)=\frac{\mathop{\max}_{v^{\prime}\in B_{2}(v,\varepsilon)}\left(l(v^{\prime})-l(v)\right)}{1+l(v)}.$$

(7)

Meanwhile, PSI-trace flatness $F_{\emph{PSI-Hessian}}(H)$ is $\text{tr}(H)$, where $H$ is the Hessian matrix of $v$. And the PSI-expected flatness $F_{\emph{PSI-expected}}(v,u)$ of $v$ is $|E_{u}[l(v+u)]-l(v)|$, where $l(\cdot)$ is loss function and $u$ is a random vector.
```

## Remarks

- The source uses the symbol $H$ both for the number of hidden nodes and for a Hessian matrix; the definition above writes the number of basis paths as $m-H$ only in the text and avoids the conflict.
- The source proves that the three weight flatness measures it criticizes are not invariant to positive rescaling, and that any measure of the PSI variables is invariant (Theorems 3.2 and 4.1).
