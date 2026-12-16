---
type: result
summary: "For a message-passing network with normalized adjacency and aggregation coefficient below one, sensitivity between nodes at distance r decays exponentially in r under a degree condition, with an explicit dependence on width."
rigor: proved
kind: theorem
provenance: published
source: "[[digiovanni2023oversquashing]]"
locator: "Theorem 4.1"
assumes: ["[[Message-passing network with residual and aggregation weights]]", "[[Layer count comparable to graph distance]]"]
independent-of: [data, target, initialization, objective, algorithm]
shows: ["[[Oversquashing (definition)]]"]
architectures: ["[[Graph neural networks]]"]
about: ["[[Information flow across graph bottlenecks]]"]
review: draft
---

Let a [[Message-passing network with residual and aggregation weights|message-passing network with residual and aggregation weights]] have graph shift operator $A = D^{-1/2} A_0 D^{-1/2}$, where $A_0$ is the adjacency matrix of $G$ and $D$ its degree matrix, aggregation weight $c_{\mathrm{a}} \le 1$, width $m$, activation $\varphi$ with Lipschitz constant $c_{\varphi}$, and maximal absolute weight entry $\omega$. Let $v$ and $u$ be nodes at graph distance $r$, let $\operatorname{deg}_{\min}(G)$ be the minimum degree of $G$, and let $\gamma_{r+k}(v,u)$ be the number of walks from $v$ to $u$ of length at most $r+k$. The network is evaluated after $r+k$ layers, with $0 \le k < r$, in the shallow-diameter regime ([[Layer count comparable to graph distance]]). For every integer $k$ with $0 \le k < r$ there is a constant $C_k > 0$ independent of $r$ and of $G$ such that

$$\left\lVert \frac{\partial h_v^{(r+k)}}{\partial h_u^{(0)}} \right\rVert_{L_1} \le C_k\, \gamma_{r+k}(v,u) \Big(\frac{2 c_{\varphi} \omega m}{\operatorname{deg}_{\min}(G)}\Big)^{r}.$$

If $2 c_{\varphi} \omega m < \operatorname{deg}_{\min}(G)$, the bound decays exponentially with the distance $r$ on graphs with few walks between the two nodes, so a network whose depth is comparable to the distance between nodes has a Jacobian that becomes small with that distance.

> [!notation]
> - $D$ — the degree matrix of $G$, diagonal with the node degrees.
> - $r$ — the graph distance between two nodes of $G$.
> - $\operatorname{deg}_{\min}(G)$ — the minimum degree of $G$; the source writes it `d_{\mathrm{min}}`.
> - $\gamma_{r+k}(v,u)$ — the number of walks from $v$ to $u$ of length at most $r+k$; the source writes the count as `\gamma_{\ell}(v,u)` with `\ell` the maximum length.
> - $C_k$ — a positive constant independent of $r$ and of the graph.
> - $\omega$ — the maximal absolute entry over all weight matrices; the source writes it `w`.
> - $c_{\varphi}$ — the Lipschitz constant of the activation $\varphi$; the source writes it `c_{\sigma}`.

```quote
Given an $\mathsf{MPNN}$ as in Eq. (2), with $c_{\mathsf{a}}\leq 1$, let $v,u\in\mathsf{V}$ be at distance $r$. Let $c_{\sigma}$ be the Lipschitz constant of $\sigma$, $w$ the maximal entry-value over all weight matrices, $d_{\mathrm{min}}$ the minimal degree of $\mathsf{G}$, and $\gamma_{\ell}(v,u)$ the number of walks from $v$ to $u$ of maximal length $\ell$. For any $0\leq k<r$, there exists $C_{k}>0$ independent of $r$ and of the graph, such that
$$\left\|\frac{\partial\mathbf{h}_{v}^{(r+k)}}{\partial\mathbf{h}_{u}^{(0)}}\right\|_{L_{1}}\leq C_{k}\gamma_{r+k}(v,u)\Big(\frac{2c_{\sigma}wp}{d_{\mathrm{min}}}\Big)^{r}.$$
(4)
```

## Proof

The source proves a sharper version in Appendix C (Theorem C.1) and derives this theorem from it. It expands the $r+k$-layer Jacobian by the chain rule into products along walks, bounds the derivative of each layer by the Lipschitz constant, weight entry and number of terms, and uses the degree normalization of $A = D^{-1/2} A_0 D^{-1/2}$ to replace the reciprocal degrees of the walk by a power of the minimum degree.

## Remarks

The source writes the width as `p`, the depth as `m`, the activation as `\sigma` and the minimum degree as `d_{\mathrm{min}}`; this note uses the wiki's $m$, $L$, $\varphi$ and $\operatorname{deg}_{\min}(G)$. The theorem is the shallow-depth regime: the number of layers is $r+k$, comparable to the distance $r$. It shows why making the width larger slows the decay of the factor $2 c_{\varphi} \omega m / \operatorname{deg}_{\min}(G)$ but leaves the graph distance, degrees and walk count in control. When the factor exceeds one the upper bound does not itself give decay, and the source notes that increasing the model term raises sensitivity everywhere, so nodes at shorter distances still have larger average sensitivity.
