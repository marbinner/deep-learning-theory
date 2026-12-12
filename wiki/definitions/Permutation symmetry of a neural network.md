---
type: definition
kind: object
summary: A relabelling of the hidden units of a network, with the adjacent weights reordered, that leaves the function the network computes unchanged.
axis: architecture
source: "[[ainsworth2023git]]"
locator: "Section 2"
review: draft
---

Let $f(x;\theta)$ be a feedforward network of depth $L$ with weight matrices $W^{(l)} \in \mathbb{R}^{m_l \times m_{l-1}}$, biases $b^{(l)} \in \mathbb{R}^{m_l}$ and a pointwise activation $\varphi$. A **permutation symmetry of the network** is a tuple $\varpi = (P^{(1)}, \dots, P^{(L-1)})$ of permutation matrices, one for each hidden layer, which acts on the parameters by

$$W^{(l)} \mapsto P^{(l)} W^{(l)} \bigl(P^{(l-1)}\bigr)^\top, \qquad b^{(l)} \mapsto P^{(l)} b^{(l)}$$

for $l = 1, \dots, L$, with $P^{(0)} = P^{(L)} = I$. The network with the permuted parameters computes the same function as the original, $f(x; \varpi(\theta)) = f(x; \theta)$ for every input $x$, because a pointwise activation commutes with a relabelling of the units.

```quote
Given $\Theta$, we can apply some permutation to the output features of any intermediate layer, $\ell$, of the model, denoted by a permutation matrix ${\bm{P}}\in S_{d}$, [...] $${\bm{z}}_{\ell+1}={\bm{P}}^{\top}{\bm{P}}{\bm{z}}_{\ell+1}={\bm{P}}^{\top}{\bm{P}}\sigma({\bm{W}}_{\ell}{\bm{z}}_{\ell}+{\bm{b}}_{\ell})={\bm{P}}^{\top}\sigma({\bm{P}}{\bm{W}}_{\ell}{\bm{z}}_{\ell}+{\bm{P}}{\bm{b}}_{\ell})$$ for $\sigma$, an element-wise operator. It follows that as long as we reorder the input weights of layer $\ell+1$ according to ${\bm{P}}^{\top}$, we will have a functionally equivalent model. To be precise, if we define $\Theta^{\prime}$ to be identical to $\Theta$ with the exception of $${\bm{W}}_{\ell}^{\prime}={\bm{P}}{\bm{W}}_{\ell},\quad{\bm{b}}_{\ell}^{\prime}={\bm{P}}{\bm{b}}_{\ell},\quad{\bm{W}}_{\ell+1}^{\prime}={\bm{W}}_{\ell+1}{\bm{P}}^{\top},$$ then the two models are functionally equivalent: $f({\bm{x}};\Theta)=f({\bm{x}};\Theta^{\prime})$ for all inputs ${\bm{x}}$. This implies that for any trained weights $\Theta$, there is an entire equivalence class of functionally equivalent weight assignments, not just one such $\Theta$, and convergence to any one specific element of this equivalence class, as opposed to any others, is determined only by random seed.
```

> [!notation]
> - $P^{(l)}$ — the permutation matrix of the units of hidden layer $l$.
> - $\varpi$ — a permutation symmetry of the network: one permutation matrix for each hidden layer.

## Remarks

- The input and the output are not permuted: $P^{(0)} = P^{(L)} = I$. The ordering of the output units is fixed by the labels, and the ordering of the inputs by the data.
- The group of permutation symmetries is finite, of order $m_1! \cdots m_{L-1}!$. It is a subgroup of the symmetries of the loss that [[Symmetries of the loss landscape]] describes; its orbits are finite sets of parameter vectors that compute the same function.
- Only a permutation commutes with every pointwise nonlinearity. A general invertible linear map of the hidden units changes the function unless the activation is linear, which is why the symmetry of a ReLU network is the permutation group and not the general linear group.
- A bias vector transforms with the same $P^{(l)}$ as the weight matrix of its layer. A normalization layer that mixes units, such as batch normalization in training mode, is not invariant under the permutation in the same way; the empirical papers handle this by recomputing its statistics after merging (Appendix A.4 of [[ainsworth2023git]]).
