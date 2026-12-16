---
type: assumption
summary: A prompt demonstrates one random linear function in isotropic Gaussian inputs, with independent label noise on its demonstrations and a clean query label.
axis: [data, target]
source: "[[cheng2024exploring]]"
locator: "Section 2, noisy linear regression task"
review: draft
---

In a task of in-context linear regression with additive label noise, a coefficient vector $w \sim \mathcal{N}(0,I_d)$ and the inputs $x_1,\dots,x_k,x_{\text{query}} \sim \mathcal{N}(0,I_d)$ are drawn independently. The query label is $w^\top x_{\text{query}}$, and each demonstration $i$ carries the label

$$y_i = w^\top x_i + \varepsilon_i,$$

where the noise terms $\varepsilon_i$ are independent draws from a label-noise distribution fixed by the experiment and independent of $x_i$ and $w$.

```quote
In this part, we build a synthetic dataset to train a transformer, aiming for it to acquire ICL capability to learn linear regression functions from in-context demonstrations. Specifically, we consider the class of linear functions
$F=\{f_{w}|f_{w}(x)=w^{T}x,w\in\mathbb{R}^{d}\},$
and each training sample in the dataset can be formulated as
$P=(x_{1},f_{w}(x_{1}),\cdots,x_{k},f_{w}(x_{k})),$
with input samples and function parameter $w$ both drawn from an isotropic Gaussian distribution, i.e., $x_{i},w\sim N(0,I_{d})$. For noisy-label learning, Gaussian noise $\epsilon_{i}\sim N(0,\sigma_{train}^{2})$ is added to the demonstrations, resulting in $f_{w}(x_{i})+\epsilon_{i}$.

Transformer inference with in-context demonstrations.
After training the transformer model $M_{\theta}(\cdot)$ with parameters $\theta$, ICL inference is conducted by prompting
$P=(x_{1},f_{w}(x_{1}),\cdots,x_{k},f_{w}(x_{k}),x_{q}),$
where ${(x_{i},f_{w}(x_{i})}$ represent in-context demonstrations and $x_{q}$ is the query input. For in-context inference, a ground-truth function $f_{w}$ from $F$ is randomly sampled, with $w$ and $x_{i}$ both drawn from $N(0,I_{d})$, resulting in $f_{w}(x)=w^{T}x$. In the noisy-linear regression, noise $\epsilon_{i}\sim N(0,\sigma_{test}^{2})$ is added independently to each demonstration $f_{w}(x_{i})+\epsilon_{i}$. However, during evaluation, the ground truth of the query $x_{q}$ is kept as $w^{T}x_{q}$ without adding noise.
```

> [!notation]
> - $x_{\text{query}}$ — the query input of the prompt.
> - $\varepsilon_i$ — the additive label noise on demonstration $i$.

## Remarks

- The source writes the number of demonstrations as `k`, the query input as `x_q`, and the label noise as `epsilon_i`; this note writes $k$, $x_{\text{query}}$ and $\varepsilon_i$, with $k$ the count of demonstrations in the prompt.
- The distribution of the label noise is not fixed here: the statements under this condition name the Gaussian, uniform, exponential or Poisson family and its parameter.
