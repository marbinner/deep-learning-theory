---
type: assumption
summary: Every parameter of the network has an independent centred Gaussian prior with a common variance, so the prior is isotropic Gaussian on parameter space.
axis: initialization
source: "[[izmailov2021what]]"
locator: "Section 8.1"
review: draft
---

The prior over the parameters $\theta$ is the centred isotropic Gaussian

$$\theta \sim \mathcal{N}(0, v I_p),$$

with a common variance $v$ for all $p$ parameters. The source varies the prior variance to study the sensitivity of the posterior to the prior scale; [[wenzel2020how]] and [[noci2021disentangling]] use the standard normal case $v=1$.

> [!notation]
> - $v$ — the variance of the centred isotropic Gaussian prior over the parameters.

```quote
We use priors of the form $\mathcal{N}(0,\alpha^{2}I)$ and vary the prior variance $\alpha^{2}$.
```

## Remarks

- This is the isotropic special case of [[Gaussian prior on the weights]]; it includes the biases, rather than setting them to zero.
- Changing the prior variance changes the relative weight of the log-prior; [[noci2021disentangling]] vary the dataset size to vary that relative weight without changing the prior.
