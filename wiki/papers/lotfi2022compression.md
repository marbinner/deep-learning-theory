---
type: paper
title: "PAC-Bayes Compression Bounds So Tight That They Can Explain Generalization"
authors: [Sanae Lotfi, Marc Finzi, Sanyam Kapoor, Andres Potapczynski, Micah Goldblum, Andrew Gordon Wilson]
year: 2022
venue: "Advances in Neural Information Processing Systems (NeurIPS 2022)"
arxiv: "2211.13609"
review: draft
summary: Computes the first data-independent non-vacuous PAC-Bayes bounds for models on MNIST, CIFAR-10, CIFAR-100 and ImageNet, by compressing the trained weights to a few kilobytes and reading the compressed size as the bound's complexity term.
---

## What it shows

- Derives finite-class PAC-Bayes bounds for a deterministic learned hypothesis under a universal prior on models of compressed size: with probability at least $1-\delta$, the test error of the hypothesis is bounded by a term in its training error and in its compressed size over the sample size; the bound is non-vacuous when the compressed size of the trained model is small relative to the training data, as the paper's tables report, and the paper notes that when the labels are shuffled the compressed size of the model is larger than the training data and hence the bounds are vacuous. See [[The test loss of a language model is bounded by its empirical loss and its compressed size]] for the extension of this type of bound to unbounded losses and nearly a billion parameters.

> [!notation]
> - $\delta$ — the confidence: the bound holds with probability at least $1 - \delta$.
- Compresses trained models in three steps — subspace training around a random initialization, learned quantization of the subspace coordinates, and arithmetic coding of the quantization levels — which brings the description length of a model for MNIST to $0.38$ kilobytes and one for a MobileViT on ImageNet to $46.3$ kilobytes.
- Computes data-independent non-vacuous bounds on image tasks without data-dependent priors: at $95\%$ confidence the top-1 error bound on MNIST is $11.6\%$ and on CIFAR-10 $58.2\%$ (Table 2), and with data-dependent priors the paper's own bounds are $1.4\%$ and $16.6\%$; the first non-vacuous bounds on FashionMNIST, CIFAR-10 and CIFAR-100 without data-dependent priors.
- Reports that networks trained on datasets with structure are substantially more compressible, and that the bounds on the same fixed-size CNNs and MLPs trained with shuffled labels become vacuous: with shuffled labels the bounds are all at $100\%$ error, and with shuffled pixels the CNNs become substantially less compressible.
- Finds that the bounds are similar for full-batch gradient descent and for stochastic gradient descent — $11.55\%$ against $11.20\%$ on MNIST, $74.68\%$ against $75.3\%$ on CIFAR-10 — and concludes that the implicit biases of SGD are not necessary for good generalization.
- Improves the bound of [[zhou2019imagenet]] on ImageNet from $96.5\%$ to $93.5\%$ (the text reports the improvement as from $96.5\%$ to $94.1\%$) at the same confidence, by compressing more aggressively.

## Limits

The bounds are computed for models found by a compression-aware training procedure; the paper does not show that a model found by the standard training procedure can be compressed to a size that makes the bound non-vacuous. The compressed size is a property of the algorithm and the data, and the paper reports it improves with both: on tasks without exploitable structure (shuffled labels) the bounds become vacuous. The paper does not claim that compressibility is necessary for generalization, nor that the bounds are tight: it says it is unlikely to be close to theoretical limits, and the gap between its data-independent bound and its data-dependent bound on the same dataset remains an order of magnitude or more.