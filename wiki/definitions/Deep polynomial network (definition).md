---
type: definition
kind: object
summary: "A fully connected network without biases whose hidden layers apply the monomial activation z to the power r, computing a homogeneous polynomial map."
axis: architecture
source: "[[kileel2019expressive]]"
locator: "Section 2, Eq. (1)"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

A **deep polynomial network** of depth $L$ with widths $m_0 = d, m_1, \ldots, m_{L-1}, m_L = c$ and activation degree $r \ge 1$ is the map

$$f(x;\theta) = W^{(L)} \rho_r W^{(L-1)} \rho_r \cdots \rho_r W^{(1)} x, \qquad W^{(l)} \in \mathbb{R}^{m_l \times m_{l-1}},$$

where $\rho_r(z) = z^r$ is applied entrywise and there are no bias terms. The parameters are $\theta = (W^{(L)}, \ldots, W^{(1)})$. The map is a homogeneous polynomial of degree $r^{L-1}$ in the input.

```quote
A polynomial network is a function $p_{\theta}:\mathbb{R}^{d_{0}}\rightarrow\mathbb{R}^{d_{h}}$ of the form

$\displaystyle p_{\theta}(x)=W_{h}\rho_{r}W_{h-1}\rho_{r}\ldots\rho_{r}W_{1}x,\quad\,\,W_{i}\in\mathbb{R}^{d_{i}\times d_{i-1}},$

(1)

where the activation $\rho_{r}(z)$ raises all elements of $z$ to the $r$-th power ($r\in\mathbb{N}$). The parameters ${\theta}=(W_{h},\ldots,W_{1})\in\mathbb{R}^{d_{\theta}}$ (with $d_{\theta}=\sum_{i=1}^{h}d_{i}d_{i-1}$) are the network’s weights, and the network’s architecture is encoded by the sequence $\bm{d}=(d_{0},\ldots,d_{h})$ (specifying the depth $h$ and widths $d_{i}$). Clearly, $p_{\theta}$ is a homogeneous polynomial mapping $\mathbb{R}^{d_{0}}\rightarrow\mathbb{R}^{d_{h}}$ of degree $r^{h-1}$, i.e., $p_{\theta}\in\textup{Sym}_{r^{h-1}}(\mathbb{R}^{d_{0}})^{d_{h}}$.
```

> [!notation]
> - $r$ — the activation degree, the exponent in the monomial activation.
> - $\rho_r$ — the monomial activation $z \mapsto z^r$.
> - $c$ — the output dimension $m_L$.
> - $z$ — a scalar input to the monomial activation.

## Remarks

- The source writes the depth as `h`, the widths as `d_i`, the input dimension as `d_0` and the output dimension as `d_h`, and writes the weights as `W_i`. This page uses the wiki's depth $L$, widths $m_l$ with $m_0=d$ and $m_L=c$, and $W^{(l)}$.
- The source calls this simply a polynomial network; the page adds *deep* to distinguish it from a single polynomial layer and from the more general polynomial MLPs with arbitrary polynomial coefficients in [[Polynomial MLP (definition)]].
