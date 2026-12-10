---
type: definition
kind: quantity
summary: The exponent of the power-law tail of the empirical spectral density of a layer's weight matrix, fitted by maximum likelihood on the largest eigenvalues.
source: "[[martin2018implicit]]"
locator: "Section 3.2"
uses: ["[[Marchenko-Pastur distribution]]"]
review: draft
---

Let $\mathbf{W}$ be the weight matrix of a layer, $N$ its number of input units and $M$ its number of output units, and let the empirical spectral density $\rho_{\mathrm{emp}}(\lambda)$ be the density of the eigenvalues of the normalized correlation matrix $\mathbf{X} = \frac{1}{N}\,\mathbf{W}^{\top}\mathbf{W}$. When that density has a tail that falls off as a power law,

$$\rho_{\mathrm{emp}}(\lambda) \sim \lambda^{-\alpha} \qquad \text{for } \lambda_{\min} < \lambda < \lambda_{\max},$$

the **power-law exponent** of the weight spectrum is the exponent $\alpha$. The source fits it with the Clauset–Shalizi–Newman method, maximum likelihood on a power law with a lower cutoff $\lambda_{\min}$ and an upper cutoff at the largest eigenvalue, as implemented in the `powerlaw` package; a truncated power law, with an exponential cutoff at $\lambda_{\max}$, is the alternative fit it compares against.

> [!notation]
> - $s$ — the exponent of the power-law decay of the ordered eigenvalues of the matrix.
> - $\mathbf{W}$ — the weight matrix of one layer of the network.
> - $N$ — the number of input units of the layer.
> - $M$ — the number of output units of the layer.
> - $\mathbf{X}$ — the normalized correlation matrix $\frac{1}{N}\,\mathbf{W}^{\top}\mathbf{W}$ whose eigenvalues the spectral density is built from.
> - $\rho_{\mathrm{emp}}$ — the empirical spectral density: the histogram of the eigenvalues $\lambda_i$ of $\mathbf{X}$.
> - $\alpha$ — the power-law exponent of the spectral density.

```quote
Once we have identified PL distributions visually (using a log-log histogram of the ESD, and looking for visual characteristics of Figure 5), we can fit the ESD to a PL in order to obtain the exponent $\alpha$. For this, we use the Clauset-Shalizi-Newman (CSN) approach [33], as implemented in the python PowerLaw package [2], [...] which computes an $\alpha$ such that

$$\rho_{emp}(\lambda)\sim\lambda^{-\alpha}.$$
```

## Remarks

- The exponent measures the shape of the tail of the spectrum, not its scale: a matrix whose eigenvalues decay as $\lambda_k = \lambda_1 k^{-s}$, with $s > 0$ the exponent of the decay of the ordered eigenvalues, has a spectral density with $\alpha = 1 + 1/s$, as [[zhou2023temperature]] show (Appendix A.2). A density that is exactly a power law on $[\lambda_{\min}, \lambda_{\max}]$ is a finite-size object; the source reads $\alpha$ as identifying which heavy-tailed universality class the tail exponent $\mu$ of the elements lies in, but says explicitly that a heavy-tailed ESD does not imply that the elements are heavy-tailed — the heavy-tailed distribution is posited as a model of the correlated part of the matrix — and in the moderately heavy-tailed class the relation between $\alpha$ and $\mu$ is linear with constants that must be fitted (Section 3.2).
- The estimator is reliable only in a range of exponents: the source states that it "only works reasonably well for exponents in the range $1.5 < \alpha \lesssim 3.5$" (Section 3.2), and exponents fitted beyond that range, as for some layers of InceptionV3, are not trustworthy by its own account.
- This $\alpha$ is not the [[Tail index|tail index]] of a heavy-tailed distribution in the sense of [[gurbuzbalaban2021heavy]], which is the exponent of the tail of a probability distribution of a random variable, nor the tail index of the gradient noise of [[simsekli2019tail]]; it is the exponent of the density of eigenvalues of one matrix. The three objects are related through the Pareto model of the matrix elements, but they are different quantities.
