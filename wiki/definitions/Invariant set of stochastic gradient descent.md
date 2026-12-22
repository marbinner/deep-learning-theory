---
type: definition
kind: property
summary: A set of weights that training by stochastic gradient descent never leaves once it is inside, whatever the batches, the batch size and the learning rate.
source: "[[chen2023stochastic]]"
locator: "Definition 3.1"
uses: ["[[Stochastic gradient descent (definition)]]"]
review: draft
---

A set $\mathcal{S}\subseteq\mathbb{R}^p$ of parameters is an **invariant set of stochastic gradient descent** if, for every start $\theta_0\in\mathcal{S}$, every later iterate $\theta_t$ of [[Stochastic gradient descent (definition)|stochastic gradient descent]] is in $\mathcal{S}$, for every batch size $B$, every learning rate $\eta>0$ and every sequence of batches.

```quote
A Borel-measurable set $A\subseteq\mathbb{R}^{d}$ is an invariant set of SGD if given any initialization $\theta^{(0)}\in A$, all future iterates of SGD $\theta^{(t)}$ for $t\geq 0$ are contained within $A$ almost surely, for any batch size $\beta\in\mathbb{N}$, learning rate $\eta>0$, and mini-batches $\{\mathcal{B}^{(t)}\subseteq[n]:t\in\mathbb{N}\}$.
```

> [!notation]
> - $\mathcal{S}$ — a set of parameters that training does not leave.

## Remarks

- **Every single example counts.** Batches of one example are allowed. So for an affine set the definition asks that at every point of $\mathcal{S}$ the gradient of the loss of every single example points along $\mathcal{S}$. The gradient noise then has no part across the set, at any point of the set.
- **It is stronger than being preserved by exact training.** A set can be preserved by the gradient of the average loss and not by the gradient of one batch. This happens when a symmetry of the distribution of the data, and not of every example, holds the set together. [[Gradient flow on the group-averaged loss keeps equivariant layers equivariant]] and [[Exact gradient descent keeps a transformer in the invariant manifold of inductive reasoning]] are about such sets. They are not invariant sets of stochastic gradient descent in the sense of this note.
- Two trivial examples are the whole space and a single point at which the loss of every example is at its minimum.
- A symmetry that shifts the weights also gives such sets (Appendix B.3 of the source). For example, adding one constant to all weights that lead from a neuron to a softmax layer does not change the output, so their sum stays at its first value. Here every value of the sum is preserved. Training never moves from one of these sets to another, and none of them attracts.
- The definition says nothing about training that starts outside the set. That is the subject of [[Stochastically attractive invariant set]].
- For a process in continuous time, the source calls a set invariant if a process that starts in it stays in it for all time with probability one (Definition C.1).
