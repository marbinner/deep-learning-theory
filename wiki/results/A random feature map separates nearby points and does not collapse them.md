---
type: result
summary: "A random ReLU feature map multiplies the inner product of two unit vectors by a factor that depends only on their angle, which increases the distances between nearby points, so it cannot induce the within-class variability collapse."
rigor: proved
kind: proposition
provenance: published
source: "[[beaglehole2024average]]"
locator: "Proposition A.1, from Cho and Saul (2009)"
excludes: ["[[Neural collapse]]"]
about: ["[[Average gradient outer product]]"]
assumes: ["[[Two fixed unit-length vectors]]", "[[ReLU]]", "[[Gaussian feature weights of variance two over D]]"]
independent-of: ["target", "objective", "algorithm", "regime"]
review: draft
---

Let $x$ and $y$ be two fixed unit vectors with inner product $r$, and let $W$ be a random matrix with independent Gaussian entries of variance $2/D$. Then the expected inner product of the ReLU feature maps of $x$ and $y$ is

$$\mathbb{E}\big(\sigma(Wx)^\top \sigma(Wy)\big) = \frac{1}{\pi}\big(\sin\theta + (\pi - \theta)\cos\theta\big), \qquad \theta = \cos^{-1} r,$$

with the variance of the product scaling as $1/D$ and the product sub-exponential, so the product is well concentrated. The distances between data points generally increase under a random feature map, and increase relatively more when the angle between the points is close to zero.

```quote
Let $x,y\in\mathbb{R}^{d}$ be two fixed vectors of unit length. Let $W\in\mathbb{R}^{D\times d}$ be a weight matrix whose entries are initialized i.i.d. from $\mathcal{N}(0,2/D).$ Assume $x^{\top}y=r.$ Then, for $\sigma(\cdot)=\ReLU(\cdot)$, $\displaystyle\mathbb{E}(\sigma(Wx)^{\top}\sigma(Wy))=\frac{1}{\pi}\left(\sin\theta+(\pi-\theta)\cos\theta\right)~,$ where $\theta=\cos^{-1}r$. Moreover, the variance of this dot product scales with $1/D,$ and the product is sub-exponential, making it well-concentrated.
```

```figure
id: random-relu-feature-inner-product
title: Expected inner product of two random ReLU feature maps against the angle *θ* between their unit inputs
about: Equation (8) of Proposition A.1 of Beaglehole, Súkeník, Mondelli and Belkin (2024), arXiv:2402.13728: for two fixed unit vectors of inner product r = cos θ and a random matrix W with independent Gaussian entries of variance 2/D, the expected inner product of their ReLU feature maps is (1/π)(sin θ + (π − θ) cos θ). The curve is drawn for θ from 0 to π radians, against the expected inner product from 0 to 1.
x: angle *θ* in radians | 0 .. 3.14159
y: expected inner product | 0 .. 1
series: expected inner product | (sin(x) + (pi - x)*cos(x))/pi
```

> [!notation]
> - $r$ — the inner product of the two unit vectors of the proposition on random feature maps; the source writes it `r`.

## Remarks

- The consequence for [[Deep recursive feature machine|Deep RFM]] is that the random feature map after the projection cannot cause the within-class variability collapse: the distances between points of the same class grow, so the within-class variability on average marginally increases or stays constant, which agrees with the source's measurements on all datasets it considers, for both ReLU and cosine activations.
- The within-class variability collapse of Deep RFM comes from the projection onto the square root of the [[Average gradient outer product (definition)|average gradient outer product]], not from the random feature map: the source's measurements across its datasets and feature maps show that the improvement in the within-class metric is entirely due to the projection and that the random feature map worsens it (Section 4 and Appendix E). The source separately remarks, in the setting of its asymptotic analysis (Section 5.1), that the perturbation parameter of the feature-map kernel measures how far the feature-map kernel is from linear and so how easily the data is separated linearly.
- The source also reads this as support for the connection between Deep RFM and neural networks: in trained networks the within-class variability metric does not significantly change after applying the ReLU in the source's setting (Figure 2 of the source), as the proposition predicts.
- The proposition is due to Cho and Saul (2009); the source states it as a known result about random ReLU feature maps.