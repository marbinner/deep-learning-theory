---
type: assumption
summary: The message and update functions of a message-passing neural network are differentiable, and the absolute value of the derivative of each is bounded by a fixed number at every layer.
axis: architecture
source: "[[topping2022understanding]]"
locator: "Lemma 1"
review: draft
---

In a [[Message-passing GNN|message-passing neural network]], the message functions $\psi_l$ and the update functions of every layer $l$ are differentiable, and there are numbers $\alpha$ and $\beta$ such that the absolute value of the gradient of each update function is at most $\alpha$ and the absolute value of the gradient of each message function is at most $\beta$, at every layer up to the depth considered.

> [!notation]
> - $\psi_l$ — the message function of layer $l$, as in [[Message-passing GNN]]. The source writes the update function of layer $l$ with the letter it reserves the activation function for, so this note names it in words.
> - $\alpha$ — the bound on the absolute gradient of an update function.
> - $\beta$ — the bound on the absolute gradient of a message function.
> - $r$ — the problem radius: the range of interaction between nodes that a task requires, counted in hops. The source writes it `r`.

```quote
Assume an MPNN as in equation 1. Let $i,s\in V$ with $s\in S_{r+1}(i)$. If $\lvert\nabla\phi_{\ell}\rvert\leq\alpha$ and $\lvert\nabla\psi_{\ell}\rvert\leq\beta$ for $0\leq\ell\leq r$, then
```

## Remarks

The source writes the layer index as $\ell$ and states the bounds for the layers $0$ to $r$ of its Lemma 1; this wiki uses $l$ for the layer, as in [[Message-passing GNN]]. The bounds are on the gradients of the two functions of each layer, not on the weights of the network, and they are what makes the sensitivity of a node's representation to a distant feature a product of the adjacency powers and the bounds $\alpha$ and $\beta$ ([[The dependence on a distant feature decays with a power of the adjacency]]). Since $\alpha$ and $\beta$ bound the gradient of each function at every layer, the assumption rules out message and update functions whose gradient grows with the input.