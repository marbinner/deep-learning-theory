---
type: result
summary: A large convolutional network trained by SGLD on MNIST underfits less and shows a strongly alleviated cold posterior effect compared with a small network.
rigor: empirical
provenance: published
source: "[[zhang2024if]]"
locator: "Section 4, Figure 3"
assumes: ["[[MNIST]]", "[[Centred Gaussian prior on the parameters]]", "[[Cross-entropy loss]]", "[[Stochastic gradient Langevin dynamics]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

A large convolutional network trained by stochastic gradient Langevin dynamics on MNIST has less underfitting and a strongly alleviated cold posterior effect compared with the small convolutional network of the same paper.

```quote
Larger models have the capacity to fit data more effectively, while smaller models are more likely to underfit. As we have argued that if there is no underfitting, there is no CPE, we expect that the size of the model has an impact on the strength of CPE as well, as demonstrated in Figure 2 and Figure 3. Specifically, in our experiments presented in Figure 2, we utilize a relatively small convolutional neural network (CNN), which has a more pronounced underfitting behavior, and this indeed corresponds to a stronger CPE. On the other hand, we employ a larger CNN in Figure 3, which has less underfitting, and we see the CPE is strongly alleviated.
```

## Method

The source repeats the MNIST experiment of Figure 2 with a larger convolutional network of 545,546 parameters instead of the small network of 107,786 parameters, using the same standard normal prior, cross-entropy loss, cyclic stochastic gradient Langevin dynamics and evaluation of empirical Gibbs, Bayes and expected Gibbs losses (Section 4, Figure 3 and Appendix C.2).

## Remarks

- The source reports similar patterns on Fashion-MNIST with a large CNN and on CIFAR-10 and CIFAR-100 with ResNet-50 in Appendix C.2.
