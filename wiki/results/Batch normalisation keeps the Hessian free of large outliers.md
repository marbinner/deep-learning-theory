---
type: result
summary: A network without batch normalization develops large isolated Hessian eigenvalues far from the bulk during training, and a network with batch normalization does not, at the same scale of training.
rigor: empirical
provenance: published
source: "[[ghorbani2019investigation]]"
locator: "Section 4, Figures 6 to 9"
excludes: ["[[Hessian spectrum]]"]
assumes: ["[[Spectrum measured on the cross-entropy loss of a classifying network]]", "[[Hessian measured at an iterate on the full-batch loss]]", "[[The full Hessian, not a block of it or a Gauss-Newton approximation]]", "[[A classifying network trained by stochastic gradient descent with momentum]]", "[[Spectrum estimated by Lanczos quadrature, not computed exactly]]"]
unreported: [data, target, initialization]
architectures: ["[[Residual connections]]", "[[Convolutional networks]]"]
review: draft
---

In a Resnet-32 or a VGG on CIFAR-10, and in a Resnet-18 on ImageNet, trained with [[Stochastic gradient descent (definition)|stochastic gradient descent]], the largest eigenvalue of the Hessian stays close to the bulk of the spectrum when the network has batch normalization and moves far from it when it does not. The comparison is made by adding batch normalization to a network that had none and removing it from one that had it, at several points through training, and the same picture comes out each time.

The paper measures the separation with a scale-free ratio: the largest eigenvalue of the Hessian at step $t$ divided by the eigenvalue of rank $K$ at that step, $K$ chosen beyond the number of outliers expected. It reports that the network without batch normalization shows a markedly higher value throughout training, while the two are close with it.

```quote
Our experiments reveal that, in the presence of BN, the largest eigenvalue of the Hessian, $\lambda_{1}(H)$ tend to not to deviate as much from the bulk. In contrast, in non-BN networks, the outliers grow much larger, and further from the bulk.
```

## Method

The models are a Resnet-32 with $4.6\times10^5$ parameters and a reduced VGG-11 with over $10^7$ parameters on CIFAR-10, and a Resnet-18 with over $11\times10^6$ parameters on ImageNet, trained with stochastic gradient descent and a batch size of 128 on CIFAR-10 and 32 on ImageNet. The CIFAR-10 models use label smoothing of 0.1 so that a finite local minimum exists. Each spectrum is estimated by stochastic Lanczos quadrature with reorthogonalization, and the densities of the two models are normalized by their respective tenth largest eigenvalue before being compared.

## Remarks

- This result says that the outliers of [[The Hessian spectrum of a deep network is a dense bulk plus a few isolated outliers]] are not a feature of every trained classifier: with batch normalization they are, in this paper's words, "almost absent". The two statements have different settings and neither is a special case of the other, since the first does not say which architectures were tried.
- The paper's own hypothesis is that batch normalization suppresses the outliers and that this is why batch normalization speeds up optimization; it tests the hypothesis by replacing the mini-batch statistics of the normalization by full-batch statistics, which brings the outliers back and slows training down.
- Both sources on this subject replace dropout by batch normalization when they train the networks whose Hessian they measure, so a network without batch normalization in these experiments is one whose normalization was removed on purpose.
- The ratio the paper uses is scale-free by construction, which it needs because scaling the weights of a batch-normalized network leaves its activations unchanged and inversely scales its gradients.