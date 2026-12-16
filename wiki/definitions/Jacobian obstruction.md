---
type: definition
kind: quantity
summary: "A sum over layers of the contrast between a node's sensitivity to itself and its sensitivity to another node, kept at Layer -k and symmetrized for the two directions."
source: "[[digiovanni2023oversquashing]]"
locator: "Definitions 5.2 and 5.4"
review: draft
---

Let a [[ReLU message-passing network with residual connections|ReLU message-passing network with residual connections]] have depth $L$ on a graph $G$, and let $v \neq u$ be nodes of $G$. For a layer $k \le L$, the **layer-$k$ Jacobian contrast** of $v$ with respect to $u$ is

$$J_k^{(L)}(v,u) := \frac{1}{\operatorname{deg}(v)} \frac{\partial h_v^{(L)}}{\partial h_v^{(k)}} - \frac{1}{\sqrt{\operatorname{deg}(v)\operatorname{deg}(u)}} \frac{\partial h_v^{(L)}}{\partial h_u^{(k)}},$$

and the **Jacobian obstruction** of $v$ with respect to $u$ after $L$ layers is the sum over layers,

$$J_{\mathrm{obs}}^{(L)}(v,u) := \sum_{k=0}^{L} \lVert J_k^{(L)}(v,u) \rVert.$$

Symmetrizing the contrast between the two directions gives

$$\tilde{J}_k^{(L)}(v,u) := \Big(\frac{1}{\operatorname{deg}(v)} \frac{\partial h_v^{(L)}}{\partial h_v^{(k)}} - \frac{1}{\sqrt{\operatorname{deg}(v)\operatorname{deg}(u)}} \frac{\partial h_v^{(L)}}{\partial h_u^{(k)}}\Big) + \Big(\frac{1}{\operatorname{deg}(u)} \frac{\partial h_u^{(L)}}{\partial h_u^{(k)}} - \frac{1}{\sqrt{\operatorname{deg}(v)\operatorname{deg}(u)}} \frac{\partial h_u^{(L)}}{\partial h_v^{(k)}}\Big),$$

and the **symmetric Jacobian obstruction** is $\tilde{J}_{\mathrm{obs}}^{(L)}(v,u) := \sum_{k=0}^{L} \lVert \tilde{J}_k^{(L)}(v,u) \rVert$. A larger obstruction means the representation of $v$ is less sensitive to the information at $u$, and a smaller one means the two nodes communicate better.

> [!notation]
> - $\operatorname{deg}(v)$ — the degree of node $v$ in $G$; the source writes it `d_v`.
> - $J_k^{(L)}(v,u)$ — the layer-$k$ Jacobian contrast of node $v$ with respect to node $u$ after $L$ layers; the source writes it `\mathbf{J}_k^{(m)}(v,u)`.
> - $J_{\mathrm{obs}}^{(L)}(v,u)$ — the Jacobian obstruction of $v$ with respect to $u$ after $L$ layers; the source writes it `\mathsf{O}^{(m)}(v,u)`.
> - $\tilde{J}_k^{(L)}(v,u)$ — the symmetric layer-$k$ Jacobian contrast of $v$ and $u$; the source writes it `\tilde{\mathbf{J}}_k^{(m)}(v,u)`.
> - $\tilde{J}_{\mathrm{obs}}^{(L)}(v,u)$ — the symmetric Jacobian obstruction of $v$ and $u$ after $L$ layers; the source writes it `\tilde{\mathsf{O}}^{(m)}(v,u)`.

```quote
The Jacobian obstruction of node $v$ with respect to node $u$ after $m$ layers is $\mathsf{O}^{(m)}(v,u)=\sum_{k=0}^{m}\|\mathbf{J}_{k}^{(m)}(v,u)\|.$
[...]
The symmetric Jacobian obstruction of nodes $v,u$ after $m$ layers is $\tilde{\mathsf{O}}^{(m)}(v,u)=\sum_{k=0}^{m}\|\tilde{\mathbf{J}}_{k}^{(m)}(v,u)\|.$
```

## Remarks

The source writes the depth as `m`; this note writes it $L$ and translates the obstacle `\mathsf{O}` to $J_{\mathrm{obs}}$ so that the letter $O$ stays the order of growth. The contrast subtracts the cross-node derivative from the same-node derivative, weighted by degrees so that the two terms have the same normalization when $A$ is the degree-normalized adjacency ([[Message-passing network with residual and aggregation weights]]).
