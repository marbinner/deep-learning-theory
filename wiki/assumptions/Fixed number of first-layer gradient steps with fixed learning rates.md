---
type: assumption
summary: The second-layer weights stay at initialization while the first-layer weights take a fixed number of full-batch gradient steps on the squared loss at fixed learning rates, with the conjugate kernel evaluated on an independent test sample.
axis: algorithm
source: "[[wang2024nonlinear]]"
locator: "Section 2.2, Eq. (2.12) and Assumption 4(e)"
review: draft
---

The output weights of the two-layer network are held at their initial values while the first-layer weights take $T$ full-batch gradient descent steps on the mean squared error over one training sample, with learning rates $\eta_1,\ldots,\eta_T$ scaled by the square root of the width and fixed independently of the sample size, input dimension and width. The number of steps $T$ is fixed independently of those sizes. The trained first-layer weights are then evaluated on an independent test sample and its labels.

```quote
Given are an input feature matrix
$\boldsymbol{X}=[\boldsymbol{x}_{1},\ldots,\boldsymbol{x}_{n}]^{\top}\in\mathbb{R}^{n\times d}$ and labels $\boldsymbol{y}\in\mathbb{R}^{n}$
for $n$ samples, where $y_{i}=f_{*}(\boldsymbol{x}_{i})+\text{noise}$.
We consider the training of first-layer weights $\boldsymbol{W}$
to minimize the mean squared error

$$\mathcal{L}(\boldsymbol{W})={\frac{1}{2n}}\sum_{i=1}^{n}(f_{\text{NN}}(\boldsymbol{x}_{i})-y_{i})^{2},$$

fixing the second-layer weight vector $\boldsymbol{a}$.
From a random initialization $\boldsymbol{W}_{0}\in\mathbb{R}^{d\times N}$, and
over $T$ steps with learning rates $\eta_{1},\ldots,\eta_{T}$ scaled by
$\sqrt{N}$, the gradient descent (GD) updates take the form

$$\boldsymbol{W}_{\!t+1}=\boldsymbol{W}_{\!t}+\eta_{t+1}\sqrt{N}\cdot\boldsymbol{G}_{t},\qquad\boldsymbol{G}_{t}=-\nabla\mathcal{L}(\boldsymbol{W}_{t}).$$
[...]
The number of iterations $T$ and learning rates $\eta_{1},\ldots,\eta_{T}$ are
fixed independently of $n,d,N$.
```

> [!notation]
> - $T$ — the number of first-layer gradient steps.

## Remarks

- The source writes the width as `N` and the total learning rate as `\eta=\sum_{t=1}^{T}\eta_{t}`; this note writes the width as $m$. Its update scales the learning rates by `\sqrt{N}`, which is the same convention as [[One first-layer gradient step with learning rate of order one]].
- Unlike [[First-layer gradient steps then ridge regression on an independent sample]], the output layer is not fitted by ridge regression here; the result characterizes the conjugate kernel of the trained first-layer features on an independent test sample.
- The learning rates are fixed constants independent of the sizes (Assumption 4(e)); the source does not require each to be of order one separately. The result's total step size is their sum.
