---
type: concept
summary: "Networks defined by the fixed point of one layer, an infinitely deep network with tied weights."
aliases: [DEQ]
home: "[[Architectures]]"
prerequisites: ["[[Backpropagation]]", "[[Recurrent networks]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A deep equilibrium model computes its output as the fixed point of a single layer applied repeatedly with shared weights, and trains it by differentiating the fixed-point equation, so its training memory does not grow with the effective depth.

A **deep equilibrium model** (DEQ) is a network whose output is the equilibrium point of one layer, $z^\star = f_\theta(z^\star; x)$, rather than the last of a fixed number of stacked layers ([[bai2019deep]], Section 3). The same layer is applied at every step, so the model is the limit of a weight-tied network as its depth grows, and the source describes it as an infinitely deep network that is also a single implicit layer (Section 2 and Section 3). The forward pass solves the fixed-point equation by a root-finding method, and the backward pass differentiates the equation at the solution, so the intermediate iterates need not be stored (Section 3.1). The approach matters because the memory of a layer-stacked network grows with its depth, while the memory of a DEQ does not; the source reports a reduction of over 80% in its language models (Section 5.2). The price is that the layer must be stable enough for the fixed point to be found, and that the solve is typically slower than a layer-based network of the same size (Section 5.2).

## Intuition

Take one transformation $f_\theta$ and apply it again and again. If the sequence of iterates approaches a point, that point is unchanged by one more application, and the output no longer depends on how many applications came before. The DEQ takes that limiting point as its output and stops iterating once the residual $f_\theta(z; x) - z$ is small.

The difference from a layer-stacked network is where the depth goes. A stack of $L$ layers stores the activations of all $L$ layers for the backward pass, so its training memory grows with $L$. A DEQ stores the equilibrium, the input and the layer, and differentiates the equation that defines the equilibrium; the number of iterations affects the computation but not the memory. The source calls this the constant-memory property of the model (Section 3.2).

The idea also changes what "depth" means. A DEQ has no layer index to choose, and the number of iterations that the solver takes is a property of the input and the parameters, not a hyperparameter of the architecture. The source measures that number as the [[Number of function evaluations|number of function evaluations]] ([[bai2021stabilizing]], Section 3.1).

## The smallest model that shows it

Take a scalar layer $f(z) = a z + c$ with $|a| < 1$. Its fixed point is

$$z^\star = \frac{c}{1-a},$$

and the iteration $z^{[i+1]} = a z^{[i]} + c$ converges to it from every starting point, because the distance to the fixed point is multiplied by $|a|$ at each step. The equilibrium is the limit of the weight-tied network, and it is also the output that the DEQ solves for directly.

For $a = 1/2$ and $c = 1$ the fixed point is $z^\star = 2$. Starting from $z^{[0]} = 0$, the iterates are $1, 1.5, 1.75, \dots$, and the residual $f(z) - z = 1 - z/2$ falls by half at each step. If $|a| > 1$ the iteration moves away from the fixed point, but a root-finding method such as Newton's method may still find it. [[bai2019deep]] says the layer needs to be stable and constrained so that the equilibrium can be found reliably and efficiently (Section 3.2), and [[bai2021stabilizing]] says one should not require a contraction (Section 4.1).

> [!notation]
> - $a$ — the slope of the scalar layer in the example.
> - $c$ — the constant term of the scalar layer in the example.

## Formal statement

The definition makes the fixed point the object that the network computes.

![[Deep equilibrium model]]

The central result is that the gradient of a loss at the equilibrium can be computed without backpropagating through the iterations.

![[Gradient of a deep equilibrium model by implicit differentiation]]

Two representation results say how much the weight tying costs. The first says that stacking DEQ modules does not add representational power over one module.

![[Stacking deep equilibrium modules adds no representational power]]

The second says that any layer-stacked feedforward network can be represented by a weight-tied, input-injected network of the same depth, with a wider hidden layer.

![[A weight-tied input-injected network represents any deep network of the same depth]]

Together they say that the DEQ's restriction to one shared transformation is not a restriction on what the model can represent, at the cost of a wider hidden state; they do not say that the shared model is as easy to train.

## Evidence and limits

The source's experiments instantiate the DEQ as a trellis network and as a weight-tied transformer, and compare them with layer-based networks of similar size on word-level language modelling.

![[Deep equilibrium models reduce training memory by over eighty percent]]

The memory result is an observation on two corpora and two layer families, with word embeddings excluded from the comparison. The source also reports that DEQs are slower than the corresponding layer-based networks: the runtime ratios in its Table 4 are above one at training and at inference for both instantiations. The source states that a DEQ needs to store only the equilibrium, the input and the layer, which gives a constant memory footprint (Section 3.2).

The second source addresses the instability that the first reports. It observes that the number of function evaluations needed to reach a fixed point grows during training, together with the norm of the layer Jacobian at the equilibrium, and it adds a penalty on that Jacobian.

![[Jacobian regularization reduces the function evaluations of a deep equilibrium model]]

The penalty reduces the evaluations and the training time in the source's WikiText-103 experiment, at a small cost in perplexity. The source says that the penalty "does not fundamentally solve the growing instability problem, but only empirically alleviates it" (Section 5.5), and that its effect depends on the architecture: the reduction in evaluations is smaller on ImageNet than on CIFAR-10 because the receptive field of the convolutional layer limits how far a fixed number of iterations can propagate information (Section 5.5).

Each of these statements has a scope that its source states. The gradient formula is for an equilibrium that exists and whose Jacobian can be inverted, and the source says that to find the equilibrium the layer generally needs to be stable and constrained (Section 3.2). The memory and speed results are measurements of the source's implementations on language tasks (Section 5.2 and Table 4), reported for its model sizes. The two representation theorems are stated as facts about representational capacity (Section 3.2 and Appendix C), and this page draws no conclusion from them about which equilibrium training reaches.

## Relation to other ideas

A DEQ reuses one transformation, as a [[Recurrent networks|recurrent network]] does, but it does not tie the reuse to time steps: the iteration is over depth, and the input is injected at every step ([[bai2019deep]], Section 3). It is also an implicit layer: the output is defined by an equation rather than by a sequence of operations, which the source contrasts with models that stack explicit layers (Section 2).

A continuous-depth relative is the [[chen2018neuronal|neural ordinary differential equation]], which solves an initial-value problem with a black-box solver and backpropagates by the adjoint method. The source distinguishes the two: an ODE model follows a trajectory from an initial state, while a DEQ solves directly for a fixed point and differentiates through the equation, without regard to the path that reached it (Section 2). The fixed point itself is the object studied in [[Dynamical systems basics|dynamical systems]], where stability is a property of the map around the point.

A [[Residual connections|residual connection]] adds the input to a layer's output, and the source writes its weight-tied model with passthrough connections from the input to every layer (Section 3). What the DEQ adds is the choice to solve for the limit of the resulting iteration rather than to unroll a fixed number of steps. The source's experiments show that this choice is compatible with two very different layer families, a temporal convolution and self-attention (Section 4).

What the page does not cover is the training dynamics of a DEQ: the statements here say how to compute a gradient at an equilibrium and what the model can represent, not which equilibrium training reaches or how quickly. The source's own remarks on the growth of the solver's iterations during training are the starting point for that question ([[bai2021stabilizing]], Section 3.1).
