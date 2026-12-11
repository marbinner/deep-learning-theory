---
type: assumption
summary: The filters have independent standard normal entries, patches are normalized by the inverse square root of their size, and every layer after the first scales its pre-activation by the square root of two over the width below it.
axis: [architecture, initialization]
source: "[[bietti2019inductive]]"
locator: "Section 2.2"
architectures: ["[[Convolutional networks]]"]
review: draft
---

A convolutional network of depth $L$ reads its input with a patch operator $\Pi^{(k)}$ that is normalized by the inverse square root of the number of positions in a patch, and every filter has independent standard normal entries. With $J_k$ the set of offsets of the patch of layer $k$, the patch of a signal $x$ at a position $u$ is

$$\Pi^{(k)} x[u] = \lvert J_k \rvert^{-1/2} \bigl( x[u+\Delta] \bigr)_{\Delta \in J_k},$$

and the pre-activation of a layer is

$$\tilde a^{(k)}[u] = \begin{cases} W^{(1)} \Pi^{(1)} x[u], & k = 1, \\ \sqrt{\dfrac{2}{m_{k-1}}}\, W^{(k)} \Pi^{(k)} a^{(k-1)}[u], & k = 2, \dots, L, \end{cases}$$

where $W^{(k)} \in \mathbb{R}^{m_k \times m_{k-1} \lvert J_k \rvert}$ has independent standard normal entries, $m_k$ is the number of feature maps of layer $k$, and $a^{(k)} = A^{(k)} \sigma(\tilde a^{(k)})$ applies the activation and the pooling of layer $k$. The first layer is not scaled, and the readout is $f(x) = \sqrt{2/m_L}\, \langle w, a^{(L)} \rangle$ with $w$ of independent standard normal entries.

```quote
$P^{k}x[u]=|S_{k}|^{-1/2}(x[u+v])_{v\in S_{k}}\in{\mathcal{H}}^{|S_{k}|},$ where $S_{k}$ is a finite subset of ${\mathbb{Z}}^{d}$ defining the patch shape (e.g., a 3x3 box). [...] $\tilde{a}^{k}[u]=\begin{cases}W^{1}P^{1}x[u],&\text{ if }k=1,\\ \sqrt{\frac{2}{m_{{k\text{--}1}}}}W^{k}P^{k}{a}^{{k\text{--}1}}[u],&\text{ if }k\in\{2,\dots,n\},\end{cases}$ [...] where $W^{k}\in{\mathbb{R}}^{m_{k}\times m_{{k\text{--}1}}|S_{k}|}$ and $w^{n}\in\ell^{2}({\mathbb{Z}}^{d},{\mathbb{R}}^{m_{n}})$ are initialized with $\mathcal{N}(0,1)$ entries
```

> [!notation]
> - $u$ — a position of the input.
> - $\Delta$ — an offset of a position in a patch.
> - $J_k$ — the set of offsets of the patch of layer $k$.
> - $\Pi^{(k)}$ — the patch operator of layer $k$.
> - $A^{(k)}$ — the pooling operator of layer $k$.
> - $a^{(k)}$ — the activations of layer $k$, after the activation and the pooling.
> - $\tilde a^{(k)}$ — the pre-activation of layer $k$, before the activation.

## Remarks

- The source writes the depth as `n`, the number of feature maps as `m_k`, the patch offsets as `S_k`, and the filters as `W^k`; this note writes the layer index in parentheses as the wiki does, writes the patch offsets as $J_k$, and keeps the depth as $L$.
- The scaling is the convolutional counterpart of the $1/\sqrt{m_{l-1}}$ scaling of [[Gaussian initialization of a fully connected network]], with the factor $2$ of the rectified linear unit. It differs from [[Gaussian filters at initialization]]: the patch operator carries the factor $\lvert J_k \rvert^{-1/2}$, so the pre-activation sums over $m_{k-1}$ feature maps and not over $m_{k-1} \lvert J_k \rvert$ terms, and the first layer is not scaled.
- The source uses linear pooling, whose filter has a scale that grows with the depth, and an anti-aliasing filter at the input; the assumption above is about the initialization and leaves the pooling to the statement that uses it.
