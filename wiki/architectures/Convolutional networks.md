---
type: architecture
summary: "How shared filters respond to shifts, how padding affects that symmetry and which functions a convolutional network can represent."
aliases: [CNN, Convolutional neural networks]
home: "[[Architectures]]"
prerequisites: []
review: draft
---

> [!claim]
> A shared filter applied at every position moves its response with the input on a periodic grid, but zero padding can break this symmetry at the edges ([[cohen2016group]], [[hwang2026universal]]).

A **convolutional network** looks for the same pattern at many positions. Each filter reads a small window, its *receptive field*, and reuses the same coefficients as that window moves. Imagine shifting a row of pixels five places to the right. Will the filtered row be exactly the one you would get by filtering first and then shifting the result? The answer depends on what the filter reads when its window crosses an edge.

## Definition

![[Convolutional network (definition)]]

In the figure, the shift always moves values that pass the right edge back to the left. The **padding** determines what the filter reads outside the row. Circular padding treats the two ends as neighbours. Zero padding fills all positions outside the row with zeros.

```widget
id: shift-and-filter
caption: Shift and [[Convolutional network (definition)|average]] in both orders, with circular or [[A fully convolutional network with zero padding is universal at depth two, three or d minus one|zero padding]].
```

Set **Layers** to 1 and **Shift right by** to 5. The original signal starts with 4 and 3 and ends with 4. The filter gives the centre half the weight and each neighbour a quarter. At position 0 the first output is 3.75 with circular padding and 2.75 with zero padding. The dot at position 5 shows that value after the shift. Shift first and the same pixel now has both neighbours, so the line passes through 3.75 in either padding mode.

When the two orders agree for every input and shift, the layer is *translation equivariant*. The output moves by the same amount as the input. The argument in [[cohen2016group]], Eq. (8), applies when the shift preserves the grid. For the consequences of this symmetry see [[Inductive bias of convolution]] and [[Scattering transform]].

Many classifiers also pool nearby values and end with dense layers. For example, the Conv-2, Conv-4 and Conv-6 networks in the [[Lottery ticket hypothesis|lottery ticket experiments]] on [[CIFAR-10]] apply max pooling after each pair of convolutional layers and finish with two fully connected layers ([[frankle2019lottery]], Section 3).

## What its structure assumes

**Local connections and shared coefficients.** A filter of size $3 \times 3$ on an image with three channels reads 27 numbers. A layer of 64 such filters has $3 \times 3 \times 3 \times 64 = 1728$ filter coefficients, plus 64 biases if each filter has a bias. A larger image requires more applications of each filter and leaves that count unchanged. A locally connected layer can learn separate coefficients at each position ([[cohen2016group]], [[cohen2016convolutional]]).

**Which functions does sharing rule out?** The answer depends on the architecture. In the models of [[cohen2016convolutional]], the input consists of patches drawn from a fixed set of templates. A *grid tensor* records the score the network assigns to each possible tuple of templates. The hidden layers apply $1 \times 1$ filters and pool the results.

![[Shared weights prevent universality in the grid tensor models of Cohen and Shashua]]

For a shallow network in this family, permuting the patches leaves the score unchanged. For the deep network, swapping the first half of the patches with the second leaves it unchanged. Any score that distinguishes a pair of inputs related by the corresponding swap is out of reach. The [[A fully convolutional network with zero padding is universal at depth two, three or d minus one|zero-padding theorem]] below studies a different network, with filters that mix adjacent positions and an output at every position.

## Theory specific to it

**What changes when positions have separate weights?** For the same grid of templates, [[cohen2016convolutional]] also study locally connected layers. Now the choice of activation and pooling matters.

![[A convolutional rectifier network with max pooling realizes every grid tensor on a finite set of templates]]

The width in the construction is sufficient. The paper does not claim it is the smallest possible. With rectified linear units, max pooling allows arbitrary scores on the grid under the stated assumptions, whereas average pooling limits the rank of a matrix formed from the scores.

**How much width can depth save?** The comparison in the next result asks how many channels a shallow network needs to express the same score as a deep one.

![[Depth efficiency of a convolutional rectifier network with max pooling is incomplete]]

For the rectifier network with max pooling, both extremes occur. Some deep networks require a very wide shallow network to reproduce their scores. Under the stated assumptions on the templates and the distribution of the weights, a single shallow channel can also suffice with positive probability.

**What changes with zero padding?** The fully convolutional networks of [[hwang2026universal]] keep the spatial grid throughout. The same filter acts at every position, including the edges, as in the figure. The network has no dense output layer.

![[A fully convolutional network with zero padding is universal at depth two, three or d minus one]]

Here the goal is to approximate a continuous map from an input tensor to an output tensor of the same spatial length. Such a map may distinguish the end of a row from its middle. The authors explain how the boundary breaks the shift symmetry and how that information can travel inward, one layer at a time ([[hwang2026universal]], Remark 10). The figure shows the boundary effect. The approximation theorem also allows the number of channels to grow and requires a continuous, non-polynomial activation between layers.

**How it trains in practice.** He and colleagues compare plain networks with networks that add [[Residual connections|shortcuts]] across blocks of layers. Their plain networks exhibit the degradation problem on both [[CIFAR-10]] and [[ImageNet]] ([[he2016deep]]).

![[Deep plain convolutional networks show a degradation problem]]

![[A plain convolutional network of 34 layers has a higher training error than one of 18 on ImageNet]]

In those runs the deeper plain network has higher error even on the training set. He and colleagues report healthy gradient norms and suggest a possible explanation in [[Deep plain networks have exponentially low convergence rates]]. They also measure the improvement from shortcuts on [[Identity shortcuts beat plain convolutional networks of the same depth and size on ImageNet|ImageNet]] and [[Identity shortcuts beat plain networks of the same depth and size|CIFAR-10]]. The 1202-layer model in their CIFAR-10 experiment is a [[A 1202-layer residual network fits CIFAR-10 without optimization difficulty|residual network]]. The effect of removing shortcuts on the loss surface is studied in [[Removing the shortcuts of a residual network makes its loss surface chaotic at depth]].

**What it does with random labels.** The training and test accuracies of the convolutional networks in [[zhang2017understanding]] tell different stories.

![[Deep networks fit random labels]]

On CIFAR-10 with random labels, Inception reaches 100% training accuracy and AlexNet reaches 99.82%. Both are close to chance on the test set. With weight decay, Inception still fits the random labels but AlexNet fails to converge ([[Explicit regularization does not reliably prevent fitting random labels]]). With partly random labels the network reaches its best validation accuracy before it fits the training set and the complexity of the learned function grows as it moves from the real labels to the noise ([[Networks learn simple patterns before fitting random labels]]). The first-layer filters of the two-layer networks of [[maennel2020what]] stay aligned with the input patch covariance throughout training, on real and on random labels alike ([[First-layer filters stay aligned with the input covariance during training]]), the empirical counterpart of the alignment theorem [[First-layer weights trained on random labels align with the input covariance]], which [[maennel2020what]] states for a first layer that is fully connected or convolutional on non-overlapping patches, with Gaussian inputs and an orthogonally invariant initialization, and which its proof takes under invariance under the full orthogonal group. None of this is specific to the convolution: the same fits happen on multilayer perceptrons ([[Deep networks fit random labels]] names both architectures).

**What the kernel limits say.** The infinite-width theory of [[arora2019exact]] has a convolutional form:

![[The convolutional neural tangent kernel falls a few points short of the network on CIFAR-10]]

On CIFAR-10 the exact 11-layer convolutional neural tangent kernel reaches 77.43% test accuracy against 82.92% for the network of the same architecture, a gap of five to six points that the authors read as evidence that finite width has benefits. Scaling a VGG-11 or a ResNet-18 up until its training becomes lazy lowers its test accuracy far below that of the ordinary network, and [[chizat2019lazy]] reports that the linearized model does not explain the accuracy of the model at scale one, and that the performance of networks trained in the lazy regime degrades and does not exceed that of some classical linear methods ([[Lazy training degrades the accuracy of convolutional networks]]).

**What the results leave open.** The expressivity results compare functions attainable by a choice of weights. The experiments measure which functions training finds at particular depths and widths. The approximation theorems alone give no guarantee that training will find the approximating weights.

## Open questions

The questions below are open for the convolutional network, as stated by the sources that raise them.

- **Why does the plain network degrade with depth?** The experiments of [[he2016deep]] motivate the conjecture [[Deep plain networks have exponentially low convergence rates]]. The authors leave the cause open in Section 4.1.
- **Is depth efficiency more frequent with more channels?** The source of [[Depth efficiency of a convolutional rectifier network with max pooling is incomplete]] observes in a simulation that depth efficiency becomes more frequent as the number of hidden channels grows, and leaves a complete formal analysis to future work (Section 5.5.2).
- **What is the minimum depth for other kernel sizes?** The depth count of [[A fully convolutional network with zero padding is universal at depth two, three or d minus one]] is for a kernel of size three; Remark 12 of [[hwang2026universal]] says the argument extends to any kernel size for which the constant function propagates fast enough from the edge to the centre, without proving it, and the paper lists striding, dilation and pooling as open (Section 6).
- **Do the covering templates exist?** The universality results of [[cohen2016convolutional]] assume templates whose grid fixes the score function everywhere, and argue for their existence from the statistics of natural image patches (Appendix A); the argument is not a theorem, and no result here proves that the assumption holds for the images these networks are trained on.
- **What does the architecture learn beyond the kernel regime?** The kernel results above hold at infinite width; what a finite convolutional network trained on real data learns is the open question [[Feature learning in deep non-linear networks]] states for networks in general, and no result answers it for this architecture.
