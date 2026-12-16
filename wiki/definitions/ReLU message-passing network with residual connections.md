---
type: definition
kind: object
axis: architecture
summary: "The message-passing network with residual and aggregation weights whose activation is ReLU and whose layer applies one weight matrix to the sum of the node's own feature and its neighbors' aggregate."
source: "[[digiovanni2023oversquashing]]"
locator: "Eq. (7)"
review: draft
---

A **ReLU message-passing network with residual connections** is the [[Message-passing network with residual and aggregation weights|message-passing network with residual and aggregation weights]] whose pointwise activation is the rectified linear unit, so that for $l = 1, \ldots, L$,

$$h_v^{(l)} = \operatorname{ReLU}\Big(W^{(l)}\big(c_{\mathrm{r}} h_v^{(l-1)} + c_{\mathrm{a}} (A h^{(l-1)})_v\big)\Big),$$

where $W^{(l)} \in \mathbb{R}^{m \times m}$ is the weight matrix of layer $l$, $c_{\mathrm{r}}, c_{\mathrm{a}} > 0$ are the residual and aggregation weights, and $A$ is the degree-normalized adjacency matrix of $G$.

> [!notation]
> - $\operatorname{ReLU}$ — the rectified linear unit. The source writes it `\mathsf{ReLU}`.

```quote
We consider a family of $\mathsf{MPNN}$s of the form
$$\mathbf{h}_{v}^{(t)}=\mathsf{ReLU}\Big(\mathbf{W}^{(t)}\Big(c_{\mathsf{r}}\mathbf{h}_{v}^{(t-1)}+c_{\mathsf{a}}(\boldsymbol{\mathsf{A}}\mathbf{h}^{(t-1)})_{v}\Big)\Big).$$
(7)
Similarly to Kawaguchi (2016); Xu et al. (2018), we require the following:
```

## Remarks

The source writes the depth as `m` and the width as `p`; this wiki writes the depth as $L$ and the width as $m$. The layer applies the weight matrix after the residual and aggregation sum, unlike [[Message-passing network with residual and aggregation weights]], whose two matrices act on the two terms separately before the activation.
