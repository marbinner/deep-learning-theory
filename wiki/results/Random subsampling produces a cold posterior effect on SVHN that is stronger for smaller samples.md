---
type: result
summary: On SVHN without data augmentation, random subsampling of the training set creates a cold posterior effect that is stronger for smaller sample sizes.
rigor: empirical
provenance: published
source: "[[noci2021disentangling]]"
locator: "Section 4.1 and Section 4.3"
assumes: ["[[SVHN]]", "[[Training without data augmentation]]", "[[Centred Gaussian prior on the parameters]]", "[[Cross-entropy loss]]", "[[Stochastic gradient Markov chain Monte Carlo]]"]
shows: ["[[Cold posterior effect]]"]
architectures: ["[[Convolutional networks]]", "[[Multilayer perceptron]]"]
review: draft
---

Running stochastic gradient Markov chain Monte Carlo without data augmentation on random subsets of SVHN produces a cold posterior effect, and the effect is stronger for smaller sample sizes. The source also shows the effect strengthening as the sample size decreases in a one-hidden-layer multilayer perceptron on two Gaussian clusters.

```quote
The results in Figure 4 show that sub-sampling alone can cause CPE.
Note how the CPE is stronger for smaller $n$,
as is evident from the CPE ratio in Figure 4(c).
As the influence of the prior is larger on smaller datasets, this is a strong indication that the prior is at fault66
```

## Method

The source runs SG-MCMC without data augmentation on subsets of SVHN with sample sizes from $2^{12}=4096$ to $2^{15}=32768$, keeping the total number of parameter gradient updates the same across dataset sizes, and reports test cross-entropy, scaled cross-entropy and the cold posterior effect ratio as functions of the sample size (Section 4.1, Figure 4). It repeats the experiment with fewer gradient updates for smaller datasets and finds almost indistinguishable results (Section 4.1 and Appendix E.5). The toy experiment uses full-batch MCMC for a one-hidden-layer multilayer perceptron with 20 units and ReLU activation on two clusters drawn from two-dimensional Gaussians centred at $(-1,-1)$ and $(1,1)$ with variance one (Section 4.3).

## Remarks

- The source argues that this is evidence the prior is at fault, because the relative influence of the log-prior grows as the sample size falls.
