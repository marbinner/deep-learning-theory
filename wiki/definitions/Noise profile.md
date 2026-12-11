---
type: definition
kind: quantity
summary: The limiting expected test risk of a learning procedure as a function of the level of artificial label noise added to the training targets.
source: "[[mallinar2022benign]]"
locator: "Section 2.3, Eq. (1)"
review: draft
---

For a learning procedure $\mathcal{A}$ and a data distribution over inputs and labels, the **noise profile** of $\mathcal{A}$ is the function of the noise level $\sigma$ that gives the limiting expected risk as the sample size grows, with label noise of level $\sigma$ added to the training targets:

$$\mathsf{P}_{\mathcal{A}}(\sigma) = \lim_{n \to \infty} \mathbb{E}\, R\big(\mathcal{A}_n(S)\big) ,$$

where the expectation is over training sets $S$ of $n$ examples drawn independently from the data distribution with noise of level $\sigma$ added to their labels. What the noise level is depends on the setting: the variance of additive noise for regression, and the probability of a label flip for classification.

```quote
A noise profile characterizes the sensitivity of a learning procedure to noise in the training set. [...] Formally, the noise profile $\mathsf{P}_{\mathcal{A}}$ is

$$\mathsf{P}_{\mathcal{A}}(\sigma)=\lim_{n\to\infty}\mathop{\mathbb{E}}_{A_{n};\mathcal{D}_{n}(\sigma)}R(A_{n}(D_{n}(\sigma))),$$

where $\mathcal{D}_{n}(\sigma)$ denotes $n$ i.i.d. samples from the distribution $\mathcal{D}$, with $\sigma$-level of label noise added. The label noise $\sigma\in\mathbb{R}$ denotes a kind of noise that depends on the problem setting: $\sigma$ is the variance of additive Gaussian noise for regression settings, or the label-flip probability for classification settings.
```

> [!notation]
> - $\mathcal{A}_n$ — the part of the learning procedure that acts on a training set of $n$ examples; the procedure may change with $n$.
> - $\mathsf{P}_{\mathcal{A}}$ — the noise profile of the procedure $\mathcal{A}$, which turns a training set of any size into a model.

## Remarks

- The profile is about the limit as the sample size grows, not about the error at one sample size: a rule can be badly harmed by noise at every finite sample size and still have a profile that tends to zero. The source estimates the limit from finite but large sample sizes, since the limit cannot be computed exactly.
- The three classes of [[Tempered and catastrophic overfitting]] are read off the profile: a procedure is benign when $\mathsf{P}_{\mathcal{A}}(\sigma)$ is the risk of the Bayes predictor for every $\sigma$, tempered when it stays above that risk but finite, and catastrophic when it grows without bound as $\sigma$ grows. The source plots profiles against the level of noise added to the training labels, and reads the shape of the curve as the class.
- The noise here is added to the training labels of the experiment that measures the profile; it is not the noise of the source distribution that the Bayes risk of [[Bayes risk]] measures. The two meet when the labels of the distribution already carry noise and the profile is read at the noise level the distribution has.
- For kernel regression with a ridgeless fit the source computes the profile in closed form under the [[Gaussian design ansatz]], and [[A power-law kernel spectrum is tempered with a fixed excess]] says what its value is when the eigenvalues of the kernel decay as a power of the index: the profile is then a line through the origin whose slope is that exponent times $\sigma^2$.
- The source writes the training set of size $n$ with noise as a distribution of its own, `D_{n}(sigma)`; the definition above writes the training set $S$ and lets $\sigma$ say how much noise its labels carry, because `mathcal{D}` is the data distribution in this wiki.