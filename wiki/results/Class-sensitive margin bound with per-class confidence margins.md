---
type: result
summary: For multi-class classification with per-class confidence margins, the zero-one risk is bounded by the empirical class-imbalanced margin loss plus a term in the square root of the sum of class sample counts over squared class margins.
rigor: proved
kind: theorem
provenance: published
source: "[[cortes2025balancing]]"
locator: "Section 5"
assumes: ["[[Class-sensitive Rademacher complexity bounded by per-class feature norms]]"]
uses: ["[[Class-imbalanced margin loss]]"]
independent-of: [target, initialization, objective, algorithm]
quantity: ["[[Classification error]]"]
about: ["[[Margins under class imbalance]]"]
review: draft
---

Let $c$ be the number of classes, let $h:\mathcal{X}\times\mathcal{Y}\to\mathbb{R}$ be a scorer, and let $\rho=(\rho_1,\ldots,\rho_c)$ with $\rho_k>0$ be confidence margins. Under [[Class-sensitive Rademacher complexity bounded by per-class feature norms]], with probability at least $1-\delta$ over a sample of $n$ examples, every $h\in\mathcal{F}$ satisfies

$$R(h)\le\hat R_S^\rho(h)+\frac{4\sqrt{2}\,\Lambda_{\mathcal{F}} r c}{n}\sqrt{\sum_{k=1}^{c}\frac{n_k}{\rho_k^2}}+O\!\left(\frac{1}{\sqrt{n}}\right),$$

where $R(h)$ is the risk of the zero-one loss, $\hat R_S^\rho(h)=\frac{1}{n}\sum_{i=1}^{n}\mathcal{M}_\rho(h,x_i,y_i)$ is the empirical [[Class-imbalanced margin loss]], and the last term contains the logarithmic and confidence terms. The class-sensitive term weights each class's sample count $n_k$ by the inverse square of its confidence margin $\rho_k$.

```quote
Margin bound. We establish a general multi-class margin-based
generalization bound in terms of the empirical multi-class
class-imbalanced ${\boldsymbol{\rho}}$-margin loss and the empirical
${\boldsymbol{\rho}}$-class-sensitive Rademacher complexity
(Theorem E.3). The bound takes the following
form:

$${\mathscr{R}}_{\ell^{\rm{multi}}_{0-1}}(h)\leq\widehat{\mathscr{R}}_{S}^{{\boldsymbol{\rho}}}(h)+4\sqrt{2c}\,\mathfrak{R}_{m}^{{\boldsymbol{\rho}}}({\mathscr{H}})+O(1/\sqrt{m}).$$
[...]
Combining such an upper bound and
Theorem E.3 or
Theorem F.2, gives directly the
following general margin bound:

$\displaystyle{\mathscr{R}}_{\ell^{\rm{multi}}_{0-1}}(h)$
$\displaystyle\leq\widehat{\mathscr{R}}_{S}^{{\boldsymbol{\rho}}}(h)+\frac{4\sqrt{2}\Lambda_{{\mathscr{H}}}rc}{m}\sqrt{\sum_{k=1}^{c}\frac{m_{k}}{\rho_{k}^{2}}}+O\left(\frac{1}{\sqrt{m}}\right),$

where the last term includes the $\log$-$\log$ terms and the
$\delta$-confidence term.
```

> [!notation]
> - $c$ — the number of classes.
> - $h$ — the scorer or hypothesis.
> - $\rho$ — the vector of class confidence margins.
> - $\delta$ — the failure probability of the bound.
> - $\Lambda_{\mathcal{F}}$ — the complexity constant of the hypothesis set.
> - $r$ — the bound on the feature-map norm.

## Remarks

The source also proves consistency of the class-imbalanced margin loss and derives the IMMAX algorithm, in which the margins $\rho_k$ are chosen by cross-validation. The source rewrites the class-sensitive sum using a Rényi divergence of order three and suggests searching the normalized margin vector near the vector of class sample counts raised to the one-third power. The bound is on the risk under the data distribution; it does not itself impose a balanced test distribution.
