---
type: definition
kind: property
summary: A random linear measurement operator that preserves the squared Frobenius norm in expectation, concentrates around it, and has a bounded operator norm.
axis: data
source: "[[recht2010guaranteed]]"
locator: "Definition 4.1"
models: ["[[Matrix sensing]]"]
review: draft
---

A random linear measurement operator $\mathcal{A} : \mathbb{R}^{D_1 \times D_2} \to \mathbb{R}^{k}$ of [[Matrix sensing (definition)|matrix sensing]] is **nearly isometric** when three conditions hold. First, it is isometric in expectation: for every matrix $Z$,

$$\mathbb{E}\left[ \lVert \mathcal{A}(Z) \rVert^2 \right] = \lVert Z \rVert_{\mathrm{F}}^2 .$$

Second, its squared norm concentrates: for every $0 < \varepsilon < 1$,

$$\mathbb{P}\left( \left| \lVert \mathcal{A}(Z) \rVert^2 - \lVert Z \rVert_{\mathrm{F}}^2 \right| \ge \varepsilon \lVert Z \rVert_{\mathrm{F}}^2 \right) \le 2 \exp\left( -\frac{k}{2} \left( \frac{\varepsilon^2}{2} - \frac{\varepsilon^3}{3} \right) \right) .$$

Third, its operator norm is bounded in probability: for every $t > 0$,

$$\mathbb{P}\left( \lVert \mathcal{A} \rVert \ge 1 + \sqrt{\frac{D_1 D_2}{k}} + t \right) \le \exp(-\gamma k t^2)$$

for some constant $\gamma > 0$.

```quote
Let $\mathcal{A}$ be a random variable that takes values in linear maps from $\mathbb{R}^{m\times n}$ to $\mathbb{R}^{p}$. We say that $\mathcal{A}$ is nearly isometrically distributed if for all $X\in\mathbb{R}^{m\times n}$

$$\mathbf{E}[\|\mathcal{A}(X)\|^{2}]=\|X\|_{F}^{2}\,$$

(4.1)

and for all $0<\epsilon<1$ we have,

$$\mathbf{P}(|\|\mathcal{A}(X)\|^{2}-\|X\|_{F}^{2}|\geq\epsilon\|X\|_{F}^{2})\leq 2\exp\left(-\frac{p}{2}({\epsilon^{2}}/{2}-{\epsilon^{3}}/{3})\right)$$

(4.2)

and for all $t>0$, we have

$$\mathbf{P}\left(\|\mathcal{A}\|\geq 1+\sqrt{\frac{mn}{p}}+t\right)\leq\exp(-\gamma pt^{2})$$

(4.3)

for some constant $\gamma>0$.
```

> [!notation]
> - $\varepsilon$ — the relative distortion of the squared norm in the concentration bound.
> - $\gamma$ — the constant of the tail bound on the operator norm.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Remarks

- The source calls such a map "nearly isometrically distributed"; this note names the property.
- The Gaussian ensemble is the example the source gives: the matrix representation has independent entries $\mathcal{N}(0, 1/k)$, and the symmetric Bernoulli and sparse-sign ensembles have the same property ([[recht2010guaranteed]], Section 4). A random projection is another.
- The three conditions are those the source's proof uses: the first two for the distortion of a fixed matrix and of a subspace, the third to pass from one subspace to a nearby one.
