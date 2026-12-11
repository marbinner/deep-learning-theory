---
type: paper
title: "Batch Normalization Biases Residual Blocks Towards the Identity Function in Deep Networks"
authors: [Soham De, Samuel L. Smith]
year: 2020
venue: "NeurIPS 2020"
arxiv: "2002.10444"
summary: Explains why batch normalization makes deep residual networks trainable, by showing that it downscales the residual branch at initialization, and uses this to propose SkipInit, which recovers the benefit without normalization.
review: draft
---

## What it shows

- Section 2.1: at initialization, with one linear layer on each residual branch whose weights are drawn from a Gaussian with variance two over the fan-in, the variance of the hidden activations grows linearly with the layer index when the residual branch is normalized, while the output of the branch has variance approximately one. The normalization therefore suppresses the branch in variance by a factor of the layer index — a factor of its square root in the activations — so the branch contributes a $1/(l+1)$ fraction of the variance of the block's output and deep normalized blocks are dominated by the skip connection.
- Section 2.1: without normalization the same residual branch has variance equal to the input's, so the variance of the activations doubles at each block, and the branch and the skip connection contribute equally.
- Section 2.2: SkipInit. A learnable scalar multiplier is placed at the end of each residual branch and initialized to a constant; the paper reports that deep residual networks train without normalization when that constant is at most $1/\sqrt{D}$, where $D$ is the number of residual blocks, and recommends zero, which makes the block the identity at initialization and the scheme independent of depth. It is designed for residual networks with an identity skip connection, such as ResNet-V2 and Wide-ResNet.
- Section 2.3 and Table 1: on CIFAR-10, Wide-ResNets of 16, 100 and 1000 layers, trained for 200 epochs at batch size 64, reach optimal test accuracies of $93.5$, $94.7$ and $94.6$ per cent with batch normalization, $93.3$, $94.2$ and $94.3$ per cent with SkipInit initialized to zero, and $93.0$, $94.2$ and $94.2$ per cent with SkipInit initialized to $1/\sqrt{D}$. With the multiplier initialized to one the 100- and 1000-layer networks do not train, and neither does the 1000-layer network when the residual block is divided by $\sqrt{2}$ instead.
- Section 3: batch normalization allows training at larger batch sizes and with larger learning rates than SkipInit, which in turn allows larger learning rates than no normalization, but at small batch sizes the optimal learning rates of all three are similar and batch normalization does not benefit from large learning rates. SkipInit reaches smaller training losses than batch normalization for batch sizes below about one thousand.
- Section 4 and Figure 4: Regularized SkipInit, which adds biases to the convolutions and a dropout layer before the softmax, outperforms batch normalization on the test set when the batch size is small.
- Section 5 and Table 2: on ImageNet with ResNet50-V2, trained for 90 epochs, SkipInit with biases reaches top-1/top-5 validation accuracies of $74.9/91.9$, $74.6/91.8$ and $70.8/89.2$ per cent at batch sizes 256, 1024 and 4096, against $75.0/92.2$, $74.9/92.1$ and $74.9/91.9$ per cent for batch normalization and $74.8/91.8$, $74.6/91.7$ and $73.0/90.6$ per cent for Fixup.
- Appendix F and Table 7: on ImageNet with ResNet50-V1, which has no identity skip connection through the block, Regularized SkipInit reaches $70.0/89.2$, $68.4/87.8$ and $68.2/87.9$ per cent at batch sizes 256, 1024 and 4096; adding a scalar bias before the final ReLU of each block raises this to $75.2/92.4$, $74.9/92.0$ and $70.8/89.6$ per cent.

> [!notation]
> - $D$ — the number of residual blocks of the network, which the source writes `d`.

## Limits

- The analysis of Section 2.1 is at initialization, in expectation over the weights, and for the forward pass; the paper argues that a branch downscaled on the forward pass is downscaled on the backward pass, and measures the variance at initialization in Figure 2 rather than proving a statement about training.
- The CIFAR training experiments are on CIFAR-10 and CIFAR-100 with Wide-ResNets, trained by SGD with heavy-ball momentum and an L2 penalty of $5 \times 10^{-4}$. Among them the paper tests no architecture other than Wide-ResNets, no optimizer other than SGD with heavy-ball momentum and no data other than CIFAR-10 and CIFAR-100. Section 5 and Appendix F test ResNet50-V2 and ResNet50-V1 on ImageNet.
- SkipInit is designed for residual networks with an identity skip connection. On ResNet-V1 the paper finds Regularized SkipInit worse than batch normalization and Fixup at every batch size, and reports that a variant with an additional scalar bias before the final ReLU exceeds Fixup at batch sizes 256 and 1024 but not at 4096.
- The paper does not prove that the downscaling of the residual branch is the only benefit of batch normalization; it argues for it from the variance measurements, from Table 1 and from the experiments of Appendix D in which variants that do not downscale the branch fail to train at 1000 layers.
