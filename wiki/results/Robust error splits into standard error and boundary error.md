---
type: result
summary: Robust classification error equals standard classification error plus boundary error, the probability that a correctly classified input lies within the perturbation radius of the decision boundary.
rigor: proved
kind: proposition
provenance: published
source: "[[zhang2019theoretically]]"
locator: "Eq. (1), Section 2.3"
assumes: ["[[Binary classification task]]"]
uses: ["[[Robust classification error]]"]
independent-of: [data, algorithm, architecture, initialization, objective, regime]
quantity: ["[[Robust classification error]]"]
review: draft
---

Let $(x,y)\sim\mathcal{D}$ be a [[Binary classification task|binary classification distribution]] with labels in $\{\pm1\}$, and let $f:\mathcal{X}\to\mathbb{R}$ be a measurable score function with classifier $\operatorname{sign}(f)$. Let $\varepsilon>0$ be a perturbation radius in a norm on $\mathcal{X}$, and let $\beta$ be the [[Robust classification error|robust classification error]] of $f$ against norm-ball perturbations of radius $\varepsilon$ and $\beta_{\mathrm{std}}$ its standard classification error. Define the **boundary error** $\beta_{\mathrm{bdy}}$ as the probability that an input is classified correctly without an adversary but lies within radius $\varepsilon$ of the decision boundary:

$$\beta_{\mathrm{bdy}}=\mathbb{P}_{(x,y)\sim\mathcal{D}}\bigl[f(x)y>0\ \text{and there is }x'\text{ with }\lVert x'-x\rVert\le\varepsilon\text{ and }f(x)f(x')\le0\bigr].$$

Then

$$\beta=\beta_{\mathrm{std}}+\beta_{\mathrm{bdy}}.$$

> [!notation]
> - $\beta$ — the robust classification error: the probability that the classifier errs on some input within the allowed perturbation of a fresh example.
> - $\beta_{\mathrm{std}}$ — the standard classification error: the probability that the classifier errs on a fresh example without an adversary.
> - $\beta_{\mathrm{bdy}}$ — the boundary error: the probability that a correctly classified input lies within the perturbation radius of the decision boundary.
> - $\varepsilon$ — the radius of the perturbation ball in the norm on $\mathcal{X}$.
> - $\operatorname{sign}$ — the sign function, with $\operatorname{sign}(0)=+1$.

```quote
### 2.3 Boundary error

We introduce the boundary error defined as
$\mathcal{R}_{\text{bdy}}(f):=\mathbb{E}_{(\bm{X},Y)\sim\mathcal{D}}\mathbf{1}\{\bm{X}\in\mathbb{B}(\text{DB}(f),\epsilon),f(\bm{X})Y>0\}.$
We have the following decomposition of $\mathcal{R}_{\mathrm{rob}}(f)$:

$\displaystyle\mathcal{R}_{\mathrm{rob}}(f)=\mathcal{R}_{\mathrm{nat}}(f)+\mathcal{R}_{\text{bdy}}(f).$
```

## Proof

In the source, Section 2.3, Eq. (1). The event that the standard classifier errs, $f(x)y\le0$, and the event that the input is not erred on at $x$ but some input within radius $\varepsilon$ has opposite or zero score, are disjoint; their union is the event that some input in the $\varepsilon$-neighborhood of $x$ is misclassified, which is the robust error.

## Remarks

- The source writes the robust error as `\mathcal{R}_{\mathrm{rob}}(f)`, the natural error as `\mathcal{R}_{\mathrm{nat}}(f)`, the boundary error as `\mathcal{R}_{\text{bdy}}(f)` and the perturbation radius as `\epsilon`; this note writes them $\beta$, $\beta_{\mathrm{std}}$, $\beta_{\mathrm{bdy}}$ and $\varepsilon$.
- The decomposition is purely geometric: the robust error is the clean error plus the mass of correctly classified inputs that lie in the boundary layer of width $\varepsilon$. A classifier can reduce its boundary error only by moving its decision boundary away from the data, which may increase its standard error.
- The decomposition holds for every distribution and every measurable score function; what changes across distributions is the size of the boundary term and the tension between the two terms.
