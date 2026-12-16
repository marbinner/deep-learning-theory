---
type: assumption
aliases: [First-layer gradient descent then ridge regression on fresh data]
summary: The first layer takes a fixed number of full-batch gradient steps on one training sample, then the output layer is fitted by ridge regression on an independent sample.
axis: algorithm
source: "[[ba2022highdimensional]]"
locator: "Section 2.1"
review: draft
---

The output weights are held at their initial values while the first-layer weights take $t$ full-batch gradient steps on the squared loss of one training sample, with learning rate $\eta$. The first layer is then frozen, and the output weights are fitted by ridge regression on an independent training sample of the same size, with penalty $\lambda > 0$.

```quote
Given training examples $\{(\boldsymbol{x}_{i},y_{i})\}_{i=1}^{n}$, we learn the two-layer NN (1.1) by minimizing the empirical risk: $\mathcal{L}(f)={\frac{1}{n}}\sum_{i=1}^{n}\ell(f(\boldsymbol{x}_{i}),y_{i})$, where $\ell$ is the squared loss $\ell(x,y)=\frac{1}{2}(x-y)^{2}$. [...] We write the initialized first-layer weights as $\boldsymbol{W}_{0}$, and the weights after $t$ gradient steps as $\boldsymbol{W}_{t}$. [...] After obtaining the updated weights $\boldsymbol{W}_{1}$, we evaluate the quality of the new CK features by computing the prediction risk of the kernel ridge regression estimator on top of the first-layer representation. [...] To circumvent this difficulty, we estimate the regression coefficients $\hat{\boldsymbol{a}}$ using a new set of training data $\{\tilde{\boldsymbol{x}}_{i},\tilde{y}_{i}\}_{i=1}^{n}$, which for simplicity we assume to have the same size as the original dataset.
```

## Remarks

- The source uses one training sample for the first-layer steps and an independent sample for the second-layer ridge regression. This differs from [[Two-step training one step on the first layer then the output layer]], which splits a single sample into two disjoint halves.
- [[One full-batch gradient step then ridge regression on a fresh batch]] draws a fresh batch at each first-layer step; here the same sample is used for the $t$ steps of the first layer.
