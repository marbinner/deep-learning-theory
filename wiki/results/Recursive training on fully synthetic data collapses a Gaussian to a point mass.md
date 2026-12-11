---
type: result
summary: "With unbiased estimators and a fixed sample size, a sequence of Gaussian fits to samples of its own previous fit has an expected squared Wasserstein-2 distance from the original distribution that diverges, while its variance tends to zero."
rigor: proved
kind: theorem
provenance: published
source: "[[shamailov2023curse]]"
locator: "Section 4.2 of the preprint"
assumes: ["[[Unbiased estimators at a fixed sample size]]", "[[Fully synthetic training data]]"]
independent-of: [initialization, objective]
shows: ["[[Model collapse (definition)]]"]
quantity: ["[[Risk of a recursive generative model]]"]
uses: ["[[Recursive training on generated data]]", "[[Wasserstein distance]]"]
about: "[[Model collapse]]"
review: draft
---

Let the original data be sampled from any distribution $\mathcal{D}_0$ with non-zero sample variance, and let each generation $n$ be fitted by the unbiased sample mean $\mu_n$ and the unbiased sample variance $\Sigma_n$ of a sample of fixed size drawn from the Gaussian $\mathcal{N}(\mu_{n-1}, \Sigma_{n-1})$ that the previous generation fitted, with $\mathcal{N}(\mu_n, \Sigma_n)$ the model of generation $n$. Then the expected squared [[Wasserstein distance]] between the fitted model and the original distribution diverges,

$$\mathbb{E}\left[W_2^2\bigl(\mathcal{N}(\mu_n, \Sigma_n), \mathcal{D}_0\bigr)\right] \to \infty ,$$

while the fitted variance tends to zero almost surely, $\Sigma_n \to 0$ as $n \to \infty$: the sequence of fitted Gaussians converges to a point mass. The divergence of the risk and the vanishing of the variance are the late stage of [[Model collapse (definition)]] in this model: the model moves arbitrarily far from the original distribution while its spread collapses.

```quote
To measure this we can consider the Wasserstein-2 distance between two normals: [...] The risk that occurs in this model ends up diverging for a constant sample size at each generation. [...] the process can only 'terminate' if the estimated variance at a certain generation becomes small enough, i.e. we effectively turn into a delta function.
```

## Proof

The Nature version states the theorem (its Theorem 3.1) without a proof in its main text. The preprint of the same work derives the one-dimensional case: the fitted mean follows a random walk of model parameters (their Section 4.2), and the expected squared Wasserstein-2 distance to the original distribution grows like $\frac{3}{2}\sigma^2 \sum_i 1/M_i$ (their Equation 4), which diverges for a fixed sample size. For the same unbiased estimators with a sampling-bias factor, [[alemohammad2024self]] prove that the fitted covariance is a bounded supermartingale and converges to zero almost surely (their Section 3.1 and Appendix A).

## Remarks

- The theorem is about the idealised loop: each generation is fitted exactly, with unbiased estimators, from a sample of fixed size drawn from the previous generation's fitted Gaussian. A trained neural network is not such an estimator; the source says its extension to neural networks is empirical.
- The source's preprint proves the one-dimensional case with the same estimators and shows numerically that the mean and the standard deviation drift like a Gaussian random walk (their Figure 4); the Nature version's theorem is the multidimensional statement.
- [[bertrand2024stability]] prove the same collapse for the multivariate Gaussian with a rate: their Proposition 1 bounds $\mathbb{E}(\sqrt{\Sigma_t})$ by $\alpha^t \sqrt{\Sigma_0}$ with $\alpha < 1$, and note that the rate goes to 1 as the sample size grows. [[alemohammad2024self]] prove the covariance converges to zero almost surely for the same estimator with a sampling-bias factor.
- The theorem says nothing about how fast the collapse happens in a real model, nor about what a model that has collapsed predicts on a downstream task.
