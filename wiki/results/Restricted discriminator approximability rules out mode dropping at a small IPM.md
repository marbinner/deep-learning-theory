---
type: result
summary: In the realizable case, restricted approximability of a discriminator class on a generator class implies that a small IPM rules out significant mode dropping.
rigor: proved
kind: theorem
provenance: published
source: "[[bai2018approximability]]"
locator: "Abstract; Section 1.2, Eq. (5) and the discussion after it"
assumes: ["[[Generative adversarial network (definition)]]", "[[Generative adversarial game (definition)]]", "[[Data distribution belongs to the generator class]]"]
independent-of: [target, initialization, algorithm, regime]
about: ["[[Generative adversarial networks]]", "[[Mode loss during adversarial training]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Let $\mathcal{C}$ be a generator class and $\mathcal{Q}$ a discriminator class whose integral probability metric has restricted approximability on $\mathcal{C}$: there are monotone nonnegative functions $\gamma_1$ and $\gamma_2$, both vanishing at zero, such that up to universal constants $\gamma_1(W_1)\lesssim W_{\mathcal{Q}}\lesssim\gamma_2(W_1)$ for every generator distribution in $\mathcal{C}$ and the data distribution. In the realizable case where the data distribution belongs to the generator class, a small value of the metric forces the Wasserstein-1 distance to be small, so a generator whose discriminator metric is small cannot have dropped a significant fraction of modes that are separated in Wasserstein distance. For this realizable case, [[bai2018approximability]] builds discriminator classes with this property for mixtures of Gaussians, exponential families, and invertible or injective neural-network generators, and reports synthetic experiments in which the test IPM tracks Wasserstein distance or KL divergence.

> [!notation]
> - $\mathcal{C}$ — the generator class.
> - $\mathcal{Q}$ — the discriminator class.
> - $\gamma$ — an increasing nonnegative function; subscripts 1 and 2 label the lower and upper functions of restricted approximability, vanishing at zero.

```quote
By contrast, we show in this paper that GANs can in principle learn
distributions in Wasserstein distance (or KL-divergence in many
cases) with polynomial sample complexity, if the discriminator class
has strong distinguishing power against the particular generator
class (instead of against all possible generators). For various
generator classes such as mixture of Gaussians, exponential
families, and invertible and injective neural networks generators,
we design corresponding discriminators (which are often neural nets
of specific architectures) such that the Integral Probability Metric
(IPM) induced by the discriminators can provably approximate the
Wasserstein distance and/or KL-divergence. This implies that if the
training is successful, then the learned distribution is close to
the true distribution in Wasserstein distance or KL divergence, and
thus cannot drop modes. Our preliminary experiments show that on
synthetic datasets the test IPM is well correlated with KL
divergence or the Wasserstein distance, indicating that the lack of
diversity in GANs may be caused by the sub-optimality in
optimization instead of statistical inefficiency.
```

## Remarks

- The guarantee is conditional on the trained generator attaining a small IPM; the paper does not prove that gradient-based adversarial training reaches one. It says the lack of diversity in practice may come from optimization suboptimality, which is exactly the gap this page concerns.
- The property is called restricted approximability and is defined in Section 1.2, Eq. (5), for a discriminator class relative to a generator class, with the paper focusing on the realizable case $p\in\mathcal{G}$; the lower bound gives the diversity consequence, while the upper bound gives the reverse guarantee that a large Wasserstein distance cannot have a small IPM; with bounded capacity, the Rademacher complexity relates the population and empirical IPMs.
- The paper's main neural-network designs require invertible or injective generators, and it notes that KL divergence is not informative for low-dimensional supports in the injective case.
