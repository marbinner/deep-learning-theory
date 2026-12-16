---
type: concept
summary: "The kernels of infinitely wide convolutional networks: the Gaussian process of the weights at initialization and the tangent kernel of training, each fixed by a deterministic kernel in the limit of infinitely many channels."
home: "[[Architectures]]"
prerequisites: ["[[Neural tangent kernel]]", "[[Neural network Gaussian process]]"]
frameworks: ["[[Neural tangent kernel]]"]
models: []
architectures: ["[[Convolutional networks]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> An infinitely wide convolutional network gives a kernel in two ways: the Gaussian process of its weights at initialization and the tangent kernel of its training. The tangent kernel is deterministic in the limit of infinitely many channels and is computed exactly by a recursion over the layers in polynomial time; its kernel mapping changes by a bounded amount when the input signal is deformed, and on CIFAR-10 it is a few accuracy points below the finite network, with global average pooling worth 8 to 10 points. In the Gaussian process of a network without pooling, weight sharing changes nothing.

A **convolutional kernel** is the kernel that an infinitely wide convolutional network induces on its inputs. There are two of them, and the page keeps them apart. The first is the kernel of the network at initialization, viewed as a Bayesian model: the Gaussian process that the pre-activations converge to as the number of channels grows, the convolutional counterpart of the [[Neural network Gaussian process]], derived for convolutional architectures by [[novak2019bayesian]]. The second is the [[Convolutional neural tangent kernel|convolutional neural tangent kernel]], the limit of the tangent kernel of the network as the number of channels grows; the source computes it and fits the labels with it by kernel regression, and it is the convolutional case of the [[Neural tangent kernel]]. The two kernels are different objects — one is a prior over functions, the other is built from the gradients of the network's output — and neither is the kernel of a finite network.

The reason the convolutional case matters is that the architecture changes what the kernel can see. A dense layer lets every output read every input, so its kernel compares whole inputs; a convolutional layer reads a window, so its kernel compares the patches at two positions, and the kernel of two images is not a number but a tensor with an entry for each pair of positions. The trace of that tensor, which sums the comparisons of the positions, is the number that a kernel regression uses for the architecture without pooling; when a global average pooling layer follows the convolutional stack, the source takes the mean over all entries of the tensor instead. Locality enters the kernel through the patches that the layer compares. The statements below give three consequences: the source computes the kernel exactly at cost $O(n^2P^2Q^2L)$ (Section 4); its kernel mapping is stable to deformations of the input (Proposition 12 of [[bietti2019inductive]]); and, without pooling, the Gaussian process of the network is the one of the locally connected network, so weight sharing changes nothing there ([[novak2019bayesian]]).

```figure
id: convolutional-kernel-patches
title: The tangent kernel is the Gram matrix of the patches at two positions
about: A schematic of the kernel of a convolutional layer in the smallest model of the article: the two boxes at the top are the two patches, (*x*₁, *x*₂) and (*x*₂, *x*₃), that a filter of window two reads at the two positions of the three-position input *x*; the four boxes below are the entries *Θ*ᵢⱼ of the tangent kernel matrix, the inner products of the patches, with the diagonal entries *Θ*₁₁ and *Θ*₂₂ highlighted; the trace is their sum, *x*₁² + 2*x*₂² + *x*₃², as the section "The smallest model that shows it" states, with the trace defined in [[Convolutional neural tangent kernel]].
frame: 0 .. 12 | 0 .. 6.5
box: (0.5, 4.8) (4.3, 5.9) | patch *x*₁ *x*₂
box: (7.7, 4.8) (11.5, 5.9) | patch *x*₂ *x*₃
arrow: (2.4, 4.8) (4.6, 3.8) |
arrow: (9.6, 4.8) (7.4, 3.8) |
box: (4.05, 2.55) (5.95, 3.8) | *Θ*₁₁ | second
box: (6.05, 2.55) (7.95, 3.8) | *Θ*₁₂ | grey
box: (4.05, 1.1) (5.95, 2.35) | *Θ*₂₁ | grey
box: (6.05, 1.1) (7.95, 2.35) | *Θ*₂₂ | second
```

## Intuition

Fix two images $x$ and $x'$. The tangent kernel asks how similar the two images are for training, and its answer is the inner product of the gradients of the network's output with respect to its parameters. In a single convolutional layer the gradient of the output at a position with respect to the filter depends on the input only through the window that reaches that position, so in the single-layer model below the inner product of the gradients at position $j$ of $x$ and position $j'$ of $x'$ is an inner product of the two patches. In a deep network the entries of the kernel tensor are built recursively from the covariance of the activations and of the activation derivatives at each layer (Section 4 of [[arora2019exact]]); the kernel still has one entry for each pair of positions, and it records two different things: how similar the activations at the same position are, which is the diagonal, and how similar the activations at different positions are, which is the rest of the tensor. Summing over the positions, the trace, gives the number that a kernel regression uses for the architecture without pooling.

The limit of infinitely many channels is what makes this computable. At finite width the kernel is random; as the channels grow, the average over the many independent filters concentrates, and the kernel becomes a deterministic function of the architecture and the initialization. The recursion that computes it has the same shape at every layer: the covariance of the pre-activations at two positions is the sum over the window of the covariance of the activations at the positions that the window reaches, and then the activation is applied inside a Gaussian expectation. The convolution appears as the sum over the window; the activation appears as the expectation; the depth appears as the number of times the two are composed.

## The smallest model that shows it

Take a one-dimensional grid of three positions, one channel, and one filter $w = (w_1, w_2)$ that reads a window of two positions with no padding. Write the input as $x = (x_1, x_2, x_3)$. The layer has two outputs, at positions $1$ and $2$,

$$h_1 = w_1 x_1 + w_2 x_2, \qquad h_2 = w_1 x_2 + w_2 x_3,$$

with no activation and no bias, so that the parameters are the two entries of the filter. The gradient of the output at position $j$ with respect to the filter is the patch that the output reads, $\nabla_w h_1 = (x_1, x_2)$ and $\nabla_w h_2 = (x_2, x_3)$, and the tangent kernel is the matrix of their inner products,

$$\Theta_{ij} = x_i x_j + x_{i+1} x_{j+1}, \qquad i, j \in \{1, 2\}.$$

The diagonal entries are the squared norms of the two patches, and the off-diagonal entry is their inner product. The trace is $\Theta_{11} + \Theta_{22} = x_1^2 + 2 x_2^2 + x_3^2$: every position contributes the squared norm of the patch that reads it, and the middle position is read by both windows. This is the whole mechanism in miniature: the kernel of the layer is the Gram matrix of the patches, not a single number, and the trace sums over the positions.

A deep network repeats the construction. At each layer the covariance of the pre-activations at two positions is the sum over the window of the covariance of the activations at the positions the window reaches, and the activation enters through its Gaussian expectation at each pair of positions; the tangent kernel of the layer is the sum over the window of the entrywise product of the covariance of the activation derivatives with the tangent kernel of the layer below, plus the covariance of the activations. That is the recursion whose cost [[The convolutional neural tangent kernel is computed exactly in polynomial time]] bounds.

> [!notation]
> - $h_j$ — the pre-activation of the convolutional layer at position $j$ of the grid.

## Formal statement

The object of the page is the tangent kernel of a convolutional network in the limit of infinitely many channels. It is a tensor over pairs of positions; the kernel that a regression uses is its trace for the architecture without pooling, and the mean over all entries when a global average pooling layer follows.

![[Convolutional neural tangent kernel]]

The first statement about it is that it can be computed. The source gives a recursion over the layers and evaluates the Gaussian expectations of the activation and of its derivative in closed form, so that the matrix of the final kernel values of $n$ images is obtained exactly, with no sampling, at a cost quadratic in the number of images and in the number of pixels.

![[The convolutional neural tangent kernel is computed exactly in polynomial time]]

The second is about what the kernel does to a deformation of the input. The change of the kernel mapping is bounded by a term proportional to the square root of the deformation, a term linear in the deformation, and a translation term that falls as the scale of the last pooling grows.

![[The kernel mapping of the convolutional neural tangent kernel is stable to deformations]]

On CIFAR-10 the kernel is a strong predictor, and the architecture of its readout matters. Adding a global average pooling layer before the dense readout raises its accuracy at every depth that the source tries.

![[Global average pooling raises the accuracy of the convolutional neural tangent kernel]]

The comparison that the page is named for — the kernel against the network — is a measurement, and it goes the other way.

![[The convolutional neural tangent kernel falls a few points short of the network on CIFAR-10]]

The other kernel of the architecture, the Gaussian process of the Bayesian network at initialization, has a property of its own. Without pooling, its covariance at two images is the same as that of a locally connected network with the same pattern of connections, so the weight sharing that makes the layer a convolution is invisible in that limit.

![[In the wide Bayesian limit without pooling weight sharing changes nothing]]

## Evidence and limits

**What is proved.** Three of the statements are proved: two about the kernel and one about the Gaussian process. [[The convolutional neural tangent kernel is computed exactly in polynomial time]] is an algorithmic statement: the recursion is exact and the closed forms of the source's Appendix I evaluate the Gaussian expectations for the rectified linear unit, so the bound is a statement about the cost of an exact computation and not about the quality of the kernel. [[The kernel mapping of the convolutional neural tangent kernel is stable to deformations]] is a bound on the kernel mapping, proved for continuous square-integrable signals with an anti-aliasing filter at the input, and it grows with the depth; the source says that its dependence on the depth is poorer than that of the kernel with all layers but the last fixed. [[In the wide Bayesian limit without pooling weight sharing changes nothing]] is about the prior of the Bayesian network, not about a trained network, and it needs the absence of pooling.

**What is measured.** The two findings on CIFAR-10 are measurements of the kernel, not theorems. [[Global average pooling raises the accuracy of the convolutional neural tangent kernel]] reports the source's increase of 8% to 10% and the table behind it: the 11-layer kernel reaches 77.43% with global average pooling against 65.90% without it. [[The convolutional neural tangent kernel falls a few points short of the network on CIFAR-10]] reports the gap in the other direction: 77.43% for the 11-layer kernel against 82.92% for the finite network of the same architecture, and the source says that the gap suggests that finite width has benefits and that the kernel regime cannot yet fully explain neural networks. The source also reports, on a two-class subset of CIFAR-10, that the exact kernel is far more accurate than its random-feature approximation, 95.40% against 56.55%, which is why it computes the kernel exactly rather than by sampling.

**What no opened source says.** No statement on the page is a theorem about the kernel of a finite network, and none is a sample-complexity result. The stability bound is not a statement about a discrete image of finite size. The Gaussian process statement says nothing about training, and the tangent kernel statements say nothing about the prior. No source opened for the page states that the reproducing kernel Hilbert space of the convolutional neural tangent kernel contains every continuous function, or gives a rate at which the kernel approximates a target; the approximation properties that [[bietti2019inductive]] proves are for the two-layer kernel, and the source leaves the deep convolutional case open.

**The two kernels are not interchangeable.** The Gaussian process is the limit of the Bayesian network at initialization; the tangent kernel is the kernel of the network in the same limit, which the source fits to the labels by kernel regression. The page states the two side by side because they are the two kernels that the architecture induces, and keeps their settings apart.

## Relation to other ideas

The convolutional neural tangent kernel is the case of the [[Neural tangent kernel]] for a convolutional architecture: the general limit, the constancy of the kernel during training and the kernel-regression predictor are stated on that page, and the convolutional case adds the patch structure and the exact algorithm. The Gaussian process side is the convolutional case of the [[Neural network Gaussian process]], and the general question of which limits make a network solvable is [[Infinite-width limits]].

The architecture itself is [[Convolutional networks]], and what its structure assumes about the data is [[Inductive bias of convolution]]. The stability statement is the kernel-side version of that bias: the kernel mapping changes little when the image is deformed, and the bound makes the dependence on the deformation and on the scale of the pooling explicit.

The gap between the kernel and the finite network is [[The convolutional neural tangent kernel falls a few points short of the network on CIFAR-10]], and the general question of what a kernel limit leaves out is [[Limitations of the kernel regime]]. The predictor that the kernel is used with is [[Kernel regression with a fixed kernel]], and the estimator that fits it with a penalty is [[Kernel ridge regression (definition)]].
