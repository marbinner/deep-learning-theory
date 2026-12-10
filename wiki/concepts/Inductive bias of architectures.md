---
type: concept
summary: "How convolution, attention, set and group architectures restrict the functions they compute, and what the restriction buys."
home: "[[Generalization]]"
prerequisites: []
frameworks: []
models: []
architectures: ["[[Convolutional networks]]", "[[Transformers]]", "[[Equivariant networks]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A design choice of an architecture restricts the functions its network can compute: a convolutional network without pooling to translation-equivariant maps in the continuum limit, a sum-decomposition to permutation-invariant maps on sets, and attention without positional encodings to permutation-equivariant maps. In several cases the restriction is exact, so the architecture approximates every continuous map of that class to any accuracy; a pooling step or a positional encoding can remove it, and the benefit of the restriction for test error is measured for group convolutions on rotated MNIST and CIFAR-10, while no opened source proves a general saving in samples.

**Inductive bias of architectures** is the restriction that a network's design places on the functions it can compute, before any data is seen. It is distinct from the bias of the training algorithm: the architecture fixes the function class, and the algorithm selects a function within it, which is the subject of [[Implicit bias of gradient descent|implicit bias]]. The page keeps apart two questions that are often run together. The first is which functions the architecture can represent, and several theorems answer it exactly in a limit: convolution without pooling approximates every continuous translation-equivariant map, a sum-decomposition approximates every continuous permutation-invariant map on sets of a fixed size, and a transformer without positional encodings approximates every continuous permutation-equivariant sequence-to-sequence function with compact support. The second is whether the restriction improves test error, and that is measured in a few settings and not proved in general. The answers are not uniform across architectures, and the page says for each what is proved, what is measured and what is not shown.

The restriction is a property of the architecture, not an assumption that a source states about the data. Nothing in the definition of a convolution says that images are translation invariant; the layer imposes the symmetry on every function it computes, and the data either has the structure or not. The same is true of the permutation symmetry of a set network and of the permutation symmetry of a transformer block. What changes from one architecture to another is the group, the locality, and which layers are allowed to mix the elements, and these are what the statements below characterize.

## Intuition

Take a dense layer on an image and a convolution on the same image. The dense layer connects every input entry to every output entry, so its coefficients at one output and one input are free numbers; the convolution reads a window and applies one kernel at every position, so its free numbers are the coefficients of that kernel, however large the grid is. The difference is not only the number of parameters. The convolution computes the same local rule everywhere, so shifting the input shifts its output: the functions it can compute are a smaller class, the translation-equivariant ones, and the smaller class is what gives the architecture its bias.

A transformer makes a different choice. Its self-attention layer lets every token read every other token, so it does not restrict the receptive field, but it applies the same projections to every token and computes the attention weights from pairwise dot products. The result is that permuting the tokens permutes the outputs and changes nothing else: the block is permutation equivariant. A set network makes the same kind of choice at the level of the whole network: it applies one map to each element, sums the results and applies an output map, so the order of the elements is invisible.

Each choice is a statement about which transformations of the input should leave the output alone or move it in a prescribed way. The bias helps when the target has that symmetry, because the network does not have to learn the symmetry from data. It is a limitation when the target does not: a convolutional network without pooling cannot approximate a map that is not translation equivariant in the continuum limit, however wide or deep it is, and a network that maps each element on its own cannot compute an output in which one element depends on the others.

## The smallest model that shows it

Take a one-dimensional grid and one convolutional layer that reads a window of three positions with one kernel. Shift every value of the input one place to the right, and the activation at each position is the same weighted sum as before, evaluated one place to the right. The layer commutes with the shift, and a stack of such layers commutes with it at every layer ([[A convolutional layer is equivariant to the shifts of its grid]]). This is the smallest instance of the convolutional bias, and it already shows the cost: a target that returns the value at one fixed position, whatever the shift of the input, is not a limit of such networks.

Take a set of two numbers and the target that returns their sum. The target does not see the order of the two numbers, and the sum of a per-element feature followed by an output map computes it. A network that maps each element on its own cannot: its output at one element is a function of that element only, while the sum depends on the other. That is the failure of [[PointNet]] without a mixing layer ([[PointNet is not equivariant universal]]), and it is why the sum-decomposition architecture has a layer that mixes the elements.

Take a sequence of tokens and a self-attention layer. Permute the tokens: the dot products between the query of one token and the keys of the others are permuted with them, the softmax weights move with the tokens, and the weighted sums move in the same way. The output is the input's permutation, token for token ([[A transformer block without positional encodings is permutation equivariant]]). The transformer sees the order of the tokens only if something outside the block, a positional encoding, puts it there.

## Formal statement

**Convolution.** The equivariance of one layer is an identity of the architecture, and it holds for every setting of the kernel.

![[A convolutional layer is equivariant to the shifts of its grid]]

In the continuum limit of an infinitely fine grid and an unbounded domain, the symmetry, together with continuity in the norm topology, is the exact condition on the target: a convnet without pooling approximates a continuous signal-to-signal map if and only if the map is translation equivariant.

![[A convnet without pooling approximates a map if and only if the map is translation equivariant]]

Pooling removes the symmetry, and with it the restriction: a convnet with downsampling approximates every continuous map from signals to the reals, with no condition on the target.

![[A convnet with pooling approximates every continuous map]]

**Attention.** A transformer block treats every token in the same way, so it is permutation equivariant before any positional information is added.

![[A transformer block without positional encodings is permutation equivariant]]

Within that class a transformer of constant width is universal, in the sense that it approximates every continuous permutation-equivariant sequence-to-sequence function with compact support.

![[A constant-width transformer approximates every continuous permutation-equivariant sequence-to-sequence function]]

Trainable positional encodings, added to the input, remove the permutation-equivariance restriction: the same constant width then approximates every continuous sequence-to-sequence function on a compact domain.

![[Trainable positional encodings make a constant-width transformer universal on compact domains]]

**Sets.** A sum of a per-element feature followed by an output map is the canonical permutation-invariant architecture, and on sets of a fixed size it is universal for continuous permutation-invariant targets.

![[A continuous permutation-invariant function on sets is approximated by a sum-decomposition architecture]]

The latent space of the sum has to be large enough: below the size of the set, some continuous permutation-invariant function on sets of real numbers is out of reach of every continuous sum-decomposition.

![[A sum-decomposition with a latent dimension below the set size is not universal]]

For equivariant outputs, mapping each element on its own is not enough: a PointNet cannot approximate every continuous permutation-equivariant function.

![[PointNet is not equivariant universal]]

## Evidence and limits

**What is proved.** The universality statements in the formal section are about representability, with weights that exist. None of them says that training finds those weights, and none gives a rate in the number of samples. The convolutional results are limit statements: the grid spacing goes to zero and the domain grows without bound, and the theorem gives no rate and no bound on the receptive field. The transformer results are about a constant width but a depth that grows with the input dimension, exponentially in the worst case, and the approximation is in an average over the input domain rather than a uniform bound. The set results are about sets of a fixed size; the universality holds on compact sets, and the negative result is about exact representation by continuous maps. The equivariance of a convolutional layer and of a transformer block, by contrast, is an identity that holds for every choice of weights.

**What is measured.** The measured benefits of an architectural symmetry in the opened sources are the group-convolution experiments of [[cohen2016group]], on rotated MNIST and on CIFAR-10, where replacing planar convolutions by group convolutions lowers the test error at an approximately fixed parameter count.

![[Group convolutions lower the test error on rotated MNIST at an approximately fixed parameter count]]

![[Group convolutions lower the test error on CIFAR-10 at an approximately fixed parameter count]]

The measurements are on two data sets and two convolutional networks, and the source says that radical differences in model sizes and architectures make it difficult to infer the intrinsic merit of a technique from such comparisons (Section 8.2). They report test error, not the number of samples needed, and the group-convolutional layers also have larger feature maps and a different number of filters.

**Where the bias disappears.** In the wide Bayesian limit without pooling, weight sharing changes nothing: the Gaussian process of a convolutional network is the same as that of a locally connected network with the same topology, so the shared kernel is worth nothing in that limit.

![[In the wide Bayesian limit without pooling weight sharing changes nothing]]

**What is not shown.** No opened source proves that an architecture's symmetry saves samples in general, or that it improves test error because of the symmetry rather than because of a change in parameter count or optimization. The group-convolution experiments are two data sets; the wide-limit result is about the prior, not about training; the universality theorems are about existence of weights. The quantitative question, how much data a built-in symmetry saves, is the subject of the planned page [[Sample complexity of invariance]].

**No figure.** No figure of the wiki plots the function classes or the symmetries that this page is about; the figures that exist are simulations of least squares, random features, tangent kernels, the output distribution of a random network, gradient descent on separable data, the spectral bias of a wide network, and the edge of stability. The page therefore shows none.

## Relation to other ideas

The bias of the architecture is the complement of the [[Implicit bias of gradient descent|implicit bias of the algorithm]]. The architecture fixes the set of functions a network can represent, and the optimizer picks one of them; neither alone determines what a trained network computes. A result about an architecture's function class, such as the convolutional and transformer theorems above, says nothing about which member of the class training selects, and a result about an optimizer's implicit bias says nothing about whether the function it selects is one the architecture can represent.

The general form of the question is the subject of [[Equivariant networks]] and of [[Geometric deep learning]], where a group acts on the data and the layers are built to commute with it. The exact statement for a compact group is [[A network is equivariant if and only if its linear layers are group convolutions]]. For sets, [[Universality of invariant and equivariant networks]] treats the same question in detail, including the latent-dimension bound and the PointNet construction. [[Inductive bias of convolution]] treats the convolutional case in detail, including the measured group-convolution results and the wide-limit cancellation.

The order information that a transformer does not have by construction is the subject of [[Positional encoding]]: a trainable positional encoding is what turns the permutation-equivariant class into the class of all continuous sequence-to-sequence functions on a compact domain. The wide limit in which weight sharing cancels is an instance of the [[Neural network Gaussian process (definition)|neural network Gaussian process]]; the same limit is the subject of [[Infinite-width limits]].

The question of which data an architecture's restriction matches is the subject of the planned page [[No free lunch theorems]]. The same question for graph-structured data is the subject of [[Graph neural networks]], where the locality of message passing plays the role that the window of a convolution plays here.
