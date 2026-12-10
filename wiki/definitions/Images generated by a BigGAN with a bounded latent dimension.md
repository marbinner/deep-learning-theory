---
type: definition
kind: object
summary: Image datasets produced by a BigGAN whose latent vectors have only a chosen number of free entries, the rest fixed at zero, so that the intrinsic dimension is bounded above by that number.
source: "[[pope2021intrinsic]]"
locator: "Section 4"
axis: [data, target]
review: draft
---

A **BigGAN image set with a bounded latent dimension** is a dataset of images produced by a BigGAN whose latent vectors have only a chosen number of entries left free, the remaining entries being fixed at zero. The images are generated from the free entries chosen at random, so the intrinsic dimension of the generated set is bounded above by the number of free entries. Each image is labelled by the class it was generated for; the experiments use two classes, basenji and beagle.

```quote
We use the BigGAN variant with $128$ latent entries and outputs of size $128\times 128\times 3$ trained on the ImageNet dataset (Deng et al., 2009). Using this GAN, we generate datasets with a varying number of images, where we fix most entries of the latent vectors to zero leaving only $\bar{d}$ free entries to be chosen at random. As we increase the number of free entries, we expect the intrinsic dimension to increase with $\bar{d}$ as an upper bound.
```

## Remarks

- The bound is an upper bound and not the intrinsic dimension of the generated images: a GAN may produce images that lie on a lower-dimensional set than its latent space allows. [[pope2021intrinsic]] check that the maximum-likelihood estimate grows with the number of free entries (Appendix A.4, Table 5) and converges near it for a set generated with ten free entries (Section 4, Figure 3).
- The source uses this set to vary the intrinsic dimension while holding the number of pixels fixed, and to vary the number of pixels while holding the intrinsic dimension fixed, so that the two can be separated.
