---
type: result
summary: "On ImageNet, post-training quantization that reconstructs the output of one block of a classifier at a time costs less top-1 accuracy than the same quantization that reconstructs each layer on its own."
rigor: empirical
provenance: published
source: "[[li2021brecq]]"
locator: "Section 4.1, Table 1"
about: ["[[Quantization of neural networks]]"]
assumes: ["[[ImageNet]]", "[[Post-training quantization]]", "[[Uniform affine quantization]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, regime]
review: draft
---

Let a classifier of $L$ layers be trained in floating point and then [[Post-training quantization]] its weights to 2 bits with [[Uniform affine quantization]] — the first and the last layer at 8 bits, the precision the source's own tables give for its other 2-bit models, and the one the Method section says this statement takes for the ablation below — and let the rounding of the weights be chosen by matching the quantized model to the floating-point one on a calibration set of $1024$ images of [[ImageNet]]. Suppose the layers are grouped into consecutive groups, and that the rounding of the weights of one group is chosen to match the output of that group alone, the outputs of the other groups being those of the floating-point model. Then on MobileNetV2 the accuracy of the quantized model is the highest when the groups are the blocks of the network: the top-1 accuracy is $59.67\%$ with block-wise reconstruction, against $52.13\%$ with the layers reconstructed one at a time, $54.23\%$ with each stage of the network reconstructed at once and $40.76\%$ with the output of the whole network reconstructed. On ResNet-18 the source says the difference between the four is not significant, and its four numbers are $65.19\%$ layer-wise, $66.39\%$ block-wise, $66.01\%$ stage-wise and $54.15\%$ network-wise: the three that are not the network-wise one lie within $1.2$ points of each other, and the network-wise one lies $12.24$ points below the block-wise one.

```quote
We test four kinds of reconstruction granularity: Net-wise, Stage-wise, Block-wise, and Layer-wise [...] We conduct ImageNet experiments using MobileNetV2 and ResNet-18 with 2-bit weight quantization for all layers except for the first and the last layer. It can be seen from Table 1 that Block-wise optimization outperforms other methods. This result implies that the generalization error in net-wise and stage-wise optimization outweighs their off-diagonal loss. In ResNet-18, we find the difference is not significant, this can be potentially attributed to that ResNet-18 only has 19 layers in the body and the block size, as well as the stage size, is small, therefore leading to indistinct results.
```

## Method

The numbers are the four rows of Table 1 of the source for the two architectures, all measured the same way: the same 2-bit weight quantization, the same calibration set of $1024$ ImageNet training images at $224 \times 224$, and the same reconstruction procedure of the source (batch normalization folded into the preceding convolution and frozen, the rounding of the weights learned with Adam at a learning rate of $10^{-3}$ and the activation ranges at $4 \times 10^{-5}$, batch size 32, $2 \times 10^{4}$ iterations per block, and naive layer reconstruction for the layers that belong to no block). The accuracy is the top-1 accuracy on the ImageNet validation set. The source reports each row once, without a spread over runs.

The sentence of Section 4.1 does not say at what precision the first and the last layer are kept. Section 4.2 says it for the models of its Table 2, "the first and the last layer are kept with 8-bit", and Table 6 of Appendix B.1 lists the same two ends at 8 bits under the heading "Precision 2/8", whose ResNet-18 accuracy is $66.30$ — the figure closest to the $66.39$ of the block-wise row of Table 1. The source does not say at what precision the two ends were kept in the ablation of Table 1, so the statement above takes them to be 8 bits because the two figures are close, and that step is this page's and not the source's.

## Remarks

- The comparison is between four ways of choosing the rounding of the weights of one quantized model at one bit-width; it does not measure the loss of a model that was quantized to two bit-widths at once, and the source does not report what a layer-wise reconstruction gives on a network whose blocks are the units of reconstruction of the block-wise one.
- The ordering of the four is the source's on two architectures and one bit-width. On ResNet-18, whose body has 19 layers in blocks of two, the source says the difference between the four is not significant; on MobileNetV2, with depth-wise separable convolutions, the gap between the block-wise and the layer-wise reconstruction is $7.54$ points of top-1 accuracy.
- The source accounts for the ordering in two places, and the two are not one account. Section 3.2 says that the layer-wise reconstruction assumes a layer-diagonal Hessian and does not consider the cross-layer dependency, while the network-wise reconstruction overfits the $1024$ calibration images; Section 4.1 says that the generalization error of the net-wise and stage-wise optimizations outweighs their off-diagonal loss. Both are the source's reading of its own table, and the paper proves nothing about either.
- The layers outside any block, the first convolution and the last layers, are reconstructed layer by layer in every one of the four, so the comparison says nothing about them.