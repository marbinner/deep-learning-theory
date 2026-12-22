---
type: result
summary: In the realizable case the minimax label complexity is logarithmic in the passive sample complexity exactly when the star number of the class is finite, and of the same order as the passive sample complexity when it is infinite.
rigor: proved
provenance: published
source: "[[hanneke2015minimax]]"
locator: "Theorem 3"
assumes: ["[[Realizable labels from the hypothesis class]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
shows: []
excludes: []
quantity: []
uses: []
models: []
architectures: []
review: draft
---

Let $\mathcal{C}$ be a [[Hypothesis class|hypothesis class]] with VC dimension $v$, and let the labels of the pool be given by a target that is a hypothesis of the class (the realizable case). Then the minimax label complexity $\Lambda_{\mathrm{RE}}(\varepsilon,\delta)$ — the least number of labels with which some active learner reaches [[Excess risk]] at most $\varepsilon$ with probability at least $1-\delta$, in the worst case over targets and input distributions — satisfies, for every $\varepsilon\in(0,1/9)$ and $\delta\in(0,1/3)$,

$$\max\left\{\min\left\{\mathbf{s},\frac{1}{\varepsilon}\right\},v,\log\left(\min\left\{\frac{1}{\varepsilon},|\mathcal{C}|\right\}\right)\right\}\lesssim\Lambda_{\mathrm{RE}}(\varepsilon,\delta)\lesssim\min\left\{\mathbf{s},\frac{v}{\varepsilon},\frac{\mathbf{s}\,v}{\log(\mathbf{s})}\right\}\log\left(\frac{1}{\varepsilon}\right).$$

The source's Section 6 compares the two bounds with the passive minimax sample complexity $\mathcal{M}_{\mathrm{RE}}(\varepsilon,\delta)$, which has $\frac{1}{\varepsilon}\left(v+\log\left(\frac{1}{\delta}\right)\right)\lesssim\mathcal{M}_{\mathrm{RE}}\lesssim\frac{1}{\varepsilon}\left(v\log\left(\frac{1}{\max\{\varepsilon,\delta\}}\right)+\log\left(\frac{1}{\delta}\right)\right)$. With a finite star number the label complexity is logarithmic in the passive sample complexity, $\Lambda_{\mathrm{RE}}(\varepsilon,\cdot)=O(\log \mathcal{M}_{\mathrm{RE}}(\varepsilon,\cdot))$ — a nearly-exponential improvement over passive learning in the inverse error, whose complexity has $\tilde\Theta(1/\varepsilon)$ dependence on $\varepsilon$. With an infinite star number the two are of the same order, $\Lambda_{\mathrm{RE}}(\varepsilon,\cdot)=\Theta(\mathcal{M}_{\mathrm{RE}}(\varepsilon,\cdot))$, and the source concludes that a finite star number is necessary and sufficient for the active complexity to be asymptotically smaller than the passive one ([[hanneke2015minimax]], Section 6). The discussion after Theorem 3 states the same two regimes on the inverse error alone: a finite star number gives $O(\log(1/\varepsilon))$ label complexity, an infinite one the $\Omega(1/\varepsilon)$ lower bound, the same dependence as passive learning. Some classes are "easy" in this sense and others "hard": threshold classifiers are easy, interval classifiers hard. The source writes the star number and the VC dimension with the letters `\mathfrak{s}` and `d`; the wiki writes them $\mathbf{s}$ and $v$.

```quote
For the sake of making the theorem statements more concise, we abstract the dependence on logarithmic factors in several of the upper bounds into a simple "${\rm polylog}(x)$" factor, meaning a value $\lesssim{\rm Log}^{k}(x)$, for some $k\in[1,\infty)$ (in fact, all of these results hold with values of $k\leq 4$); [...] The formal proofs of all of these results are included in Appendix B.

#### Theorem 3

For any $\varepsilon\in(0,1/9)$, $\delta\in(0,1/3)$,

$$\max\left\{\min\left\{\mathfrak{s},\frac{1}{\varepsilon}\right\},d,{\rm Log}\left(\min\left\{\frac{1}{\varepsilon},|\mathbb{C}|\right\}\right)\right\}\lesssim\Lambda_{{\rm RE}}(\varepsilon,\delta)\lesssim\min\left\{\mathfrak{s},\frac{d}{\varepsilon},\frac{\mathfrak{s}d}{{\rm Log}(\mathfrak{s})}\right\}{\rm Log}\left(\frac{1}{\varepsilon}\right).$$
```

> The discussion after the comparison of the theorems, Section 5 of [[hanneke2015minimax]]:
>
> "As indicated by Theorem 3, there is a wide spread of label complexities for active learning problems in the realizable case, depending on the structure of the hypothesis class. In particular, when `\mathfrak{s}` < `\infty`, we have $O({\rm Log}(1/\varepsilon))$ label complexity in the realizable case, representing a nearly-exponential improvement over passive learning, which has $\tilde{\Theta}(1/\varepsilon)$ dependence on $\varepsilon$. On the other hand, when `\mathfrak{s}` = `\infty`, we have $\Omega(1/\varepsilon)$ minimax label complexity for active learning, which is the same dependence on $\varepsilon$ as known for passive learning (see Section 6)."

```figure
id: realizable-label-complexity-vs-star-number
title: Upper bound on the minimax label complexity against the target error *ε*, for each star number *s*
about: The upper bound of Theorem 3 of Hanneke and Yang (2015), in the symbols of this statement, drawn against the target error *ε* on a logarithmic axis from 0.001 to 0.1 for a VC dimension v = 2, at the star numbers *s* of the control. The curve is min{*s*, *v*/*ε*, *s**v*/ln *s*} · ln(1/*ε*), with the constant that the theorem leaves open set to 1. The smallest of the three terms is the factor in front of the logarithm. At *s* = 2 and 4 it is *s* on the whole axis. At the larger finite values it is *s**v*/ln *s*, which is below *s* once ln *s* is above *v*, for *ε* below ln *s*/*s*, and *v*/*ε* for *ε* above it: the change lies on the axis at *s* = 64 (*ε* = 0.065) and at *s* = 1024 (*ε* = 0.0068). At *s* = ∞ it is *v*/*ε* on the whole axis, and Section 6 of the source concludes that the active and passive complexities are then of the same order. The size of the class enters only the lower bound of the theorem, which the figure does not draw. The grey line is 1/*ε*, the dependence of passive learning on *ε* up to logarithmic factors: a finite star number improves on it and an infinite one does not. The curves are the theorem's own bound and comparison, not simulations.
x: target error *ε* | 0.001 .. 0.1 | log
y: upper bound on the minimax label complexity | 1 .. 10000 | log
control: s | star number *s* | 2, 4, 8, 16, 64, 1024, 1e99 | 2
let: v = 2
let: star = if(s >= 1e99, 1e99, s)
let: bound = min(star, v/x, star*v/ln(star)) * ln(1/x)
series: the upper bound of the theorem | bound
series: passive learning's 1/*ε* | 1/x | grey
```

> [!notation]
> - $\Lambda_{\mathrm{RE}}(\varepsilon,\delta)$ — the minimax label complexity of the realizable case: the least number of labels that suffices, for the worst target and input distribution, for some active learner to reach excess risk at most $\varepsilon$ with probability at least $1-\delta$. The source writes it `\Lambda_{\rm RE}`.
> - $\mathcal{M}_{\mathrm{RE}}(\varepsilon,\delta)$ — the passive minimax sample complexity of the same problem: the least number of i.i.d. labelled samples with which some passive learner reaches excess risk at most $\varepsilon$ with probability at least $1-\delta$. The source writes it `\mathcal{M}_{\rm RE}`.
> - $\mathbf{s}$ — the star number of the hypothesis class ([[Finite star number]]). The source writes it `\mathfrak{s}`.
> - $v$ — the VC dimension of the hypothesis class. The source writes `d` for it.
> - $|\mathcal{C}|$ — the number of hypotheses in the class when it is finite.
> - $\varepsilon$ — the target excess risk.
> - $\delta$ — the confidence parameter: the guarantee holds with probability at least $1-\delta$.

## Remarks

- The source states the theorem for the class it writes `\mathbb{C}`; the wiki keeps that letter for the class in the statement, because `\mathcal{F}` is the wiki's symbol for the function class the model computes.
- Two standing conditions of the source are not in the statement above: it supposes a class of at least three classifiers, `|\mathbb{C}|\geq 3` (Section 2), and, to focus the analysis on the number of labels, an inexhaustible source of unlabeled samples (the protocol section before Definition 1). The source also notes that the ranges of $\varepsilon$ and $\delta$ in the theorems are required only for the lower bounds — the upper bounds hold for every $\varepsilon>0$ and $\delta\in(0,1]$ (the note under the theorems, "Minutiae").
- The theorem's dependence on $\varepsilon$ separates the two regimes the article describes: finite star number, label complexity logarithmic in the passive sample complexity, $O(\log(1/\varepsilon))$ on the inverse error alone; infinite star number, the same order as passive learning, $\Omega(1/\varepsilon)$ labels. Threshold classifiers on the line have star number $2$ ([[hanneke2015minimax]], Section 4), and the discussion after Theorem 3 lists them among the classes with $O(\log(1/\varepsilon))$ label complexity ([[hanneke2015minimax]], Section 5).
- The proof of the upper bound (the source's Appendix B) has one algorithm for each term of the minimum. The term $\mathbf{s}\log(1/\varepsilon)$ comes from an algorithm that maintains a version space and queries points of its disagreement region. Section 7.3 relates the star number to the distribution-free extended teaching dimension of Hanneke (2007): Theorem 13 states that the two growth functions agree for every pool size, the source's `\mathrm{XTD}(\mathbb{C},m)=\min\{\mathfrak{s},m\}`.
- The same paper's Theorems 4 to 8 give the matching bounds under bounded, Tsybakov, benign and other noise models; the realizable theorem above is the case the article's frame turns on.