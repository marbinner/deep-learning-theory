---
type: assumption
summary: The inputs are images of CIFAR-5m, SVHN or ImageNet-32, centred and, for kernels that are not smooth, partly whitened and scaled to unit norm, so that their variance is spread over many directions.
axis: [data, target]
source: "[[karkada2026predicting]]"
locator: "Section 4.2 and Appendices D.1 and D.4"
review: draft
---

The inputs are images from one of three data sets: CIFAR-5m, about five million images drawn from a generative model that was trained on [[CIFAR-10]]; [[SVHN]]; or ImageNet-32, the images of [[ImageNet]] reduced to 32 by 32 pixels. For the Laplace kernel and the neural tangent kernel the images are partly whitened, which raises the effective dimension $\operatorname{tr}(\Sigma)^2 / \operatorname{tr}(\Sigma^2)$ of the inputs, and each is divided by its norm. For the Gaussian kernel they are not whitened, and they are divided by their norms in some of the runs. The target has one output. It is a Hermite polynomial of the principal components, a random function with a power-law spectrum in these polynomials, or a balanced binary label made from the classes.

```quote
CIFAR-5m (Nakkiran et al., 2020). This dataset consists of more than 5 million samples of synthetic images akin to CIFAR-10. These images were sampled using a deep generative model trained on CIFAR-10. [...] We sometimes employ regularized ZCA whitening to increase the effective dimension of the data. [...] All targets are scalar; the synthetic targets take continuous values, whereas the real targets are binarized
```

## Remarks

- The effective dimension matters for kernels that are not smooth where the two inputs are equal, such as the Laplace kernel and the neural tangent kernel of a ReLU network. If the norms of the inputs are nearly equal, such a kernel is close to a function of the inner product alone.
- The source finds that the principal components of the simpler data sets it tried, MNIST and a table of mushroom features, are further from Gaussian, and its prediction is worse there (Section 4.2).
