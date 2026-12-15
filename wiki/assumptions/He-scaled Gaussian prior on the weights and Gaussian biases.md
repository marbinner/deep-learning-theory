---
type: assumption
summary: Each weight has an independent centred Gaussian prior whose variance is twice the inverse fan-in, and each bias has an independent centred Gaussian prior with standard deviation 0.05.
axis: initialization
source: "[[wenzel2020how]]"
locator: "Appendix N"
review: draft
---

Each weight of the multilayer perceptron has an independent centred Gaussian prior with variance twice the reciprocal of its layer's fan-in, the He-scaled normal prior, and each bias has an independent centred Gaussian prior with standard deviation 0.05.

```quote
As a result, we considered a He normal prior (He et al., 2015) for the weights of $\texttt{mlp}_{\bm{\theta}}$ and a normal prior, with standard deviation 0.05, for the bias terms. We similarly adapted the choice of the priors for the MLPs used to learn over the data generated in this way.
```

## Remarks

- The source also uses a He-scaled prior with a standard normal bias prior on the ResNet-20 CIFAR-10 experiment (Appendix L), and says the bias scale 0.05 avoids a degenerate one-class synthetic dataset.
