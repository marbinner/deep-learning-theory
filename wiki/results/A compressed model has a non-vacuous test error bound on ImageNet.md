---
type: result
summary: A pruned and quantized MobileNet on ImageNet, described by an effective compressed size of 350 KiB, has a top-1 test error bound below 96.5% at 95% confidence, which is below the error of random guessing.
rigor: empirical
provenance: published
source: "[[zhou2019imagenet]]"
locator: "Section 5 and Table 1"
about: ["[[Compression bounds]]"]
assumes: ["[[ImageNet]]", "[[Pruning and quantization compression]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [objective, initialization]
quantity: ["[[Classification error]]"]
review: draft
---

On [[ImageNet]], a MobileNet 0.5 whose pointwise and fully connected weights are pruned and quantized with a codebook is described by an effective compressed size of $350$ KiB, against an uncompressed size of $5.93$ MiB. The bound ignores the biases and the batch-normalization parameters, which the source says are a negligible fraction of the parameters. The stochastic classifier obtained by adding Gaussian noise to the surviving weights, at a level chosen layer by layer to keep the drop in accuracy small, has a top-1 training accuracy of $65\%$ and a top-5 training accuracy of $87\%$. Putting the effective compressed size into the bound of [[A model's code length bounds its divergence from a prior]] together with the PAC-Bayes bound of the source gives, at $95\%$ confidence, a top-1 test error below $96.5\%$ and a top-5 test error below $89\%$, which is below the error of random guessing on 1000 classes. The source reports the same computation for a pruned and quantized LeNet-5 on MNIST, where the top-1 test error bound is below $46\%$ with an effective compressed size of $6.23$ KiB.

```quote
The final “effective compressed size” is $350\text{\,}\mathrm{KiB}$. The stochastic network has a top-1 accuracy of $65\text{\,}\mathrm{\%}$ on the training data, and top-5 accuracy of $87\text{\,}\mathrm{\%}$ on the training data. The small effective compressed size and high training data accuracy yield non-vacuous bounds for top-1 and top-5 test error.
```

## Method

The model is MobileNet 0.5, a convolutional network, trained and then compressed by the procedure of the source. The pointwise and fully connected weights are pruned by Dynamic Network Surgery, following a schedule like that of Zhu and Gupta, with a target sparsity scaled between $65\%$ and $75\%$ across layers, and the source reports that $67\%$ of the total parameters are removed; the pruned model reaches a validation accuracy of $60\%$. The surviving weights are quantized with a codebook of 6 bits per layer, and 5 bits in the last fully connected layer; the source describes a compressed-sparse-row encoding with arithmetic compression only for LeNet-5 on MNIST, and does not say how the locations of the surviving MobileNet weights are encoded. The bound ignores the biases and the batch-normalization parameters, as the source says they are a negligible fraction of the parameters. The stochastic classifier adds independent Gaussian noise to the pointwise and fully connected weights, with a standard deviation of $2\%$ of the difference between the largest and the smallest coordinate of the fully connected layer and $1\%$ of that difference, scaled by the relative size of the layer, for the pointwise layers; the top-1 training accuracy falls from $67\%$ without noise to $65\%$ with it. The effective compressed size is the compressed size of the network minus a robustness adjustment, which the source computes as $452$ KiB minus $102$ KiB, and the bound is evaluated at $95\%$ confidence. The source does not name the training loss or the initialization of the weights in the sections read here; its Appendix B gives the training details, including stochastic gradient descent with momentum, an inverse time decay of the learning rate from $10^{-3}$, a minibatch size of $64$ and $300{,}000$ steps.

## Remarks

- The bound is on the error of the stochastic classifier, not of the deterministic compressed network: the source's PAC-Bayes bound is applied to the Gaussian perturbation of the compressed weights, and the paper does not report a bound on the deterministic network.
- The bound is far from tight: the source says that a network trained on ImageNet to $90\%$ training and $70\%$ testing accuracy and compressed to an effective size of $30$ KiB would give a sharp bound, an order of magnitude smaller than the compression it achieves.
- The source applies the same bound to AlexNet and VGG-16 and reports that non-vacuous bounds for them are out of reach of its compression methods, and it applies the simpler Occam bound without the robustness adjustment to SqueezeNet, obtaining a non-vacuous bound of $98.6\%$ test error.
- The source's own reading is that the result is evidence that the connection between compressibility and generalization has explanatory power, not that compressibility is necessary for generalization.
