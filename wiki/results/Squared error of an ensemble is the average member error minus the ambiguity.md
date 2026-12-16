---
type: result
summary: For squared loss, the squared error of an ensemble equals the weighted average of the members' squared errors minus the ensemble's ambiguity, pointwise for every input and label.
rigor: proved
kind: lemma
provenance: published
source: "[[audhkhasi2013generalized]]"
locator: "Lemma 2, Eq. (15)"
assumes: ["[[Ensemble predictor]]", "[[Squared loss]]"]
independent-of: [data, target, architecture, initialization, regime]
quantity: ["[[Ambiguity of an ensemble]]"]
review: draft
---

Let $\bar f$ be the [[Ensemble predictor]] with members $f_1, \dots, f_M$ and weights $\alpha_1, \dots, \alpha_M$, and let $a(x)$ be its [[Ambiguity of an ensemble|ambiguity]]. For the [[Squared loss|squared loss]], at every input $x$ and label $y$,

$$\bigl( y - \bar f(x) \bigr)^2 = \sum_{j=1}^{M} \alpha_j \bigl( y - f_j(x) \bigr)^2 - a(x) .$$

The ambiguity is the only term that involves more than one member: the first term is what the members would lose on their own, and the second is what averaging them removes.

```quote
(Ambiguity Decomposition (AD) [25])

Consider an ensemble of $K$ experts $\{f_{k}:\mathcal{X}\rightarrow\mathcal{R},k=1,2,\ldots,K\}$ and let $f=\sum_{k=1}^{K}w_{k}f_{k}$ be a convex combination of these experts. Then

$\displaystyle[Y-f]^{2}$
$\displaystyle=\sum_{k=1}^{K}w_{k}[Y-f_{k}]^{2}-\sum_{k=1}^{K}w_{k}[f_{k}-f]^{2}\quad\forall(X,Y)\in\mathcal{X}\times\mathcal{R}\;.$

(15)
```

```figure
id: ensemble-ambiguity-decomposition
title: Squared error of the ensemble against the ambiguity *a*
about: The ambiguity decomposition of Lemma 2, Eq. (15) of Audhkhasi, Sethy, Ramabhadran and Narayanan, "Generalized Ambiguity Decomposition for Understanding Ensemble Diversity" (2013): the squared error of the ensemble is the weighted average of the members' squared errors minus the ambiguity *a*. The average member squared error is held fixed by the control and the figure draws the ambiguity from 0 to 1 (a range of the figure, not a bound in the paper; by the identity the ambiguity cannot exceed the average member squared error); the grey line is that average, so the gap between the two lines is the ambiguity.
x: ambiguity *a* | 0 .. 1
y: squared error | 0 .. 1
control: avg | average member squared error | 0.25 .. 1 step 0.05 | 1
series: ensemble squared error | if(x <= avg, avg - x, nan)
series: average member squared error | avg | grey
```

## Proof

For each member, write $y - f_j(x) = (y - \bar f(x)) + (\bar f(x) - f_j(x))$ and expand:

$$\sum_{j=1}^{M} \alpha_j \bigl( y - f_j(x) \bigr)^2 = \sum_{j=1}^{M} \alpha_j \bigl( y - \bar f(x) \bigr)^2 + 2 \bigl( y - \bar f(x) \bigr) \sum_{j=1}^{M} \alpha_j \bigl( \bar f(x) - f_j(x) \bigr) + a(x).$$

The first term is $(y - \bar f(x))^2$, because the weights sum to one. The cross term vanishes, because $\sum_j \alpha_j (\bar f(x) - f_j(x)) = \bar f(x) - \sum_j \alpha_j f_j(x) = 0$. Rearranging gives the identity. The source proves it in the same way, by expanding the weighted sum of the members' squared errors around the combination, in its own notation.

## Remarks

- The identity is exact for squared loss and says nothing about another loss. [[audhkhasi2013generalized]] give a generalized version, for a loss that is twice differentiable in its prediction with continuous second derivative over the smallest closed interval containing the label and all the members' predictions, with the members' predictions finite and with the supremum of the second derivative at the ensemble prediction over that interval finite and strictly positive, as an upper bound with a curvature term that does not vanish in general (Theorem 1).
- It is pointwise in the input and the label, so it holds for every predictor and every distribution; it does not say that the ambiguity is large, only that a larger ambiguity lowers the ensemble's squared error when the average member error is held fixed.
- The identity is the ensemble version of the bias–variance decomposition, and [[audhkhasi2013generalized]] note the relation: the bias–variance decomposition reduces to it when the members have the same functional form and the training sets are drawn from a convex mixture (Section I).
- The source cites earlier work for the squared-loss case; the version above is its Lemma 2, with the weights written $\alpha_j$ and the number of members $M$ instead of `w_k` and `K`.