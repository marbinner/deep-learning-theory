---
type: result
summary: With a small CNN trained by SGLD on MNIST, a narrow isotropic Gaussian prior causes severe underfitting and a strong cold posterior effect that a flatter prior diminishes.
rigor: empirical
provenance: published
source: "[[zhang2024if]]"
locator: "Section 4, Figure 2"
assumes: ["[[MNIST]]", "[[Centred Gaussian prior on the parameters]]", "[[Cross-entropy loss]]", "[[Stochastic gradient Langevin dynamics]]"]
shows: ["[[Cold posterior effect]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

On MNIST with a small convolutional network trained by stochastic gradient Langevin dynamics, a narrow isotropic Gaussian prior causes strong underfitting and a strong cold posterior effect; using a flatter prior reduces the underfitting and considerably diminishes the effect.

```quote
Figures 2(a) and 2(c) exemplify this situation: when the prior is too narrow ($\sigma=0.0005$) and induces a very strong regularization, the resulting posterior severely underfits the training data and leads to a high empirical Gibbs loss that deviates significantly from zero (Figure 2(a)). We also observe a strong CPE in this case, i.e., the Bayes loss $B(p^{\lambda})$ significantly decreases when $\lambda>1$. However, by using a flatter prior (Figure 2(c)) there is less underfitting, and the CPE is considerably diminished.
```

## Method

The source trains a small convolutional network with 107,786 parameters on MNIST using cyclical stochastic gradient Langevin dynamics for 1,000 epochs, collects ten samples from each of ten trials, and compares a standard normal prior with a narrow prior of standard deviation 0.0005 and a standard softmax likelihood with a tempered softmax likelihood whose logit-scaling or smoothing parameter is set to 2 (Section 4, Figure 2 and Appendix C.2). It reports the empirical Gibbs loss, Bayes loss and expected Gibbs loss from the samples and averages over three seeds.

## Remarks

- The source reports similar results on Fashion-MNIST and on CIFAR-10 with a ResNet-18 in Appendix C.2.
- The larger-model comparison is stated separately ([[A larger CNN strongly alleviates the cold posterior effect on MNIST]]).
