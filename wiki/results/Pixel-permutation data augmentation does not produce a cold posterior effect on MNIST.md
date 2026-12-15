---
type: result
summary: On MNIST with a small CNN trained by SGLD, randomly permuting the pixels of training images gives a positive gradient of the Gibbs loss and no cold posterior effect.
rigor: empirical
provenance: published
source: "[[zhang2024if]]"
locator: "Section 5, Figure 2"
assumes: ["[[MNIST]]", "[[Standard data augmentation on MNIST]]", "[[Centred Gaussian prior on the parameters]]", "[[Cross-entropy loss]]", "[[Stochastic gradient Langevin dynamics]]"]
excludes: ["[[Cold posterior effect]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

When the same random pixel permutation is applied to every training image on MNIST, the gradient of the Gibbs loss at inverse temperature one is positive rather than negative, so the cold posterior effect does not appear.

```quote
The plots of the last three columns in Figure 2 clearly illustrate such situations. Figure 2(d) shows that, compared to Figure 2(c), the standard DA, which makes use of the invariances inherent in the data-generating distribution, induces a CPE on the Gibbs loss. Thus, the condition in Eq. (10) holds by definition. On the other hand, Figure 2(e) uses a fabricated DA, where the same permutation is applied to the pixels of the images in the training dataset, which destroys low-level features present in the data-generating distribution. In this case, the gradient of the Gibb loss is positive, and Eq. (10) holds in the opposite direction. These findings align perfectly with the explanations provided above.
```

## Method

The source applies a fixed random permutation of the pixels to each training image of MNIST and trains a small convolutional network by stochastic gradient Langevin dynamics with a standard normal prior and standard softmax likelihood (Section 5, Figure 2 and Appendix C.2). It reports the empirical Gibbs loss and Bayes loss from ten posterior samples, averaged over three seeds, and finds the gradient of the Gibbs loss at inverse temperature one positive, opposite to the standard augmentation setting (Section 5.1).

## Remarks

- The source reads this as evidence that data augmentation induces the effect only when it conveys information about the data-generating distribution; pixel permutation destroys low-level features and does not.
