---
type: assumption
summary: The first layer takes one full-batch gradient step on the squared loss with learning rate of order one while the output weights stay at initialization.
axis: algorithm
source: "[[ba2022highdimensional]]"
locator: "Section 2.1 and Conjecture 4"
review: draft
---

The output weights are held at their initial values while the first layer takes one full-batch gradient step on the squared loss of the training sample, with learning rate $\eta = \Theta(1)$. The second layer is not trained as part of this condition; the resulting first-layer weights are $W_1$. The conjecture of [[ba2022highdimensional]] evaluates the trained features on new data and labels independent of $W_1$.

```quote
Given training examples $\{(\boldsymbol{x}_{i},y_{i})\}_{i=1}^{n}$, we learn the two-layer NN (1.1) by minimizing the empirical risk: $\mathcal{L}(f)={\frac{1}{n}}\sum_{i=1}^{n}\ell(f(\boldsymbol{x}_{i}),y_{i})$, where $\ell$ is the squared loss $\ell(x,y)=\frac{1}{2}(x-y)^{2}$.
[...]
In contrast, we are interested in learning the feature map (representation); hence we first fix $\boldsymbol{a}$ (at initialization) and perform gradient descent on $\boldsymbol{W}$.
We write the initialized first-layer weights as $\boldsymbol{W}_{0}$, and the weights after $t$ gradient steps as $\boldsymbol{W}_{t}$. The gradient update with learning rate $\eta>0$ is given as: $\boldsymbol{W}_{t+1}=\boldsymbol{W}_{t}+\eta\sqrt{N}\cdot\boldsymbol{G}_{t}$, where
[...]
The odd activation $\sigma$ ensures that the initialized $\mathbf{CK}_{0}$ does not contain “uniformative” spikes – see [BP22]. in addition to Assumption 1, and $\eta=\Theta(1)$.
Given new training data/labels $\tilde{\boldsymbol{X}},\tilde{\boldsymbol{y}}$ (independent of $\boldsymbol{W}_{1}$), define $\boldsymbol{\Phi}=\frac{1}{\sqrt{N}}\sigma(\tilde{\boldsymbol{X}}\boldsymbol{W}_{1}),\bar{\boldsymbol{\Phi}}=\frac{1}{\sqrt{N}}\mathopen{}\mathclose{{\left(\mu_{1}\tilde{\boldsymbol{X}}\boldsymbol{W}_{1}+\mu_{2}\boldsymbol{Z}}}\right),$
```

## Remarks

- The source writes the width as `N`; this note writes $m$.
- This condition differs from [[First-layer gradient steps then ridge regression on an independent sample]], which adds ridge regression on the second layer, and from [[One full-batch gradient step then ridge regression on a fresh batch]], which assumes a different initialization and resamples at each step.
