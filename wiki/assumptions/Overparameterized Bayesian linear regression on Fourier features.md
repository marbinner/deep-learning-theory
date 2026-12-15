---
type: assumption
summary: Synthetic regression with five training examples and more linear parameters than examples, using a ten-dimensional Fourier basis for the data-generating process, with one misspecified model using a Fourier basis of order 20.
axis: [data, target]
source: "[[zhang2024if]]"
locator: "Appendix C.1"
review: draft
---

The data-generating process draws a scalar input uniformly from $[-1,1]$ and maps it to a ten-dimensional Fourier basis; the label is normal with mean equal to the sum of the ten features and variance one. Every training set has five samples, so the linear model has more parameters than observations. In the Misspecified likelihood I setting, the model uses a Fourier basis of order 20 instead of the ten-dimensional data-generating basis.

```quote
To begin, we will outline the data-generating process for the synthetic data used in the experiment. We sample $x$ uniformly from the $[-1,1]$ interval and pass it through a Fourier transformation to construct the input of the data.

[...]

The distribution of the output $y\in\mathbb{R}$ given an input ${\boldsymbol{x}}$, denoted as $\nu(y|{\boldsymbol{x}})$, follows a Normal distribution with mean $\mathbf{1}^{T}{\boldsymbol{x}}$ and variance $1.0$, where $\mathbf{1}$ is an all-ones vector. That is, $\nu(y|{\boldsymbol{x}})=\mathcal{N}(\mathbf{1}^{T}{\boldsymbol{x}},1.0)$.

[...]

In all the experiments, every training set consists of only 5 samples. Since there are more parameters than the number of training data points, our setting falls within the “overparameterized” regime where CPE has been observed in Bayesian deep learning (Wenzel et al., 2020).
```

## Remarks

- The source uses the same data-generating process in four model settings: no misspecification, two misspecified Gaussian likelihood variances, and a misspecified prior variance (Appendix C.1).
- The source writes the linear coefficients as a vector and the Fourier basis as a vector-valued function; this note describes the same construction in words.
