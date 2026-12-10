---
type: paper
title: "Deep Learning with Differential Privacy"
authors: [Martín Abadi, Andy Chu, Ian Goodfellow, H. Brendan McMahan, Ilya Mironov, Kunal Talwar, Li Zhang]
year: 2016
venue: "Proceedings of the 2016 ACM SIGSAC Conference on Computer and Communications Security (ACM CCS), pp. 308-318"
arxiv: "1607.00133"
doi: 10.1145/2976749.2978318
summary: Introduces differentially private stochastic gradient descent, with per-example gradient clipping, Gaussian noise and the moments accountant, and measures the accuracy it costs on MNIST and CIFAR-10.
review: draft
---

## What it shows

- Section 2.1, Definition 1: $(\varepsilon,\delta)$-differential privacy for a randomized mechanism on adjacent datasets, the definition the rest of the paper uses.
- Section 3.1, Algorithm 1: differentially private SGD. At each step it takes a random lot of examples, clips the $\ell_2$ norm of each per-example gradient at a threshold, averages the clipped gradients, adds Gaussian noise of scale proportional to the threshold, and takes a gradient step; the privacy cost is accumulated by a privacy accountant.
- Section 3.1, Theorem 1: with sampling probability $q$, $T$ steps and noise scale $\sigma \ge c_2 q \sqrt{T \log(1/\delta)} / \varepsilon$, Algorithm 1 is $(\varepsilon,\delta)$-differentially private for $\varepsilon < c_1 q^2 T$.
- Section 3.2: the moments accountant, which tracks a bound on the moments of the privacy loss random variable and gives a tighter composition bound than the strong composition theorem.
- Section 5.2: on MNIST, with a $60$-dimensional PCA projection and one hidden layer of $1{,}000$ ReLU units, the private model reaches $90\%$, $95\%$ and $97\%$ test accuracy at $(0.5, 10^{-5})$, $(2, 10^{-5})$ and $(8, 10^{-5})$-differential privacy, against $98.30\%$ for the non-private baseline.
- Section 5.3: on CIFAR-10, with convolutional layers pretrained on CIFAR-100 and the softmax layer and either the top or both fully connected layers trained privately, the model reaches $67\%$, $70\%$ and $73\%$ test accuracy at $\varepsilon = 2, 4, 8$ with $\delta = 10^{-5}$, against about $80\%$ for the non-private baseline.
- Section 5.2: the difference between training and test accuracy is small for the private models, and grows with the number of epochs for the non-private ones.

> [!notation]
> - $\varepsilon$ — the privacy parameter: the bound on the multiplicative change in the probability of an output.
> - $\delta$ — the failure probability: the additive amount by which the multiplicative guarantee may be violated.
> - $q$ — the sampling probability of a lot: the lot size divided by the number of training examples.
> - $T$ — the number of training steps.
> - $c$ — a constant that the theorem leaves unspecified; the theorem writes $c_1$ and $c_2$ for two of them.

## Limits

- The privacy guarantee is for the training procedure as a whole, including the PCA projection on MNIST and the pretrained convolutional layers on CIFAR-10; the CIFAR-10 convolutions are trained on the public CIFAR-100 dataset and are not part of the private computation.
- The accuracy figures are for the two datasets and the architectures in the paper, at the noise scales and lot sizes it reports; the paper does not claim a general law for how accuracy falls with $\varepsilon$.
- The paper does not analyse why the private model errs on particular examples, and it does not measure memorization.
