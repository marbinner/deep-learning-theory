---
type: result
summary: On image classification and speech runs, quantizing gradients to 4 or 8 bits with bucketed scaling recovers or slightly improves the full-precision top-1 accuracy; 2-bit or very large buckets lose it.
rigor: empirical
provenance: published
source: "[[alistarh2017qsgd]]"
locator: "Section 5, Table 1"
assumes: ["[[Stochastic gradient descent (definition)]]"]
unreported: [data, target, initialization, objective]
architectures: ["[[Convolutional networks]]", "[[Recurrent networks]]"]
review: draft
---

Train a network by parallel stochastic gradient descent on a number of workers, sending each worker's stochastic gradient quantized to $c$ bits rather than in full precision, and with the full-precision hyperparameters kept unchanged. In general, on the runs of [[alistarh2017qsgd]], 4-bit or 8-bit quantized gradients recover or slightly improve the full-precision accuracy; across all its experiments, 8-bit with bucket size 512 was sufficient (Section 5, Table 1): AlexNet on ImageNet reaches 60.05% top-1 against 59.50% for full precision, ResNet50 on ImageNet 74.76% against 74.68%, ResNet110 on CIFAR-10 94.19% against 93.86%, an LSTM on the AN4 speech dataset 81.15% against 81.13%, and ResNet152 on ImageNet 76.74% against 77.0% at 8 bits, with end-to-end training speedups of 1.10 to 2.05 times on 8 GPUs (Table 1 lists BN-Inception and VGG19 with a projected speedup only, no accuracy column). The same runs keep the full-precision learning rate and decrease the bucket size to control the variance of the quantization (Section 5).

The accuracy is not free: more aggressive quantization hurts it. 4-bit quantization with a bucket size of 8192 loses 0.68% top-1 on AlexNet against full precision at the same number of epochs, and QSGD with 2-bit and bucket size 64 has a gap of 1.73% for top-1 (the companion number 1.18% for the same run reads as top-5 from the preceding sentence; the source names no network or dataset for this run). Quantizing the convolutional layers too aggressively — 2 bits — loses accuracy, and 4 or 8 bits recover it (Section 5).

```quote
In general, we notice that 4bit or 8bit gradient quantization is sufficient to recover or even slightly improve full accuracy, while ensuring non-trivial speedup. [...] Thus, quantization can be seen as a source of zero-mean noise, which happens to render communication more efficient. At the same time, we note that more aggressive quantization can hurt accuracy. In particular, 4-bit QSGD with $8192$ bucket size (not shown) loses $0.57\%$ for top-5 accuracy, and $0.68\%$ for top-1, versus full precision on AlexNet when trained for the same number of epochs. Also, QSGD with 2-bit and 64 bucket size has gap $1.73\%$ for top-1, and $1.18\%$ for top-1.
```

> [!notation]
> - $c$ — the number of bits each coordinate of the quantized gradient is sent in.

## Method

The source trains the networks on Amazon EC2 p2.16xlarge instances with NVIDIA K80 GPUs, in an implementation of parallel stochastic gradient descent with quantized communication on the Microsoft Cognitive Toolkit (Section 5). It runs AlexNet, VGG, ResNet and BN-Inception on ILSVRC 2015, ResNet110 on CIFAR-10, a two-layer perceptron on MNIST and an LSTM on the CMU AN4 speech dataset, with hyperparameters optimized for the full-precision variant, and compares the top-1 accuracy at convergence with the best known full-precision accuracy (Section 5, Table 1). The quantization is per bucket of $d$ consecutive coordinates, scaled by the maximum value of the bucket, and more than 99% of the parameters are transmitted in quantized form (Section 5).

## Remarks

- The source reads the match as evidence that quantization acts as a source of zero-mean noise that happens to be harmless, and says the finding is consistent with recent work noting benefits of adding noise to gradients (Section 5). That reading is its own: the theorem on the quantized gradient bounds the variance of the noise but does not say that the noise helps, and the zero-mean reading is not a theorem about these networks.
- The runs use one implementation on one cluster with hyperparameters tuned for the full-precision variant, and the source says the bucket sizes were chosen to ensure good convergence but not carefully tuned (Section 5).
- The comparison is against the best known full-precision accuracy of each network, as Table 1's first accuracy column reports; the source does not say whether that accuracy comes from its own runs or from published ones (Section 5).
- The result is about the accuracy of the trained network, not about the convergence bound of the theorem: the theorem is for smooth objectives and a constant step size, and says nothing about which of these networks the bound describes.