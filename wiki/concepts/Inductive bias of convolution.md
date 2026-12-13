---
type: concept
summary: "Locality and weight sharing reduce the samples needed on tasks with matching structure."
home: "[[Architectures]]"
prerequisites: []
frameworks: []
models: []
architectures: ["[[Convolutional networks]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> A convolution reads a window of positions with one shared kernel, and that is an assumption about the data: the output at a position depends on a neighbourhood of it, and the same coefficients produce the output everywhere. What is proved is what the architecture can represent in the continuum limit of an infinitely fine grid and an unbounded domain: a convnet without pooling approximates exactly the continuous translation-equivariant maps, and one with pooling every continuous map — and the benefit of the assumption, in accuracy on trained networks, is measured in some settings and conjectured in others.

**Inductive bias of convolution** is what the two design choices of the architecture say about the data rather than about the network: locality, that the output at one position of a grid depends only on a small neighbourhood of that position, and weight sharing, that one kernel is applied at every position with the same coefficients. Neither choice is an assumption any source states about the data; both are properties of the [[Convolutional network (definition)|layer]], and what they buy appears when one asks which functions the layer can represent and which functions a network built of them can approximate. The answers divide into three kinds, and this page keeps them apart. Two theorems of [[yarotsky2022universal]] say exactly what a convnet can approximate in the continuum limit: without pooling only the continuous translation-equivariant maps, and with pooling every continuous map, because pooling erodes the equivariance ([[A convnet without pooling approximates a map if and only if the map is translation equivariant]], [[A convnet with pooling approximates every continuous map]]). A theorem of [[novak2019bayesian]] says that in the wide Bayesian limit without pooling weight sharing is worth nothing at all, since the Gaussian process of a convolutional network is then the one of a locally connected network with the same topology ([[In the wide Bayesian limit without pooling weight sharing changes nothing]]). And the benefit on trained networks is measured by [[cohen2016group]] at a fixed parameter count, while [[novak2019bayesian]] conjectures that equivariance contributes to it; no opened source measures a saving in the number of samples ([[cohen2016group]] says in its abstract that group convolutions "reduce sample complexity by exploiting symmetries" and reports test errors, not a sample size).

## Intuition

Take a grid of positions — the pixels of an image — and a map that reads it. A dense layer lets every output entry read every input entry, so its coefficient at one output and one input is a free parameter: for an image of $3 \times 32 \times 32$ pixels that is a parameter per pair, and the function it computes can put weight on a pixel that is a million places from the output. A convolution reads a window instead. One kernel spans the window and the same kernel is applied at every position, so the number of parameters of the layer is the number of coefficients of one kernel, $w \cdot c \cdot c'$ for a window of $w$ positions, $c$ input channels and $c'$ output channels, however large the grid is ([[Convolutional network (definition)]]).

Locality is an assumption that a feature is decided by what is near it, and that the same feature is the same feature wherever it occurs. Weight sharing is the second half of that: not merely that a feature is local, but that the coefficients that detect it do not change from position to position. Together they say that the map is built out of one local rule, applied everywhere. Nothing in either choice mentions the data; both are about the function class, and they take effect only when the data happens to have the structure they assume.

The consequence for what a network can represent is a symmetry. Because one kernel is applied at every position, shifting the input shifts the output of the layer by the same shift: the layer is equivariant to the shifts of its grid ([[A convolutional layer is equivariant to the shifts of its grid]]). Composing such layers gives a network in which the transformation of the input carries through every layer, which is what [[Equivariant network (definition)]] says of a network, read here for the group of shifts. A network built this way can compute only maps with that symmetry, and that is the whole content of the two theorems below: the symmetry the architecture keeps is exactly the symmetry the target must have.

Pooling breaks the symmetry and so removes the restriction. Subsampling the grid leaves fewer offsets that are symmetries of the grid, and a convnet with pooling can approximate maps with no symmetry at all — the price being that it is no longer equivariant, and so no longer carries the structure that the inductive bias was for.

## The smallest model that shows it

Take a one-dimensional grid of positions and a signal $\Xi$ on it, a square-integrable map from the positions of the space to its channels, in the sense of [[Signal on a grid and its translation]]. Let one [[Convolutional network (definition)|convolutional layer with no pooling]] read a window of three positions with one kernel, and let $\gamma$ be a shift of the grid. Then the activation at position $j$ of the output is the same weighted sum of the input as at position $j + \gamma$, so shifting the input by $\gamma$ shifts the activation by $\gamma$: the identity of [[A convolutional layer is equivariant to the shifts of its grid]], read on this layer.

Now take a target that is not translation equivariant: the map that returns the value of the signal at one fixed position, whichever position the signal is translated to. No convnet without pooling can approximate it. Shifting the input shifts the output of every layer, so the output of the network at a position depends on the input only through the window that reaches that position, and it shifts with the input; a map that ignores the shift of the input cannot be a limit point of such networks, however many layers and however wide ([[A convnet without pooling approximates a map if and only if the map is translation equivariant]]). The same map is approximable by a convnet with downsampling, because that network is no longer equivariant ([[A convnet with pooling approximates every continuous map]]).

The same signal seen by a network in the wide limit shows the other half. Let the number of channels of every hidden layer grow without bound, with no pooling: the [[Neural network Gaussian process (definition)|Gaussian process]] that the outputs converge to is the one of a locally connected network with the same connectivity and no weight sharing, so the shared kernel is worth nothing in that limit ([[In the wide Bayesian limit without pooling weight sharing changes nothing]]). The equivariance of the layers survives, but it is a property of the intermediate representations only, and the outputs of the limit are not translation equivariant, so the limit cannot see it.

## Formal statement

The layer is the object all of these statements are about, and its two design choices are the whole of the architecture's inductive bias.

![[Convolutional network (definition)]]

The first consequence is the symmetry of one layer, and of a composition of them.

![[A convolutional layer is equivariant to the shifts of its grid]]

The two theorems of [[yarotsky2022universal]] say what the architecture can approximate, with and without pooling, in the continuum limit of an infinitely fine grid and an infinitely large domain. Without pooling the equivariance of the layers is the exact condition on the target:

![[A convnet without pooling approximates a map if and only if the map is translation equivariant]]

With pooling the condition on the target disappears, because the architecture has lost the symmetry:

![[A convnet with pooling approximates every continuous map]]

The wide limit says what weight sharing is worth when the network is not trained but sampled from its prior:

![[In the wide Bayesian limit without pooling weight sharing changes nothing]]

And what is left of the benefit on a trained finite network is a conjecture of the source that measured the gap:

![[Equivariance may explain why a finite convolutional network beats its infinite-channel limit]]

Two results of later papers bear on this conjecture, and neither settles it. [[lee2020finite]] report a controlled test in which a wide equivariant network, near the kernel regime, does not act as if it used its equivariance:

![[A wide equivariant network is as fragile to crops and shifts as a fully connected one]]

And [[naveh2021self]] report and explain, in a linear teacher-student model whose teacher has weight sharing, a gap of the same kind — a finite convolutional network beating the Gaussian process of its infinite-channel limit — in a setting where the mechanism is feature learning rather than the translation structure of an image:

![[On a linear teacher with weight sharing a finite convolutional network beats its Gaussian process]]

## Evidence and limits

**What is proved.** Three of the four statements are about what can be represented in a limit, and one is an identity. [[A convolutional layer is equivariant to the shifts of its grid]] is an algebraic identity of [[cohen2016group]]'s Eq. (8): substituting the shifted position for the summation variable turns a translation followed by a correlation into a correlation followed by a translation, and it holds for every choice of the filter coefficients — not for the best ones, and not only in a limit. [[In the wide Bayesian limit without pooling weight sharing changes nothing]] is about the network drawn from its Gaussian prior at initialization, not about trained weights. [[A convnet without pooling approximates a map if and only if the map is translation equivariant]] and [[A convnet with pooling approximates every continuous map]] are the source's Theorems 3.1 and 3.2, and "limit point" there is the source's Definition 3.2 and Definition 3.4: for every receptive field, every compact set of signals and every accuracy there is a convnet with grid spacing below any bound and spatial range above any bound that is within that accuracy, uniformly on the compact set. The construction assembles the approximator from copies of one finite-range convnet, translated over the finitely many grid translations that fit the cutoff — Eq. (3.28) of the source sums the finite-range convnet over the grid translations up to the cutoff, and it is not an integral over the translation group — and the source says that a finite convnet on a bounded domain does not carry the full translation symmetry, so the result holds only in that limit (Section 3). Neither theorem gives a rate, a bound on the receptive field, or a bound on the number of samples. [[A convnet without pooling approximates a map if and only if the map is translation equivariant]] assumes a [[Translation-equivariant target]] and is an equivalence, so it also says that a target without the symmetry is out of reach of every convnet without pooling; [[A convnet with pooling approximates every continuous map]] assumes nothing about the target and is stated for maps to the reals, not to signals.

**What the wide limit says.** [[In the wide Bayesian limit without pooling weight sharing changes nothing]] is a theorem of [[novak2019bayesian]] about the Gaussian process at initialization, in the limit of infinitely many channels in every hidden layer, with circular padding and no pooling; it says nothing about a trained network and nothing about finite width. Its own source confirms the same equivalence experimentally in trained networks in the limit of large width, and reports that with pooling a locally connected network gives the same Gaussian process as a convolutional network with the top layer vectorized, up to a scaling of the output (Section 5.1).

**What is measured.** The one measured benefit in the opened sources is [[cohen2016group]]'s, on trained networks at an approximately fixed parameter count. On rotated MNIST a $p4$ convolution with pooling over rotations reaches 2.28% test error against 5.03% for the planar baseline it replaces, with the number of filters divided by two so that the parameter count is left approximately invariant (Table 1, Section 8.1); on CIFAR-10 the same substitution is made in two baseline architectures, the All-CNN-C of Springenberg et al. (2015) and a 44-layer residual network, with the filters divided by roughly $\sqrt{8}$ for $p4m$: 7.59% against 9.44% at 1.22M parameters against 1.37M, and 6.46% against 9.45% at 2.62M against 2.64M (Section 8.2, Table 2). [[novak2019bayesian]] reports the other side of the ledger: on CIFAR-10 a convolutional network trained by stochastic gradient descent reaches 24.76% test error against 32.86% for its Gaussian process, with no such gap for fully connected or locally connected networks (Table 1, Figure 7), and conjectures that equivariance contributes to the gap. The source reports the counter-evidence itself, citing a study that found equivariance not to give a substantial gain in a different setting (Section 5.3).

**What no opened source contains.** No sample-complexity result. No result on how many samples a convolutional network needs, on which the architecture helps, beyond the test errors above; the abstract of [[cohen2016group]] says "reduces sample complexity" and its experiments report test error at a fixed training set. No result on how a trained network's samples needed compare with those of a locally connected network of the same depth. No theorem that equivariance causes any accuracy gap: the only statement of that kind is a conjecture, filed as such.

**No figure.** No figure of the wiki plots the functions on this page or the equivariance of a layer, so the page shows none; the figures that exist are simulations of least squares, random features, tangent kernels and gradient descent on separable data.

## Relation to other ideas

The architecture is the subject of [[Convolutional networks]], which states what its layers can represent at fixed weights and pooling and links here for what its structure assumes about the data. The same structure at other groups is the subject of [[Equivariant networks]] and of [[Geometric deep learning]]; the general question of which symmetric functions an architecture can represent is [[Universality of invariant and equivariant networks]], where the symmetry group is a permutation group rather than the shifts of a grid and the answers are of the same form: a sum-decomposition is universal, and a network that maps each element on its own is not.

The symmetry-free version of the question is the [[Universal approximation theorem]]: a single hidden layer approximates every continuous function on a compact set. The convolutional results above differ from it in that the target is restricted to one symmetry class, and the architecture's power is measured against that class rather than against all continuous functions. [[Weight sharing breaks the universality of a convolutional network at every depth]] is the same point on a finite grid, at shared weights, for the score functions of [[cohen2016convolutional]]: sharing costs universality and leaves depth efficiency intact.

The kernel side of the architecture is [[Convolutional kernels]], planned, and the empirical gap that the kernel limit leaves open is [[The convolutional neural tangent kernel falls a few points short of the network on CIFAR-10]]. The fixed, mathematically analysed cascade with the invariances of a convolutional network is the planned page [[Scattering transform]], and the general question of how an architecture's design encodes assumptions about the data is [[Inductive bias of architectures]].