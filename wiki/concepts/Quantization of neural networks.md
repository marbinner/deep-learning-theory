---
type: concept
summary: Storing the weights and activations of a network in a few bits, the error that adds, and the settings in which the accuracy of the network survives it.
home: "[[Optimization]]"
prerequisites: []
frameworks: []
models: []
architectures: ["[[Convolutional networks]]", "[[Transformers]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> Replacing each weight and activation of a network by one of a fixed, small set of levels changes a value inside the range by at most half the step between levels, and clamps a value outside the range to an end of it, where it can change by more; the measured convolutional classifiers change by less than a percentage point at 8 bits but lose more at 4, while transformer language models of several billion parameters lose perplexity at 8 bits, which the source of that measurement attributes to a few large-magnitude feature dimensions.

**Quantization of neural networks** is the replacement of the floating-point weights and activations of a network by values from a small, fixed set, so that the model is stored and run in fewer bits. A 32-bit value takes four bytes; an 8-bit value takes one, and a matrix multiplication on 8-bit integers is cheaper on the hardware that serves models than the same multiplication on floating-point numbers; the source of [[Uniform affine quantization]] gives the memory and computation saved by the change of width ([[nagel2021white]], Section 1). The gain is not free: every weight and every activation moves to the nearest level of a grid, the outputs of the network move with them, and how far the accuracy moves is the subject of this page. Quantization sits beside pruning, which removes weights rather than coarsening them, and beside [[Low-precision training]], which rounds the arithmetic of training itself rather than the stored model.

## Intuition

A fixed-point or integer format has a finite set of representable values. With $\kappa$ bits there are $2^{\kappa}$ of them, so a real value is replaced by the nearest member of a set that has $2^{\kappa}$ members. For $\kappa = 8$ that is $256$ levels and for $\kappa = 4$ it is $16$; the step between neighbouring levels is the width of the range the levels cover divided by $2^{\kappa}-1$, and it roughly doubles with every bit that is removed. The same number of levels spread over a wider range is a coarser grid, so the error of a quantizer is set by the range it has to cover as much as by the number of bits.

Two errors arise from that, and they pull in opposite directions. If a value lies between two levels, rounding sends it to the nearer one, and the error is at most half a step; if a value lies outside the range, it is clipped to the end of the range and the error can be larger. Widening the range reduces clipping and raises the size of the step, so a quantizer that covers everything that occurs is not the one with the smallest rounding error. The source of [[Uniform affine quantization]] makes this trade-off the reason its range is chosen by minimizing the error of the tensor rather than by taking its largest value ([[nagel2021white]], Sections 3.1 and 2.2).

The granularity of the quantizer decides which values share a range. A per-tensor quantizer has one scale for the whole tensor; if its range is set from the largest entry, one outlier widens the step of every other entry. A per-channel quantizer gives each output channel its own scale, which costs hardware support and reduces the error when the channels differ in magnitude. Weights are known after training and can be quantized offline with the full tensor in view. Activations depend on the input and are only known at run time, so their ranges are estimated from a calibration set, and the same network can have a different activation quantizer for a different input distribution ([[nagel2021white]], Sections 2.2.3, 2.4.2 and 3.1).

The error can be reduced by training the network for it. [[Quantization-aware training]] simulates the quantizer in the forward pass and lets the parameters move to values that the quantizer represents well; [[Post-training quantization]] leaves the trained parameters where they are and chooses only how to represent them. The two are not exclusive: the source trains quantization-aware training from a floating-point network and initializes its quantizers with a post-training method ([[nagel2021white]], Sections 4.3 and 4.4).

## The smallest model that shows it

Take one real value $r$ and a uniform quantizer of $\kappa$ bits whose range has width one. The step is $s = 1/(2^{\kappa}-1)$, and [[The rounding error of a uniform quantizer is at most half a step]] says that a value inside the range moves by at most $s/2$. At $\kappa = 8$ the step is about $0.0039$ and no value moves by more than about $0.0020$; at $\kappa = 4$ the step is $1/15 \approx 0.067$ and a value can move by $0.033$, about sixteen times as far. Removing four bits multiplies the bound by about sixteen, and it also multiplies by about sixteen the spacing of the levels that the network has to work with.

The same arithmetic applies to a tensor. A weight matrix whose entries lie between $-0.1$ and $0.1$ and is quantized to 8 bits per tensor has a step of about $0.2/255 \approx 0.00078$, so no weight moves by more than $0.00039$; a single weight of magnitude $10$ and one of magnitude $-10$ in the same tensor would widen the range to about $20$ and the step to $0.078$, and the small weights would then move by up to $0.039$, a hundred times as far as they need to. This is the argument for per-channel quantization, and the source of [[Uniform affine quantization]] reports that per-channel weight quantization improves accuracy when the channels differ in range ([[nagel2021white]], Sections 2.2.3 and 2.4.2). The large-magnitude features that the transformer result below describes matter because they widen the range of the quantization distribution, so that most bins are empty and small values are quantized to zero ([[dettmers2022llm]], Section 4.2).

What the scalar picture does not show is what happens to the output of a deep network when every weight moves by a bounded amount. The error of one weight is bounded, but the output depends on a product of layers, and the bound on one value says nothing about the sum of many such errors through the layers. The empirical results below measure how far the accuracy of the network moves, and the gap between the per-value bound and the accuracy of a quantized network is the reason the subject is empirical as well as mathematical.

## Formal statement

The scheme that this page is about is the uniform affine one: a scale, a zero-point and a bit-width, with round-to-nearest inside a range and a clamp at its ends.

![[Uniform affine quantization]]

The error that the scheme adds to a value, or to a tensor entry by entry, is what the rest of the page bounds and measures.

![[Quantization error]]

For a value inside the range, the proposition below bounds the error by half the step; it is a property of the quantizer and holds whatever the network, the data or the sizes are.

![[The rounding error of a uniform quantizer is at most half a step]]

The two procedures that choose the quantizer differ in whether they change the parameters. Post-training quantization leaves the trained network where it is; quantization-aware training moves the parameters while the quantizer is simulated.

![[Post-training quantization]]

![[Quantization-aware training]]

The first measurement is of the post-training pipeline at 8 bits on convolutional classifiers.

![[Eight-bit post-training quantization stays within 0.7 percent of floating-point accuracy on the models measured]]

At a lower width the same pipeline loses more of the accuracy, and the size of the loss is not the same for every architecture.

![[Four-bit weight quantization loses more accuracy than eight-bit on the convolutional classifiers measured]]

The measurement on transformers is the other side of the record: the same width of quantization does not stay close to floating point as the models grow.

![[Eight-bit quantization of transformer language models degrades with scale]]

The source accounts for that failure by a property of the hidden states, which the next result records.

![[Large-magnitude outlier features in transformer language models are confined to a few dimensions and are critical to their performance]]

## Evidence and limits

The post-training pipeline above changes the accuracy of the five ImageNet classifiers by less than a percentage point at 8 bits without retraining them (0.73 points for MobileNetV2 with per-tensor weight quantization, 0.56 with per-channel), and the same pipeline at 4 bits loses more, in the result above, which is where the source's per-channel and cross-layer corrections matter ([[nagel2021white]], Sections 3.2 and 3.6, Table 6). The measurement is of one pipeline on five networks and one dataset, and it is a statement about validation accuracy, not a bound on the loss of an arbitrary network.

The transformer result is the other side. At 8 bits, the absmax, row-wise and zeropoint quantizers that the source compares raise the C4 validation perplexity above the 32-bit model at every size from 125 million to 13 billion parameters, and at 13 billion parameters they are worse than at 6.7 billion, which is the failure the source's analysis of the outlier features above accounts for ([[dettmers2022llm]], Sections 3.4 and 4.2). Its own method multiplies those outlier dimensions in 16 bits and the rest in 8, and keeps the floating-point perplexity at the sizes it tests. The finding is about the quantizers compared and the models tested; it does not say that 8-bit storage fails for transformers in general, and the source's mixed-precision method is itself an 8-bit method for 99.9% of the values.

The per-value bound is not a bound on the network: the output depends on products and sums of many weights, and the bound on each of them does not compose into a bound on the accuracy. Nothing on this page shows that the error of the output is bounded by the error of the weights, and nothing shows that a network which survives 8 bits survives 4; the bit-width at which a given network fails is what the measurements above record.

What the results do not cover is training. Both measurements quantize a network after training and evaluate inference; the source of the transformer result says that 8-bit training and fine-tuning at scale are not studied there ([[dettmers2022llm]], Section 6), and the source of the convolutional pipeline studies training with simulated quantization but reports its accuracy as a separate procedure ([[nagel2021white]], Sections 4 and 4.5). The numerical formats of training, including 8-bit floating point and the accumulation of gradients in low precision, are the subject of [[Low-precision training]] rather than of this page.

## Relation to other ideas

- **Pruning and quantization.** Pruning removes weights and quantization coarsens the weights that remain. The two are combined in [[Pruning and quantization compression]], which stores a subset of the weights and a codebook of values; the codebook is a set of values chosen for the layer, rather than levels fixed by a scale. The compression procedure is the one behind [[A compressed model has a non-vacuous test error bound on ImageNet]], where the length of the compressed description is the complexity term of a bound ([[zhou2019imagenet]], Section 4).
- **Compression bounds.** [[Compression bounds]] bound the test error of a model by its training error plus a term in the length of its description. Quantization is one of the ways a trained network is made short enough for such a bound to be non-vacuous, and the length of the description of the weights — the locations of the surviving weights, the codebook and the quantized values — is the complexity term of the bound. A quantizer with fewer levels gives a shorter description and a larger quantization error, so the two uses of the same number of bits pull in opposite directions.
- **Low-precision training.** [[Low-precision training]] is about the precision of the arithmetic during training, including the accumulation of gradients and the storage of the optimizer state; quantization of a trained network is about the representation of the model that is served. The straight-through estimator that quantization-aware training uses is a way to train through a quantizer.
- **Model efficiency.** Quantization is one of the ways a model is made to fit a device, beside pruning and the design of efficient architectures. The source of the post-training pipeline frames quantization as a trade-off between latency and power on one side and accuracy on the other: it reduces the cost of inference, and the noise it adds can lower accuracy ([[nagel2021white]], Section 1).
