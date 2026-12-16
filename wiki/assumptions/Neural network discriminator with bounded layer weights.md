---
type: assumption
summary: The discriminator is a depth L feed-forward scalar network with continuous non-decreasing Lipschitz activations and layer weight matrices of bounded Frobenius norm.
axis: architecture
source: "[[ji2018minimax]]"
locator: "Section 2.1, Eq. (4), Eq. (5), Assumption 1"
review: draft
---

The discriminator class $\mathcal{F}_{nn}$ consists of depth $L$ feed-forward networks of the form

$$f(x) = w_L^\top \varphi_{L-1}\bigl(W^{(L-1)} \cdots \varphi_1(W^{(1)} x)\bigr),$$

with no bias vectors, where the activation $\varphi_l$ of layer $l$ is continuous, non-decreasing, satisfies $\varphi_l(0) \ge 0$ and is $J_l$-Lipschitz, and the parameters lie in the set $\mathcal{W}_F$:

$$\lVert W^{(l)} \rVert_{\mathrm{F}} \le M_F(l) \quad (l=1,\dots,L-1), \qquad \lVert w_L \rVert \le M_F(L).$$

```quote
#### Assumption 1 .
All activation functions $\sigma_{i}(\cdot)$ for $i=1,2,...,d-1$ satisfy
- •
$\sigma_{i}(\cdot)$ is continuous and non-decreasing and $\sigma_{i}(0)\geq 0$.
- •
$\sigma_{i}(\cdot)$ is $L_{i}$-Lipschitz, where $L_{i}>0$.
[...]
As shown in [2], the practical training of GANs is conducted over neural networks with parameters lying in a compact space. Thus, we consider the following two compact parameter sets as taken in [5, 8, 22, 24],
[...]
$\displaystyle\mathcal{W}_{F}:$
$\displaystyle=\prod_{i=1}^{d-1}\left\{\mathbf{W}_{i}\in\mathbb{R}^{n_{i}\times n_{i+1}}:\|\mathbf{W}_{i}\|_{F}\leq M_{F}(i)\right\}\times\left\{\mathbf{w}_{d}\in\mathbb{R}^{n_{d}}:\|\mathbf{w}_{d}\|\leq M_{F}(d)\right\}.$
```

> [!notation]
> - $\mathcal{W}_F$ — the compact parameter set of weight matrices with bounded Frobenius norms.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.
> - $F$ — the label of the compact parameter set $\mathcal{W}_F$ and of the layer-norm bound $M_F(l)$.
> - $M_F(l)$ — the bound on the Frobenius norm of layer $l$'s weight matrix or output weight vector.
> - $J_l$ — the Lipschitz constant of $\varphi_l$; the source writes it $L_l$.

## Remarks

- The source writes the depth as `d`, the input dimension as `h`, the weight matrices as `\mathbf{W}_i`, the output weights as `\mathbf{w}_d`, the Lipschitz constants as `L_i`, and the layer norm bounds as `M_F(i)`. This note uses $L$, $d$, $W^{(l)}$, $w_L$, $J_l$, and $M_F(l)$ to match the wiki's notation.
- The source also assumes a lower slope bound in its Assumption 2 for the general activation results; this note records Assumption 1 and the Frobenius parameter set, which are what the ReLU specialization used here needs.
