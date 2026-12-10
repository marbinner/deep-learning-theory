---
type: concept
summary: "The tangent kernel of a finite network rotates towards the target early in training."
home: "[[Training dynamics]]"
prerequisites: ["[[Neural tangent kernel]]", "[[Kernel methods]]"]
frameworks: ["[[Neural tangent kernel]]"]
models: ["[[Deep linear network]]", "[[Two-layer network]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> In a network of finite width, the tangent kernel does not only grow during training: it turns towards the target, so that the kernel's similarity structure comes to favour the direction of the labels, and this turn is one way to see the feature learning that a fixed kernel cannot have.

**Kernel alignment during training** is the observed tendency of a finite network's [[Neural tangent kernel (definition)|neural tangent kernel]] to become more similar to the kernel of its labels as training proceeds. The kernel measures how alike two inputs are for the purpose of training; the labels define a second notion of similarity, in which two inputs are alike when their labels are alike. Alignment is the cosine between the two. In the infinite-width limit the kernel is frozen, so its alignment cannot change; in a network of finite width the kernel moves, and the part of the motion that matters is not the growth of the kernel but the growth of its component in the direction of the labels.

The subject sits at the meeting of the [[Neural tangent kernel|kernel description of training]] and [[Feature learning|feature learning]]. The kernel description is exact in the limit and gives a linear model in a fixed feature space; feature learning is what happens when the feature space itself moves. The evolution of the kernel is a measurable version of the second, and alignment is the scalar that the sources use to measure it (Section 1 of [[shan2021theory]]).

## Intuition

Write the kernel on the $n$ training inputs as an $n \times n$ matrix $K_t$, and the labels as a vector $y \in \mathbb{R}^n$. Training by [[Gradient flow (definition)|gradient flow]] on the [[Squared loss|squared loss]] makes the outputs follow kernel gradient descent with the kernel at the current parameters, so the kernel is the matrix that decides how fast each direction of the error is corrected.

![[Gradient flow on a network follows kernel gradient descent with its tangent kernel]]

If the kernel is the identity, every direction is corrected at the same rate. If the kernel has a large eigenvalue in the direction of $y$, the error in that direction is corrected quickly, and the part of the error that is left is the part the kernel does not see. A kernel that grows in the direction of the labels is therefore a kernel that is becoming better suited to the task.

The [[Kernel-target alignment]] makes this precise. It is the cosine between $K_t$ and the rank-one matrix $yy^\top$, so it does not change when the whole kernel is multiplied by a constant: a kernel that grows uniformly has constant alignment. What raises the alignment is a change of shape, a relative growth of the kernel in the label direction. The observations of [[shan2021theory]] separate the two: the norm of the kernel of a trained network grows during training, but rescaling the initial kernel to match that norm does not reproduce the fall of the loss (Figure 1). The change that matters is the rotation, not the scale.

Why should gradient descent rotate the kernel towards the labels? The outputs move in the direction the kernel gives to the error, and the parameters move by the feature map applied to the same error. The features therefore move in the directions in which the error is largest, and the kernel, which is built from the same features, gains weight in those directions. The next section reaches the same conclusion by a different route, in a deep linear network under a small-initialization ansatz.

## The smallest model that shows it

A [[Deep linear network (definition)|deep linear network]] is enough: no activation is needed for the kernel to align. With a [[Small initialization of the weights|small initialization]], the conservation law of the products of the weight matrices makes every layer approximately balanced, so each weight matrix is approximately rank one, $W^{(l)} = u(t)\, r_{l+1}(t) r_l(t)^\top$. The tangent kernel then has a single spike in the direction $r_1$,

$$K(x, x') = u(t)^{2L-2}\, x^\top\bigl[L\, r_1(t) r_1(t)^\top + I\bigr] x',$$

and the size of the spike relative to the rest is the depth $L$. The network must interpolate the data, so the fixed point of $r_1$ is the direction of the teacher, and on the training inputs the kernel at infinite time is proportional to $L\, yy^\top + K_0$. The target term grows with depth, so deeper linear networks align more; the source checks the prediction in ReLU networks of different depths, which reach higher final alignment when they are deeper (Figure 5).

This is a natural starting point because the kernel can be written down: it is a sum of a rank-one term in the direction $r_1(t)$ and a term that does not depend on the target, and during training $r_1(t)$ rotates to the direction of the teacher, while the relative weight of the two terms stays at the depth $L$. The nonlinear theory below locates the anisotropic growth in a different block of the kernel, the readout block, and not in a rank-one term of the whole kernel.

![[The kernel of a deep linear network aligns with the target in proportion to its depth]]

## Formal statement

The first statement says what alignment is good for. It is not a statement about a network: it is a model in which the feature map is updated by gradient descent on the next step's loss, and it shows that a positive feature learning rate accelerates the fall of the loss and leaves a kernel that contains the label kernel. It is a model of why a kernel that aligns can train faster than the same kernel held frozen.

![[Kernel alignment accelerates the fall of the training loss]]

The second statement is the mechanism in a nonlinear network. In a two-layer ReLU network the tangent kernel splits into a readout block and a first-layer block. The readout block grows fastest in the direction of the labels, by a factor that grows with the number of examples, while the first-layer block grows in every direction at the same rate. The alignment of the whole kernel therefore rises, and it rises because of the readout block.

![[Kernel alignment in a two-layer ReLU network comes from the readout weights]]

The two statements answer different questions. The first says why alignment helps; the second says where it comes from in a network that is trained. Neither is a theorem about a deep nonlinear network: the first is a model of feature evolution, and the second is a derivation under three assumptions about the run that the source justifies with simulations.

## Evidence and limits

The evidence that alignment rises is empirical, and the source reports earlier studies of the same phenomenon (Section 1). It measures the rise in a two-hidden-layer MLP on odd-even MNIST and in a Wide ResNet on CIFAR-10, and compares the trained network with kernel gradient descent on the initial kernel, which has constant alignment.

![[Kernel alignment rises during training in trained networks]]

The comparison with the frozen kernel is what makes the observation more than a statement that the kernel changes. The authors report that a frozen kernel rescaled to match the final norm of the network's kernel still trains more slowly than the network, and conclude that the change of structure, not only the amplitude, is essential (Figure 1A). In the Wide ResNet experiment the same conclusion is reached from the other side: rescaling the output to increase the feature learning rate makes the alignment rise faster and reach a higher final value, and the loss fall faster (Figure 2).

The limits are the limits of the theory. The two-layer derivation assumes that the signs of the pre-activations do not change, that the label-output correlation stays positive, and that the activation derivatives are uncorrelated with the readout-weighted features; the source says that its simulations justify these assumptions rather than proving them. The linear derivation assumes a small initialization, from which the conservation law makes every weight matrix approximately rank one. The paper's own limitations section says that its derivations rest on heuristic assumptions and ansatzes that should be made rigorous, that the analysis is for the squared loss and for simple data structures, and that it is about the kernel on the training inputs, not on the test set. Nothing in the paper says that a larger alignment causes a smaller test error; the experiments measure the training kernel and the training loss.

The source also defines a sharper form of the question for networks with several output heads. There the kernel has a block for each pair of heads, and the property to look for is whether each head's own block aligns more with its own target than with the others. The definition is what the source uses to ask whether a trained multi-head network specializes its kernel (Section 4.3).

![[Kernel specialization]]

## Relation to other ideas

- **The static kernel limit.** In the infinite-width limit the kernel is constant, so its alignment is constant too ([[The neural tangent kernel stays constant during training in the infinite-width limit]]). The source says that the evolution of the kernel characterizes the difference from that limit (Section 3), and kernel alignment is one part of that evolution.
- **Feature learning.** The source treats the evolution of the kernel as feature learning (Section 1). In the two-layer derivation the readout block changes because the hidden features change, and the derivation traces that change to the first-layer weights through the readout.
- **Lazy and rich training.** The source relates the rescaling of the output to the lazy training of Chizat et al.: a network in the lazy regime has a kernel that barely moves, and its alignment stays near its initial value, while a larger feature learning rate moves the kernel further (Section 4.2). This is the same distinction as [[Lazy training]] and the rich regime, seen through the kernel rather than through the parameters.
- **Grokking.** The initial alignment of the kernel with the target is one of the quantities that the theory of [[Grokking as delayed feature learning from a lazy start]] uses to set the delay between the fall of the training loss and the fall of the test loss. A kernel that starts misaligned has more to gain from feature learning, and the delay is longer.
- **Kernel regression.** The learning curves of [[Kernel regression learning curves|kernel regression]] are written in terms of the kernel's spectrum and the target's projection on its eigenfunctions. In the definition of the alignment, the numerator weights each direction by the kernel's eigenvalue there, so the alignment is a scalar summary of how much of the target lies in the directions the kernel weights.
