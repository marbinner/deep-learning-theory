---
type: result
summary: On MNIST with a small CNN trained by SGLD and a standard normal prior, random crops and horizontal flips induce a cold posterior effect on the Gibbs loss.
rigor: empirical
provenance: published
source: "[[zhang2024if]]"
locator: "Section 5, Figure 2"
assumes: ["[[MNIST]]", "[[Standard data augmentation on MNIST]]", "[[Centred Gaussian prior on the parameters]]", "[[Cross-entropy loss]]", "[[Stochastic gradient Langevin dynamics]]"]
shows: ["[[Cold posterior effect]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

On MNIST with a small convolutional network trained by stochastic gradient Langevin dynamics and a standard normal prior, standard data augmentation by random crop and horizontal flip induces a cold posterior effect on the Gibbs loss relative to training without augmentation.

```quote
The plots of the last three columns in Figure 2 clearly illustrate such situations. Figure 2(d) shows that, compared to Figure 2(c), the standard DA, which makes use of the invariances inherent in the data-generating distribution, induces a CPE on the Gibbs loss. Thus, the condition in Eq. (10) holds by definition. On the other hand, Figure 2(e) uses a fabricated DA, where the same permutation is applied to the pixels of the images in the training dataset, which destroys low-level features present in the data-generating distribution. In this case, the gradient of the Gibb loss is positive, and Eq. (10) holds in the opposite direction. These findings align perfectly with the explanations provided above.
```

## Method

The source compares training without augmentation, with random crop and horizontal flip, and with random pixel permutation for a small convolutional network trained by stochastic gradient Langevin dynamics on MNIST with a standard normal prior and standard softmax likelihood (Section 5, Figure 2 and Appendix C.2). It reports the empirical Gibbs loss and Bayes loss from ten posterior samples, averaged over three seeds, and compares the gradient of the Gibbs loss at inverse temperature one across the three settings (Section 5.1).

## Remarks

- The source derives a covariance condition for augmentation to strengthen the cold posterior effect: the expected Gibbs loss must be more correlated with the empirical Gibbs loss on the augmented data than with that on the unaugmented data (Section 5.1).
