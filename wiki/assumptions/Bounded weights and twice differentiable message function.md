---
type: assumption
axis: architecture
summary: "The activation and the message function of a message-passing network are twice differentiable with bounded derivatives, and the operator norms of the weight matrices of every layer are bounded."
source: "[[digiovanni2024power]]"
locator: "Theorem 3.2"
review: draft
---

In a [[Message-passing network with residual and aggregation weights|message-passing network with residual and aggregation weights]], the pointwise activation $\varphi$ and the message function $\psi^{(l)}$ of every layer $l$ are twice continuously differentiable, and there are numbers bounding their derivatives: the first and second derivatives of $\varphi$ are bounded by $c_{\mathrm{act}}$, the Jacobian of $\psi^{(l)}$ in each of its arguments by a constant, and its Hessian by $c_{\mathrm{Hess}}$; the operator norms of the residual and aggregation weight matrices of the layer are bounded by $\omega_{\mathrm{r}}$ and by $\mathsf{w}$.

> [!notation]
> - $\psi^{(l)}$ — the message function of layer $l$, applied to the feature of a node and to the feature of one of its neighbours; the source writes it `psi^{(t)}`.
> - $c_{\mathrm{act}}$ — the bound on the first and second derivatives of the activation $\varphi$; the source writes it `c_{\sigma}`.
> - $c_{\mathrm{Hess}}$ — the bound on the Hessian of the message function; the source writes it with the letter it reserves for that function.
> - $\omega_{\mathrm{r}}$ — the bound on the operator norm of the residual weight matrix of the layer; the source writes it upright and bold.
> - $\mathsf{w}$ — the bound on the operator norm of the aggregation weight matrix of the layer; the source writes it upright and bold.

```quote
Consider an MPNN of depth $m$ as in (2), where $\sigma$ and $\psi^{(t)}$ are $\mathcal{C}^{2}$ functions and we denote the bounds on their derivatives and on the norm of the weights as above. [...] We assume that the Hessian of $\psi$ is bounded as $\|\nabla^{2}\psi^{(t)}\|\leq c^{(2)}$. [...] $\|\bm{\Omega}^{(t)}\|\leq\omega,\,\,\|\mathbf{W}^{(t)}\|\leq\mathsf{w},\,\,\|\nabla_{i}\psi^{(t)}\|\leq c_{i},$
```

## Remarks

The source states the bounds on the derivatives of the activation and of the message function, and on the norms of the two weight matrices, as the standing conditions of Theorem 3.2 and writes the layer index `t` where this wiki writes $l$. It notes that for trained networks the weights are finite and bounded, so the conditions are mild, and that they hold for models with a linear message function such as GCN, GraphSAGE and GIN, while a nonlinear message function such as GatedGCN needs in addition the bound $c_{\mathrm{Hess}}$ on its Hessian. The conditions are what lets the second derivatives of the prediction be bounded by a sum of powers of the message-passing matrix, as Theorem 3.2 does.

Where the source uses these bounds for the capacity of a network, the over-squashing measure of Definition 4.2 and Theorems 4.3 and 4.4, it takes the bound on the activation's derivatives to be one, $c_{\mathrm{act}} = 1$, which it says most commonly used nonlinear activations satisfy, and it says the analysis extends to an arbitrary $c_{\mathrm{act}}$ without difficulty. The proxy in the hypothesis of Theorem 4.4 is the one defined under that assumption.