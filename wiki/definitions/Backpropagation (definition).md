---
type: definition
kind: procedure
summary: The procedure that computes the gradient of a scalar objective with respect to every parameter by evaluating each local derivative once and multiplying them in the reverse of the order of the forward computation.
review: draft
---

**Backpropagation** computes the gradient of a scalar objective $\mathcal{L}$ with respect to every parameter of a computation by two passes over the computation, written as a directed acyclic graph. Each node $v$ of the graph is computed from its parents $\mathrm{pa}(v)$ by an operation $g_v$, so that $v = g_v\bigl(\{v'\}_{v' \in \mathrm{pa}(v)}\bigr)$, and one node is the scalar $\mathcal{L}$. The **forward pass** evaluates the nodes in an order in which each node comes after its parents, and keeps the values. The **backward pass** visits the nodes in the reverse of that order, starting from $\bar{\mathcal{L}} = 1$, and computes for each node

$$\bar v := \frac{\partial \mathcal{L}}{\partial v} = \sum_{i \,:\, v \in \mathrm{pa}(i)} \bar v_i \, \frac{\partial g_i}{\partial v},$$

so that the adjoint of a node is the sum, over the nodes computed from it, of their adjoints times the derivative of the operation that uses it. The adjoints of the nodes that use $v$ are already known when $v$ is reached, every node is visited once, and the gradient with respect to all the parameters is read off at the end of that one backward pass.

For a [[multilayer perceptron]] of depth $L$, with preactivations $a^{(l)} = W^{(l)} h^{(l-1)} + b^{(l)}$ and activations $h^{(l)} = \varphi(a^{(l)})$ for $l = 1, \dots, L-1$, output $h^{(L)} = a^{(L)}$ and $h^{(0)} = x$, the recursion reads

$$\delta^{(L)} = \nabla_{a^{(L)}} \mathcal{L}, \qquad \delta^{(l)} = \Bigl( W^{(l+1)\top} \delta^{(l+1)} \Bigr) \odot \varphi'\bigl(a^{(l)}\bigr), \qquad \nabla_{W^{(l)}} \mathcal{L} = \delta^{(l)} h^{(l-1)\top}, \qquad \nabla_{b^{(l)}} \mathcal{L} = \delta^{(l)},$$

for $l = L-1, \dots, 1$, where $\odot$ is the entrywise product. That is the general recursion of the paragraph above written out for a network of dense layers. The objective $\mathcal{L}$ is the training objective of the [[Notation for losses and risks|wiki's notation]], the average loss on the training sample plus the penalty if there is one; for a minibatch the same recursion holds with the average taken over the batch.

> [!notation]
> - $v$ — a node of the graph that computes the objective: a value that the computation produces.
> - $\bar v$ — the adjoint of node $v$: the derivative of the objective with respect to it.
> - $\mathrm{pa}(v)$ — the set of nodes that node $v$ is computed from, its parents in the graph.
> - $g_v$ — the operation that computes node $v$ from its parents.
> - $a^{(l)}$ — the preactivation of layer $l$: $a^{(l)} = W^{(l)} h^{(l-1)} + b^{(l)}$.
> - $h^{(l)}$ — the activation of layer $l$: $h^{(l)} = \varphi(a^{(l)})$, with $h^{(0)} = x$.
> - $\delta^{(l)}$ — the backward signal at layer $l$: the derivative of the objective with respect to the preactivation, $\delta^{(l)} = \partial \mathcal{L} / \partial a^{(l)}$.

## Remarks

- The general recursion is the reverse mode as [[baydin2018automatic]] (Section 3.2) states it: the forward phase records the intermediate values, and the second phase propagates the adjoints from the outputs to the inputs, with the objective a scalar error `E`. The source states it for a graph; the layer-by-layer form above, and the average over a training sample in place of the error of one example, are this note's specialization of it to the multilayer perceptron.
- Backpropagation computes a gradient; it does not itself change the parameters. The step that uses the gradient is an optimizer such as [[Gradient descent (definition)|gradient descent]], and the two are separate parts of a training run.
- The recursion is the chain rule with the order of the multiplications fixed. An adjoint is a transposed Jacobian–vector product, so the backward pass costs a small multiple of the forward pass rather than one pass for each parameter.
- The pass is written here for a scalar objective. For an objective with several outputs the same recursion is applied once for each output, or the forward mode is used instead, as the ratio of inputs to outputs decides ([[Reverse-mode differentiation computes a gradient at a constant multiple of the cost of the function|the cost of the two modes]]).
- An implementation has to choose the derivative at a point where an operation has none, as at the kink of a rectifier, and it returns the value it chooses rather than a derivative that exists there.
