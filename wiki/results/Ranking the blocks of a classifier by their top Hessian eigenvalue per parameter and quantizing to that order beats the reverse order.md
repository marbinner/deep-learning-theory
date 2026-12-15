---
type: result
summary: "On Inception-V3 with ImageNet, giving the higher bit-width to the blocks with the larger top block-Hessian eigenvalue per parameter reaches 74.26% top-1 where the reverse order, re-trained the same way, reaches 66.72%."
rigor: empirical
provenance: published
source: "[[dong2019hawq]]"
locator: "Section V-A, Figure 4"
about: ["[[Quantization of neural networks]]"]
assumes: ["[[ImageNet]]", "[[Post-training quantization]]", "[[Uniform affine quantization]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [initialization, objective, regime]
review: draft
---

Let a classifier be partitioned into blocks, each with its own weights $W_i$, and let the top eigenvalue of the block Hessian of the training loss at the trained parameters be $\lambda_i$ with the block having $n_i$ parameters. Quantize the weights of every block to a bit-width chosen from the descending order of the ratio $\lambda_i / n_i$, so that the block with the largest ratio gets the highest bit-width, and then re-train the whole quantized network at once for 50 epochs, the block-wise fine-tuning of the method not being performed so that the two orders can be compared. Then on Inception-V3 with [[ImageNet]] this gives a top-1 accuracy of $74.26\%$ at the weight compression ratio of $12.0\times$ that the ablation of Section V-A gives, where the same procedure with the order reversed gives $66.72\%$ at a compression ratio of only $7.2\times$, and it converges in about 30 epochs where the reverse order takes all 50 to reach a worse value.

```quote
For the ablation study we reverse this order and avoid performing the block-wise fine-tuning of step (ii) so we can isolate step (i). Instead of the fine-tuning phase, we re-train the whole network at once after the quantization is performed. The results are shown in Figure 4, where we perform 50 epochs of fine-tuning using Inception-V3 on ImageNet. As one can see, HAWQ results in significantly better accuracy (74.26% as compared to 66.72%) than the reverse method (labeled as "HAWQ-Reverse-Precision"). This is despite the fact that the latter approach only has a compression ratio of $7.2\times$, whereas HAWQ has a compression ratio of $12.0\times$.
```

## Method

The two curves of Figure 4 of the source are the top-1 accuracy on the ImageNet validation set of Inception-V3 against the epoch of the re-training that follows the quantization, for 50 epochs, once with the blocks ordered by the descending value of $\lambda_i / n_i$ and once with the order reversed. In both runs the whole network is re-trained at once after the quantization, so that the comparison is of the two orders of the bit-widths and not of the two orders of fine-tuning. The block Hessian eigenvalues are computed matrix-free by power iteration on the pre-trained network, and the block-diagonal approximation $H_i \approx \lambda_i I$ is the one of Section III-B of the source.

## Remarks

- The source's metric is an ordering and not a bit-width: its Limitations and Future Work say that it can determine the relative ordering for quantization precision and not the absolute value of the bits. The two curves therefore compare two orders of the same set of bit-widths, and the compression ratios differ because the two orders put the bits in different blocks.
- The ablation isolates the ordering of the precisions from the ordering of the fine-tuning, which the source ablates separately (Section V-B); it does not measure the loss of a network in which two blocks were quantized to the same lower bit-width at once.
- The source gives the accuracy of the Hessian-aware run as 74.26% in the text of Section V-A and as 74.36% in the caption of Figure 4, the figure that shows the two curves, and the caption's own difference of 7.64 points is that of its 74.36 and 66.72. The two numbers are of one run and the source does not say which is the one to read; this statement keeps the number of the passage it quotes.
- The run is the ablation of Section V-A and not the run of Table II of Section IV. Table II gives 75.52% top-1 at a weight compression ratio of $12.04\times$ for the mixed-precision configuration whose per-block bit-widths Appendix VII-C, Table VII, lists, at $77.45\%$ for the floating-point baseline; the ablation gives 74.26% at $12.0\times$, and the source does not list the per-block bit-widths of the ablation, nor say whether the two runs are the same configuration quantized twice. The compression ratio of $12.0\times$ is therefore the ablation's own number and is not tied to Table VII.
- Both numbers are from the source's own runs at one learning rate for the fine-tuning, and the source reports them once, without a spread over runs.