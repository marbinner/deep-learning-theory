---
type: result
summary: "In a message-passing network with residual and aggregation weights, the sensitivity of a node's representation to another node's input is at most a model term (c_phi omega m)^L times a power of the message-passing matrix."
rigor: proved
kind: theorem
provenance: published
source: "[[digiovanni2023oversquashing]]"
locator: "Theorem 3.2"
assumes: ["[[Message-passing network with residual and aggregation weights]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
uses: ["[[Message-passing matrix]]"]
shows: ["[[Oversquashing (definition)]]"]
architectures: ["[[Graph neural networks]]"]
about: ["[[Information flow across graph bottlenecks]]"]
review: draft
---

Let $G$ be a finite undirected connected graph with $N$ nodes and let a [[Message-passing network with residual and aggregation weights|message-passing network with residual and aggregation weights]] have width $m$, depth $L$, pointwise activation $\varphi$ with Lipschitz constant $c_{\varphi}$, and let $\omega$ be the maximal absolute entry over all of its weight matrices. Let $S_{\mathrm{r},\mathrm{a}} = c_{\mathrm{r}} I + c_{\mathrm{a}} A$ be its [[Message-passing matrix]]. Then for any two nodes $v$ and $u$,

$$\left\lVert \frac{\partial h_v^{(L)}}{\partial h_u^{(0)}} \right\rVert_{L_1} \le (c_{\varphi} \omega m)^L\, (S_{\mathrm{r},\mathrm{a}}^L)_{vu}.$$

Thus the width enters the sensitivity through the factor $c_{\varphi} \omega m$ raised to the depth, while the graph enters only through the $(v,u)$ entry of the $L$-th power of the message-passing matrix; a wider network can compensate for an exponentially small entry of that power, but its sensitivity grows for every pair of nodes.

> [!notation]
> - $\omega$ — the maximal absolute entry over all weight matrices; the source writes it `w`.
> - $c_{\varphi}$ — the Lipschitz constant of the activation $\varphi$; the source writes it `c_{\sigma}`.

```quote
Consider an $\mathsf{MPNN}$ as in Eq. (2) for $m$ layers, with $c_{\sigma}$ the Lipschitz constant of the nonlinearity $\sigma$ and $w$ the maximal entry-value over all weight matrices. For $v,u\in\mathsf{V}$ and width $p$, we have
$$\left\|\frac{\partial\mathbf{h}_{v}^{(m)}}{\partial\mathbf{h}_{u}^{(0)}}\right\|_{L_{1}}\leq(\underbrace{\vphantom{\boldsymbol{\mathsf{S}}_{\mathsf{r},\mathsf{a}}^{m}}c_{\sigma}wp}_{\mathrm{model}})^{m}\underbrace{(\boldsymbol{\mathsf{S}}_{\mathsf{r},\mathsf{a}}^{m})_{vu}}_{\mathrm{topology}},$$
(3)
with $\boldsymbol{\mathsf{S}}_{\mathsf{r},\mathsf{a}}^{m}$ the $m^{th}$-power of $\boldsymbol{\mathsf{S}}_{\mathsf{r},\mathsf{a}}$ introduced in Definition 3.1.
```

## Proof

The source proves the theorem in Appendix B by unrolling the layer recursion of Eq. (2) and applying the chain rule: each layer contributes the Lipschitz constant of the pointwise activation and the maximal weight entry, and the sum over neighbors is collected into multiplication by the message-passing matrix, so after $L$ layers the Jacobian is bounded by $(c_{\varphi} \omega m)^L$ times the $(v,u)$ entry of $S_{\mathrm{r},\mathrm{a}}^L$.

## Remarks

The source writes the width as `p`, the depth as `m`, the activation as `\sigma` and the maximal weight entry as `w`; this note writes them $m$, $L$, $\varphi$ and $\omega$ in the wiki's notation. The bound is a worst-case upper bound over all weights with the given maximal entry: it says width can mitigate over-squashing when the topology term decays exponentially in the depth, not that training finds weights that use the extra width, and the source notes that increasing the model term may worsen generalization by overfitting. Because the factor is global, it increases the sensitivity of nearby and distant node pairs alike.
