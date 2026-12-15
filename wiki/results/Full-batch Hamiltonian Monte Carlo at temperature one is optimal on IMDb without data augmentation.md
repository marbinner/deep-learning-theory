---
type: result
summary: For a CNN-LSTM on IMDb sampled by full-batch Hamiltonian Monte Carlo without data augmentation, temperature one is best for accuracy and log-likelihood and slightly worse for calibration.
rigor: empirical
provenance: published
source: "[[izmailov2021what]]"
locator: "Section 7"
assumes: ["[[IMDb sentiment classification]]", "[[Training without data augmentation]]", "[[Centred Gaussian prior on the parameters]]", "[[Cross-entropy loss]]", "[[Hamiltonian Monte Carlo]]"]
excludes: ["[[Cold posterior effect]]"]
architectures: ["[[Convolutional networks]]", "[[Recurrent networks]]"]
review: draft
---

For a CNN-LSTM on [[IMDb sentiment classification]] sampled by full-batch Hamiltonian Monte Carlo without data augmentation, the Bayesian posterior at temperature one gives better test accuracy and log-likelihood than every other temperature tried and outperforms stochastic gradient descent and a deep ensemble; colder temperatures slightly improve expected calibration error.

```quote
To further understand the effect of posterior temperature $T$, we compare the performance of the CNN-LSTM model at different $T$ using our Hamiltonian Monte Carlo sampler.
In all runs we used a fixed prior variance $\alpha^{2}=\frac{1}{40}$.
We report the results in Figure 8.
We find that the performance of the BNN at $T=1$ is better than the SGD baseline as well as a deep ensemble of $50$ independent models.
Moreover, the performance at $T=1$ is better compared to all other temperatures we tested in terms of both test accuracy and log-likelihood.
```

## Method

The source uses a CNN-LSTM on IMDb with no data augmentation, a Gaussian prior with variance $1/40$, Hamiltonian Monte Carlo with step size $10^{-5}$ and 24,836 leapfrog steps per iteration, three chains with 50 burn-in samples and 400 retained samples per chain (Section 6.3 and Section 7). It plots test log-likelihood, accuracy and expected calibration error as a function of temperature and compares with stochastic gradient descent and a deep ensemble of ten independently trained models (Section 7, Figure 8).

## Remarks

- The source reports that for expected calibration error the colder posteriors provide a slight improvement even though temperature one is optimal for accuracy and log-likelihood.
- With the code of [[wenzel2020how]] on CIFAR-10, the source also confirms that turning off data augmentation removes the cold posterior effect ([[Turning off data augmentation removes the cold posterior effect in Wenzel's ResNet-20 CIFAR-10 experiments]]).
