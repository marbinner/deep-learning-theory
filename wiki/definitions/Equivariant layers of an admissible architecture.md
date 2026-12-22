---
type: definition
kind: object
summary: The weights that an architecture allows and that make every linear layer commute with the action of a group on the layers, an affine set inside the space of allowed weights.
source: "[[nordenfors2025optimization]]"
locator: "Sections 2 and 2.2, Eq. (4)"
uses: ["[[Group representation]]"]
review: draft
---

Take a network with $L$ linear layers, each followed by a fixed nonlinearity. Its architecture allows the weights $\theta=(W^{(1)},\dots,W^{(L)})$ to be in an affine space $\mathcal{A}$, the **admissible weights**: all matrices for a fully connected network, or all convolutions with filters of a given shape. Let a group $G$ act on the input, on every hidden layer and on the output by [[Group representation|representations]] $\varrho_0,\dots,\varrho_L$. The group then acts on the weights by

$$(g\cdot\theta)^{(l)}=\varrho_l(g)\,W^{(l)}\,\varrho_{l-1}(g)^{-1},\qquad l=1,\dots,L .$$

The **equivariant layers** of the architecture are the admissible weights that this action does not change:

$$\mathcal{A}_G=\{\theta\in\mathcal{A}:\ g\cdot\theta=\theta\ \text{for every } g\in G\}.$$

```quote
That is, we assume that $G$ is acting also on all hidden spaces $X_{i}$ through representations $\rho_{i}$, where $\rho_{0}=\rho_{X}$ and $\rho_{L}=\rho_{Y}$, and constrain each layer $A_{i}$ to be equivariant: i.e., we choose $A_{i}$ to lie in the space $\Homm_{G}(X_{i},X_{i+1})$ of equivariant maps.
```

> [!notation]
> - $\mathcal{A}$ — the affine space of weights that the architecture allows. $\mathcal{A}_G$ is its equivariant part: the admissible weights that the group does not change.
> - $G$ — the group that acts on every layer.
> - $g$ — an element of $G$. The weights $\theta$ after its action are written $g\cdot\theta$.
> - $\varrho_l$ — the representation of the group on the activations of layer $l$; $l=0$ is the input.

## Remarks

- If the nonlinearities also commute with the group, every network in $\mathcal{A}_G$ computes an equivariant function. The converse fails: a network can compute an equivariant function with weights outside $\mathcal{A}_G$.
- **An example.** Let the group exchange the two coordinates of the input of a linear model $w_1x_1+w_2x_2$ and leave the output alone. The equivariant weights are those with $w_1=w_2$.
- Biases fit into this form when a constant coordinate is added to every layer (Appendix A of the source).
- The choice of the representations on the hidden layers is free, and $\mathcal{A}_G$ depends on it.
- [[Equivariant network (definition)]] is the corresponding property of a network as a whole.
