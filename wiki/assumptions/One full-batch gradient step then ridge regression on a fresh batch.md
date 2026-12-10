---
type: assumption
summary: The first layer takes full-batch gradient steps on the squared loss with a fresh batch at each step, then the second layer is fitted by ridge regression on an independent batch.
axis: algorithm
source: "[[dandi2023how]]"
locator: "Assumption 2"
review: draft
---

Training a two-layer network is split between the two layers, on separate data. The first layer takes $T \ge 1$ full-batch gradient steps on the squared loss, and each step uses a fresh batch of $n$ samples drawn from the data distribution:

$$\theta^{(1)}_{t+1} = \theta^{(1)}_t - \frac{\eta}{2n} \sum_{i=1}^{n} \nabla_{\theta^{(1)}} \bigl(y_i - f(x_i; \theta^{(1)}_t, \theta^{(2)}_0)\bigr)^2,$$

with the second-layer parameters held at their initial value $\theta^{(2)}_0$ throughout. After the $T$ steps the first layer is frozen and the second layer is fitted by ridge regression on an independent batch,

$$\hat\theta^{(2)} = \arg\min_{\theta^{(2)}} \frac{1}{2n} \sum_{i=1}^{n} \bigl(y_i - f(x_i; \theta^{(1)}_T, \theta^{(2)})\bigr)^2 + \lambda \lVert \theta^{(2)} \rVert^2,$$

with penalty $\lambda$. The data of the first and of the second stage are independent.

```quote
Given the initial conditions, the weights are trained with the following two-step full-batch gradient descent: [...] First layer training: for every gradient step $t\leq T$, a fresh batch of training data $\{(\bm{z}^{\nu},y^{\nu})\}_{\nu=1}^{n}$ is drawn from the model in Assumption 1, and the first layer weights are updated according to: [...] Second layer training: once the first layer is trained for $T$ steps, the second layer weights $\bm{a}$ are trained to optimality on an independent batch of data by performing ridge regression with the features learned in the first step:
```

> [!notation]
> - $T$ — the number of gradient steps on the first layer.

## Remarks

- The source writes the first-layer weights as a matrix with rows $w_i$, the output weights as `a`, and the width as `p`; this note writes the two layers' parameters as $\theta^{(1)}$ and $\theta^{(2)}$, and the statements write the width $m$.
- This is the procedure of [[One gradient step adds a spike per degree to the feature matrix]] with the sample splitting replaced by resampling and the single step allowed to become several: there the two stages use the two halves of one dataset, here each stage draws its own data.
- The source says the resampling is for convenience and that it expects the picture to hold without it, at a slightly worse sample complexity (Section 3.2).
