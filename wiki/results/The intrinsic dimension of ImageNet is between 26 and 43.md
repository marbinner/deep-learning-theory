---
type: result
summary: With a maximum-likelihood estimator on nearest-neighbour distances, the intrinsic dimension of ImageNet is estimated between 26 and 43, against 150528 pixels per image.
rigor: empirical
provenance: published
source: "[[pope2021intrinsic]]"
locator: "Section 5, Table 1 and Figure 1"
assumes: ["[[ImageNet]]"]
unreported: [architecture, initialization, objective, algorithm]
quantity: ["[[Intrinsic dimension (definition)]]"]
about: ["[[Manifold hypothesis]]"]
review: draft
---

The [[intrinsic dimension (definition)]] of [[ImageNet]] is estimated with the maximum-likelihood estimator of [[pope2021intrinsic]], which uses the distances to the $k$ nearest neighbours of each image in pixel space. With $k$ from 3 to 20 the estimate lies between 26 and 43, while each image has $224 \times 224 \times 3 = 150528$ pixels. The estimate is far below the ambient dimension, and it is a property of the dataset and not of a trained model: no network is trained to obtain it.

```quote
We measure the dimensionality of popular datasets such as MNIST, CIFAR-10, and ImageNet. In our experiments, we find that natural image datasets whose images contain thousands of pixels can, in fact, be described by orders of magnitude fewer variables. For example, we estimate that ImageNet, despite containing $224\times 224\times 3=150528$ pixels per image, only has intrinsic dimension between $26$ and $43$; see Figure 1.
```

## Method

The estimate is computed on the pixel representation of the images. The maximum-likelihood estimator of [[pope2021intrinsic]] (Section 3, Equation 2) takes, at each point, the reciprocal of the mean log ratio of the distance to the $k$-th neighbour and the distances to the nearer neighbours, and then takes the reciprocal of the average of these reciprocals over the points. The paper reports the estimate for $k = 3, 5, 10, 20$ in Table 1; for ImageNet the four values are 26, 38, 43 and 43. The paper also reports the estimates of MNIST, SVHN, CIFAR-10, CIFAR-100, MS-COCO and CelebA, all far below their numbers of pixels.

## Remarks

- The estimate is not a measurement of the manifold that the images lie on. It assumes a locally uniform density on a manifold, and its value depends on $k$; the paper reports the range over the values of $k$ it tries and says that the estimates cannot be checked against a ground truth on natural images (Sections 3 and 4).
- The paper validates the estimator on images from a BigGAN whose latent vectors have a bounded number of free entries, where the intrinsic dimension is bounded above by that number (Section 4). That is the setting of [[sample complexity grows with the intrinsic dimension of images and not with their number of pixels]].
- The estimate is for ImageNet at the resolution the paper uses, $224 \times 224$ pixels; the intrinsic dimension of the same images at another resolution is another quantity.
