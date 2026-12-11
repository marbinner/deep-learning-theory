---
type: foundation
summary: "Computing the gradient of a composition by the chain rule in reverse."
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> Backpropagation computes the gradient of the training objective with respect to every parameter in one pass backward through the computation. It costs a constant multiple of one forward pass instead of one pass for each parameter, it keeps the intermediate values of the forward pass instead of recomputing them, and it applies the chain rule to the local derivatives rather than expanding the derivative into an expression or approximating it by a difference.

Training a network is an optimization problem in its $p$ parameters, and every optimizer in this wiki — [[Gradient descent]], [[Stochastic gradient descent]], [[Adam]] — takes a step that uses the gradient of the objective with respect to all of them at once. **Backpropagation** is how that gradient is computed: two passes over the computation that produces the objective, one forward that evaluates it and keeps the intermediate values, and one backward that multiplies their local derivatives in the reverse order. It computes the gradient and does not itself change the parameters; it is the reverse mode of automatic differentiation applied to the objective, the network's error as a function of its weights ([[baydin2018automatic]], Section 4.2), and reverse mode automatic differentiation generalizes it beyond networks (Section 1).

What the page is about is therefore the computation and not what the network learns. The statements below say what the backward pass costs, what it has to store, and what the two alternatives to it cost; they say nothing about which minimum it reaches, which is the subject of [[Implicit bias of gradient descent]] and of the pages on training dynamics.

## Definition

The objective is a scalar function of the parameters, and it is computed by composing elementary operations: the matrix products and pointwise activations of the layers, the terms of the loss, and the arithmetic that averages the loss over the training sample. We can draw that computation as a directed acyclic graph, with a node for every value that is computed; the backward pass visits the nodes in the reverse of the order of the forward pass. Each node gets an *adjoint*, the derivative of the objective with respect to it, which is the sum over the nodes computed from it of their adjoints times the derivative of the operation that uses it. One pass gives every adjoint, and with them the gradient with respect to every parameter.

![[Backpropagation (definition)]]

In a network the adjoints come out layer by layer: the backward signal at layer $l$ is the signal of the layer above, multiplied by the transposed weight matrix and then entry by entry by the derivative of the activation; the gradient with respect to the weights of the layer is that signal times the activations of the layer below. The [[multilayer perceptron]] is the architecture in which this recursion is written most plainly, and the definition above states it for that case.

> [!example] One hidden layer, one sample
> Take a network of one hidden layer, $a^{(1)} = W^{(1)} x + b^{(1)}$ and $a^{(2)} = W^{(2)} \varphi(a^{(1)}) + b^{(2)}$, with the squared loss on one example, $\mathcal{L} = \frac{1}{2} \lVert a^{(2)} - y \rVert^2$. The adjoint of the output is the residual, $\delta^{(2)} = a^{(2)} - y$. One step back gives the signal at the hidden layer, $\delta^{(1)} = \bigl( W^{(2)\top} \delta^{(2)} \bigr) \odot \varphi'(a^{(1)})$, and the two gradients are $\nabla_{W^{(2)}} \mathcal{L} = \delta^{(2)} \varphi(a^{(1)})^\top$ and $\nabla_{W^{(1)}} \mathcal{L} = \delta^{(1)} x^\top$. Every entry of the two weight matrices and of the two bias vectors is read off these products; none of them needs its own pass over the network.

The pass needs the objective to be differentiable operation by operation, which is the condition the statements below hold under.

![[Objective is a composition of differentiable elementary operations]]

The condition is on the computation and not on the size of the network: it holds for any depth and any width, and it fails where the objective is computed by an operation without a derivative. At the kink of a rectifier the derivative of that operation does not exist, and an implementation returns the value it chooses, so what the backward pass computes there is the value of the recursion, not a derivative that exists at that point.

## Facts used in this wiki

**What it is not: a difference.** The most direct way to get a gradient is to evaluate the objective twice for each parameter and divide. It costs one pass for each parameter at best, and the result is an approximation whose step has to be chosen between a truncation error and a round-off error.

![[A finite-difference gradient costs one evaluation of the function per parameter]]

**What it is not: an expression.** The other direct way is to differentiate the expression of the objective symbolically and evaluate the result. The derivative is exact, but writing it out repeats the subexpressions that the function and its derivative have in common, and the expression can be exponentially larger than the function it came from.

![[Symbolic differentiation of a composition can produce expressions exponentially larger than the function]]

**What it costs.** The backward pass avoids both: it never writes the derivative out, and it never evaluates the objective again. What it does is accumulate, at each node, the contributions of the nodes that use it, so the whole gradient costs a constant multiple of one evaluation of the objective. The constant does not grow with the number of parameters — the comparison is with the forward mode, which needs one pass for each parameter — and for a scalar objective one reverse pass is enough.

![[Reverse-mode differentiation computes a gradient at a constant multiple of the cost of the function]]

**What it stores.** The price of the single pass is the storage of the values that the local derivatives are evaluated at. An implementation that keeps all of them evaluates no derivative twice, and one that keeps fewer recomputes the rest, which is the trade a framework makes when its memory is short.

![[The backward pass keeps the intermediate values of the forward pass]]

These are the reasons the source gives for not computing the gradient either way in machine learning: a numerical gradient scales poorly for gradients with respect to millions of parameters, and a symbolic derivative does not lend itself to efficient evaluation at runtime ([[baydin2018automatic]], Sections 2.1 and 2.2).

## Where it is used

- [[Gradient descent]], [[Stochastic gradient descent]] and [[Adam]] are the steps that use the gradient, once per iteration, each in its own way.
- The [[neural tangent kernel]] is the inner product, at two inputs, of the gradients of the network's output with respect to the parameters: the inner product of two vectors that the backward pass produces.
- The [[Input-output Jacobian]] is the derivative of the output with respect to the input, and the backward pass transports it: the product of one Jacobian factor per layer is the same product that the adjoints accumulate.
- [[Vanishing and exploding gradients]] is the behaviour of that product of factors with depth, and the two results on that page that bound it for a recurrent network are stated in terms of the signal that the backward pass carries.
- [[Feature and gradient kernels]] are built from the same signals, the gradient kernel being the inner product of what backpropagation carries into a layer.
- The [[multilayer perceptron]] is the architecture whose backward recursion the definition on this page writes out; the recursion for another architecture is that of its own graph, and the cost statements above do not depend on which architecture it is.
