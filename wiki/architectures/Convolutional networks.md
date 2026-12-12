---
type: architecture
summary: "Theory specific to networks with local, shared filters."
aliases: [CNN, Convolutional neural networks]
home: "[[Architectures]]"
prerequisites: []
review: draft
---

> [!claim]
> A convolutional network — layers of convolution over the spatial positions of a tensor, one kernel shared by every position and applied channel by channel — reads a window of spatial positions with the same coefficients at every position. Its expressive power turns on the activation and the pooling: at unshared weights it is universal under covering templates with rectified linear activation and max pooling and with linear activation and product pooling, and it is not universal with rectified linear activation and average pooling; at shared weights it is not universal at any depth ([[cohen2016convolutional]]).

The **convolutional network** is the architecture of the vision models that most of the empirical results in this wiki are measured on: the plain nets of [[he2016deep]], the residual nets of [[he2016deep]], the Conv-2/4/6 nets of [[frankle2019lottery]] and the networks of [[zhang2017understanding]], [[arora2019exact]] and [[maennel2020what]]. Its structure is two design choices over a dense layer: each output entry reads only a local neighbourhood of the input — a window of spatial positions and of channels, the receptive field — and the same kernel, the same coefficients, is used at every position of that window. The first choice is the receptive field and the second is the weight sharing that a convolution has and a locally connected layer does not; the papers cited below state what each of them does to what the network can represent, and neither states an assumption about the data. This page collects what is known about the architecture itself: what it is, what its structure rules out, and the theory that is specific to it. The theory that holds for any architecture — the kernel limits of [[arora2019exact]] for wide networks, double descent, mode connectivity — is stated on its own pages and linked from here.

## Definition

A convolutional layer maps a tensor of $c$ channels over a grid of spatial positions to a tensor of $c'$ channels over the same grid: each output entry is one kernel applied to a window of the input, the window spanning $k$ spatial positions and all $c$ channels, and the same kernel is used at every position of the grid:

$$f(x)_{j, o} = \sum_{i=1}^{c} \sum_{p} K^{(i, o)}_p \, x_{i, j + p} + b^{(o)},$$

where $x_{i, j}$ is the entry of channel $i$ at position $j$, $K^{(i, o)}_p$ is the coefficient of kernel $o$ at offset $p$ within the window for channel $i$, and $b^{(o)}$ is the bias of output channel $o$. A **convolutional network** is a composition of such layers with one pointwise activation $\varphi$ applied to every entry between them, and with a pooling layer — a local aggregation such as the maximum or the average over a window — wherever one is used; the output layer may be dense. The input is a tensor: $c$ channels over a one- or two-dimensional grid of spatial positions.

The architecture is specified by four choices, and none of them mentions the data: the kernel sizes, the number of channels per layer, the pooling layers and the activation. The number of trainable parameters of a layer is the number of coefficients of its kernels, $k \cdot c \cdot c'$ for a kernel of width $k$ and all channels, and not the product of the widths of the two tensors: this is the weight sharing that makes the layer a convolution rather than a locally connected layer. The two choices that the theorems below turn on are the activation and the pooling: [[A convolutional rectifier network with max pooling realizes every grid tensor on a finite set of templates]] shows that the expressive power of the architecture depends on both, and that the answer changes between the rectified linear unit with maximum pooling and the rectified linear unit with average pooling.

Two forms of the architecture are named on their own pages. The **residual network** of [[he2016deep]] adds an identity shortcut around each pair of convolutional layers, so that a block computes the input plus a residual function; the page is [[Residual connections]]. The **fully convolutional network** of [[hwang2026universal]] is a composition of convolutional layers with zero padding and no dense layer, mapping a tensor of $c$ channels over $d$ positions to one of $c'$ channels over the same $d$ positions; its universality is [[A fully convolutional network with zero padding is universal at depth two, three or d minus one]]. The invariances that the architecture encodes — locality, and approximate translation invariance through pooling — are the subject of the planned pages [[Inductive bias of convolution]] and [[Scattering transform]].

The experiments that give this page its empirical content use the architecture as practitioners did in the papers cited. The plain nets of [[he2016deep]] are stacks of convolution, batch normalization and rectified linear layers without shortcuts, of 18 to 1202 layers, trained on [[ImageNet]] and on [[CIFAR-10]] with stochastic gradient descent and momentum. The Conv-2/4/6 nets of [[frankle2019lottery]] have two, four and six convolutional layers followed by two fully connected layers, trained on [[CIFAR-10]]. The two-layer networks of [[maennel2020what]] have 256 convolutional filters followed by 64 fully connected nodes.

## What its structure assumes

**It reads a window, and it shares the coefficients.** The convolution reads a window of spatial positions, so an output entry depends on the input only through its receptive field; the kernel is shared, so the same coefficients produce every output entry at every position. Neither is stated as an assumption about the data by [[cohen2016convolutional]] or by [[hwang2026universal]]; both describe the architecture and ask what its layers can represent. The sharing is what makes the layer a convolution rather than a locally connected layer, and it costs parameters: a dense layer over an image of $3 \times 32 \times 32$ pixels has a parameter per input–output pair, while a convolution of 64 kernels of width three has $3 \times 3 \times 3 \times 64$ coefficients, however large the image is. What the window buys is the subject of the planned page [[Inductive bias of convolution]]; what sharing costs at unshared-versus-shared weights is the first result below.

**At shared weights it is not universal, at any depth.** Cohen & Shashua state their universality results for networks whose convolutions are locally connected, with unshared weights per spatial position. Share the coefficients and the expressiveness collapses:

![[Weight sharing breaks the universality of a convolutional network at every depth]]

The obstructions are symmetries the shared decompositions force on the score function: a shallow network with shared weights produces only grid tensors that are symmetric under every permutation of their modes, and a deep one only tensors invariant under swapping the two halves of their modes. Most tensors have neither property. The theorem of [[hwang2026universal]] below is about a different aspect of the architecture: it is stated for fully convolutional networks — zero-padding convolutional layers with a kernel of size three, the same kernel at every position — and says nothing about weight sharing.

**Its structure also rules functions out at unshared weights.** With rectified linear activation and average pooling, neither the shallow nor the deep network of [[cohen2016convolutional]] is universal: the matrix arranged from the grid tensor of the score function has rank at most $2$ for the shallow network and at most $2 M^{N/4}$ for the deep one, and this stays true when the receptive field is widened while it still covers less than half the feature maps that precede it. This is part of [[A convolutional rectifier network with max pooling realizes every grid tensor on a finite set of templates]], which states the positive and the negative results together.

## Theory specific to it

**What it can represent.** Three results of [[cohen2016convolutional]] map the expressive power of the architecture as the activation and the pooling decide it. The positive result:

![[A convolutional rectifier network with max pooling realizes every grid tensor on a finite set of templates]]

Under covering templates and a non-degenerate first layer, the rectified linear unit with maximum pooling and the linear activation with product pooling each realize every grid tensor on a finite set of templates, the shallow network needing $Z \ge 2 M^N$ hidden channels. The negative result for average pooling is the rank bound above. The results are statements about representation: they say that a setting of the weights exists, not that training finds one, and they are stated on a grid of templates whose existence is assumed rather than proved.

The second axis of the same paper is depth efficiency: whether a deep network computes score functions that a shallow one cannot, at any size.

![[Depth efficiency of a convolutional rectifier network with max pooling is incomplete]]

With linear activation and product pooling, depth efficiency is complete: a random weight setting of the deep network gives, with probability one, a score function that a shallow network cannot realize with fewer than $\min\{r_0, M\}^{N/2}$ hidden channels. With rectified linear activation and maximum pooling it is not complete: the lower bound survives, but a positive-measure set of weight settings gives a score function that a shallow network with a single hidden channel realizes. The rank gap that gives the lower bounds also bounds the distance in the Frobenius norm, so the shallow network cannot approximate the score function of the deep one either.

On the continuous side, the universality of the fully convolutional form:

![[A fully convolutional network with zero padding is universal at depth two, three or d minus one]]

A fully convolutional network with zero padding and a kernel of size three approximates every continuous function on a compact set of tensors, uniformly, at depth two for a spatial dimension of at most two, three for three, and one less than the dimension above that; on some compact set one layer fewer does not suffice. The paper's account of why zero padding is in the theorem is that translation equivariance conflicts with the universal approximation property for tensor-to-tensor functions, that zero padding is a padding method that disrupts it, and that the asymmetry originating from the boundary propagates toward the centre and thereby makes the property achievable (Remark 10). The theorem is about approximation on a compact set, not about a network trained on a sample, and its depth count is for a kernel of size three.

**How it trains in practice.** The architecture is where the empirical results below were measured. The plain convolutional network of [[he2016deep]] shows the degradation problem on both data sets:

![[Deep plain convolutional networks show a degradation problem]]

![[A plain convolutional network of 34 layers has a higher training error than one of 18 on ImageNet]]

The deeper plain network fits the training set worse than the shallower one throughout training, and this is not overfitting, since the solution space of the shallower network is a subspace of its own. The source rules out vanishing gradients and conjectures the cause; the conjecture is filed as [[Deep plain networks have exponentially low convergence rates]], and the shortcut that answers the problem is measured on both data sets by [[Identity shortcuts beat plain convolutional networks of the same depth and size on ImageNet]] and by [[Identity shortcuts beat plain networks of the same depth and size]]. At a depth of 110 layers the shortcut-free network's loss surface is chaotic and its training stalls ([[Removing the shortcuts of a residual network makes its loss surface chaotic at depth]]), and a 1202-layer residual network trains without optimization difficulty ([[A 1202-layer residual network fits CIFAR-10 without optimization difficulty]]).

**What it does with random labels.** The convolutional networks of [[zhang2017understanding]] fit randomly labelled images as well as real ones:

![[Deep networks fit random labels]]

On CIFAR-10 the standard convolutional networks reach zero training error and test error at the chance level; on [[ImageNet]] the fit is near-perfect. Explicit regularization does not prevent the fits ([[Explicit regularization does not reliably prevent fitting random labels]]), and with partly random labels the network reaches its best validation accuracy before it fits the training set and the complexity of the learned function grows as it moves from the real labels to the noise ([[Networks learn simple patterns before fitting random labels]]). The first-layer filters of the two-layer networks of [[maennel2020what]] stay aligned with the input patch covariance throughout training, on real and on random labels alike ([[First-layer filters stay aligned with the input covariance during training]]), the empirical counterpart of the alignment theorem [[First-layer weights trained on random labels align with the input covariance]], which [[maennel2020what]] states for a first layer that is fully connected or convolutional on non-overlapping patches, with Gaussian inputs and an orthogonally invariant initialization, and which its proof takes under invariance under the full orthogonal group. None of this is specific to the convolution: the same fits happen on multilayer perceptrons ([[Deep networks fit random labels]] names both architectures).

**What the kernel limits say.** The infinite-width theory of [[arora2019exact]] has a convolutional form:

![[The convolutional neural tangent kernel falls a few points short of the network on CIFAR-10]]

On CIFAR-10 the exact 11-layer convolutional neural tangent kernel reaches 77.43% test accuracy against 82.92% for the network of the same architecture, a gap of five to six points that the authors read as evidence that finite width has benefits. Scaling a VGG-11 or a ResNet-18 up until its training becomes lazy lowers its test accuracy far below that of the ordinary network, and [[chizat2019lazy]] reports that the linearized model does not explain the accuracy of the model at scale one, and that the performance of networks trained in the lazy regime degrades and does not exceed that of some classical linear methods ([[Lazy training degrades the accuracy of convolutional networks]]).

**What it does not do.** The architecture has no built-in invariance beyond locality and the approximate translation invariance that pooling gives. Translation equivariance conflicts with the universal approximation property for tensor-to-tensor functions; [[hwang2026universal]] analyses the padding methods that disrupt it, zero padding among them, and shows that zero-padding convolutional networks have the property (Remark 10, Theorem 1). The theorems of [[cohen2016convolutional]] say nothing about which activation and pooling a trained network prefers: they compare what each can represent at unlimited size. And the empirical results above are measured at the depths, widths and data sets of the cited papers; no result here says how the architecture behaves at a scale none of them tried.

## Open questions

The questions below are open for the convolutional network, as stated by the sources that raise them.

- **Why does the plain network degrade with depth?** The source of [[Deep plain convolutional networks show a degradation problem]] and [[A plain convolutional network of 34 layers has a higher training error than one of 18 on ImageNet]] rules out vanishing gradients and conjectures exponentially low convergence rates ([[Deep plain networks have exponentially low convergence rates]]); it leaves the reason to future work, and the wiki has no result that proves or refutes the conjecture.
- **Is depth efficiency more frequent with more channels?** The source of [[Depth efficiency of a convolutional rectifier network with max pooling is incomplete]] observes in a simulation that depth efficiency becomes more frequent as the number of hidden channels grows, and leaves a complete formal analysis to future work (Section 5.5.2).
- **What is the minimum depth for other kernel sizes?** The depth count of [[A fully convolutional network with zero padding is universal at depth two, three or d minus one]] is for a kernel of size three; Remark 12 of [[hwang2026universal]] says the argument extends to any kernel size for which the constant function propagates fast enough from the edge to the centre, without proving it, and the paper lists striding, dilation and pooling as open (Section 6).
- **Do the covering templates exist?** The universality results of [[cohen2016convolutional]] assume templates whose grid fixes the score function everywhere, and argue for their existence from the statistics of natural image patches (Appendix A); the argument is not a theorem, and no result here proves that the assumption holds for the images these networks are trained on.
- **What does the architecture learn beyond the kernel regime?** The kernel results above hold at infinite width; what a finite convolutional network trained on real data learns is the open question [[Feature learning in deep non-linear networks]] states for networks in general, and no result answers it for this architecture.