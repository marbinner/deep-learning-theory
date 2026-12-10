---
type: definition
kind: object
summary: The loss for regression that is the negative log-likelihood of the label under a Gaussian whose mean and standard deviation the model predicts.
axis: objective
source: "[[kang2023deep]]"
locator: "Appendix B.4"
review: draft
---

The **Gaussian negative log-likelihood** is the loss for a regression task in which the model predicts a mean $\mu_\theta(x)$ and a standard deviation $\sigma_\theta(x)$ for each input $x$, and the loss on a label $y$ is the negative logarithm of the density that the predicted Gaussian gives to $y$:

$$\ell\bigl((\mu_\theta,\sigma_\theta), y\bigr) = \log \sigma_\theta(x)^2 + \frac{(y-\mu_\theta(x))^2}{\sigma_\theta(x)^2} .$$

> [!notation]
> - $\mu$ — the mean that the model predicts for the label; $\mu_\theta$ is the mean of the model whose parameters are $\theta$.

```quote
With this loss function, the output of the neural network parameterizes the mean and standard deviation of a Gaussian distribution, which we denote as $f_{\theta}(x)=[\mu_{\theta}(x),\sigma_{\theta}(x)]$. The objective is to minimize the negative log likelihood of the training labels under the predicted distribution, $P_{\theta}(y|x)\sim\mathcal{N}(\mu_{\theta}(x),\sigma_{\theta}(x))$ [...]
```

## Remarks

- The source's expression is twice the negative log-likelihood of the label under the predicted Gaussian, less the constant $\log 2\pi$; neither the factor nor the constant changes the minimizer.
- The source uses the loss for regression, on the datasets with continuous labels, and measures the distance between a predicted distribution and the constant one by a Kullback–Leibler divergence (Section 3.2).
- The optimal constant solution for this loss predicts the mean of the training labels and their standard deviation (Appendix B.4).
