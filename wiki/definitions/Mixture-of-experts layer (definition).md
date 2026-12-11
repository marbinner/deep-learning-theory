---
type: definition
kind: object
axis: architecture
summary: A layer of E experts, each a dense feed-forward network, whose output is the router-score-weighted sum of the top-K expert outputs, with K experts activated per input.
source: "[[wang2025expressive]]"
locator: "Section 3.1, MoE components and MoE operation"
review: draft
---

A **mixture-of-experts layer** takes an input $x \in \mathbb{R}^{d_{\mathrm{in}}}$ and computes

$$\Psi(x) = \sum_{k \in \mathcal{K}(x)} \alpha_k(x)\, f^{(k)}(x), \qquad \mathcal{K}(x) = \arg\mathrm{TopK}\bigl(g(x)\bigr),$$

where $f^{(1)}, \ldots, f^{(E)}$ are the $E$ **experts**, each a dense feed-forward ReLU network, and $g(x) = W_{\mathrm{R}} x$ is the **gating function**: a linear map to $E$ **routing scores**. The set $\mathcal{K}(x)$ holds the indices of the $K$ experts with the largest scores; the weights are the softmax of the scores over those experts, $\alpha_k(x) = \exp(g_k(x)) \,/\, \sum_{j \in \mathcal{K}(x)} \exp(g_j(x))$. Only the $K$ selected experts are computed, and [[wang2025expressive]] states its results with $K = 1$, the extension to arbitrary $K \le E$ being straightforward (Section 3.1). The source stacks $L$ such layers into the class $\mathcal{H}_{l,m}^{L,E}$ of depth-$L$ networks of MoE layers, each with a linear gate and $E$ experts that are $l$-layer, $m$-width dense ReLU networks (Section 3.1, Eq. (1)).

> [!notation]
> - $E$ — the number of experts of a mixture-of-experts layer.
> - $g$ — the gating function of the layer: the linear map from the input to the routing scores.
> - $\alpha_k$ — the routing weight the layer gives the output of expert $k$ for the input.
> - $\mathcal{K}(x)$ — the set of experts the layer selects for the input $x$: the indices of the $K$ largest routing scores.
> - $\Psi$ — the function the layer computes.
> - $d_{\mathrm{in}}$ — the input dimension of the layer: the dimension of the vector the layer takes.
> - $D$ — the ambient dimension: the dimension of the space $\mathbb{R}^D$ in which the manifold is embedded.
> - $W_{\mathrm{R}}$ — the weight matrix of the gating function, in $\mathbb{R}^{E \times d_{\mathrm{in}}}$: the source writes it `\bm{W}_{R}` with a letter subscript, which this wiki sets upright because a letter subscript would read as an index.
> - $\mathrm{TopK}$ — the command that returns the indices of the $K$ largest entries of a vector.

```quote
An MoE layer consists of two primary components: [...] Expert networks: A collection of $E$ expert networks, each implemented as a dense feedforward ReLU neural network: $f^{(1)},\cdots,f^{(E)}:\mathbb{R}^{d_{\text{in}}}\to\mathbb{R}^{d_{\text{out}}}.$ [...] Gating network: A gating function $g:\mathbb{R}^{d_{\text{in}}}\to\mathbb{R}^{E}$. [...] In most existing MoE models [...], $g$ is linear due to its simplicity and empirical effectiveness: $g(\bm{x})=\bm{W}_{R}\bm{x}$, where $\bm{W}_{R}\in\mathbb{R}^{E\times d_{\text{in}}}$. [...] Expert selection. The gating network computes routing scores $g(\bm{x})\in\mathbb{R}^{E}$, and selects the top-$K$ experts with the highest scores: $$\mathcal{K}:=\arg{\rm TopK}(g(\bm{x})),$$ [...] Expert computation and aggregation. [...] The final output is a weighted combination: $$\bm{y}=\sum_{k\in\mathcal{K}}\alpha_{k}(\bm{x})f^{(k)}(\bm{x}),$$ where the weight are defined via $\alpha_{k}(\bm{x})=\frac{\exp(g_{k}(\bm{x}))}{\sum_{j\in\mathcal{K}}\exp(g_{j}(\bm{x}))}$. [...] Notably, only $K$ expert networks are activated per input. Without loss of generality, we focus throughout this paper on the case $K=1$, as the extension to arbitrary $K\leqslant E$ is straightforward.
```

## Remarks

- The source writes the ambient and input dimension as `D` and `d_{\text{in}}`; here they are $D$ and $d_{\mathrm{in}}$, and the wiki's $d$ stays the input dimension of the statement that uses the layer. The source writes the selection command as `\rm TopK`; here it is upright $\mathrm{TopK}$.
- The source's Theorems 4.8 and 5.2 use $K$ as the count of selected experts; the wiki's $K$ is a kernel, so the statements that use this layer name the count in their own text rather than in a formula.
- This is the layer the two expressivity results on this page are stated for: the experts of [[wang2025expressive]] are 3-layer dense networks, and the layer of [[riquelme2021scaling]] and [[dai2022stablemoe]] is the position-wise feed-forward network of a transformer with this gating. The routing rules of the layer are the routing catalogue's: [[Sparsely-gated mixture of experts]] is its token-choice form with $K$ small, and [[Switch routing]] is its $K = 1$ form.
- [[riquelme2021scaling]] present the same layer as a weighted sum of expert outputs and note that as defined it is still a dense network: it becomes sparse, with parameters that scale super-linearly in compute, only when the routing function is restricted to $k \ll E$ non-zero weights per input.
- The definition fixes the architecture class. Which experts the router sends each input to, and what the router learns, a result says separately.