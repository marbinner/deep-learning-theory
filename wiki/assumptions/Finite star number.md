---
type: assumption
summary: A finite star number bounds how many points can be separated one at a time by classifiers of the hypothesis class around a common centre classifier.
axis: data
source: "[[hanneke2015minimax]]"
locator: "Definition 2"
review: draft
---

The **star number** of a [[Hypothesis class|hypothesis class]] is the largest number of points that can be separated one at a time by classifiers of the class around a common centre classifier: points $x_1,\ldots,x_{\mathbf{s}}$ and classifiers of the class such that one of them, the centre, disagrees with each of the others on those points only at its own point. A class whose star number $\mathbf{s}$ is finite has such a bound for every input distribution; classes with an infinite star number exist even in one dimension (interval classifiers), while the class of threshold classifiers on the line has $\mathbf{s}=2$ ([[hanneke2015minimax]], Section 4).

```quote
Define the star number $\mathfrak{s}$ as the largest integer $s$
such that there exist $x_{1},\ldots,x_{s}\in\mathcal{X}$ and $h_{0},h_{1},\ldots,h_{s}\in\mathbb{C}$
with the property that $\forall i\in\{1,\ldots,s\}$, ${\rm DIS}(\{h_{0},h_{i}\})\cap\{x_{1},\ldots,x_{s}\}=\{x_{i}\}$;
if no such largest integer exists, define $\mathfrak{s}=\infty$.
```

> [!notation]
> - $\mathbf{s}$ — the star number of the hypothesis class: the largest number of points that can be separated one at a time by classifiers of the class around a common centre classifier, infinite when no such bound exists. The source writes it `\mathfrak{s}`.
> - $\mathrm{dis}(A)$ — the set of inputs on which the classifiers of $A$ disagree with each other, as in [[Bounded disagreement coefficient]].

## Remarks

- The source defines the star number in Definition 2, and the wiki keeps the definition as the source has it, writing the number $\mathbf{s}$ because `\mathfrak{s}` is not a wiki spelling and the letter is otherwise unused.
- The star number is the distribution-free counterpart of the [[Bounded disagreement coefficient]]: the source proves the disagreement coefficient at every error $\varepsilon\in(0,1]$ equals $\mathbf{s}\land\frac{1}{\varepsilon}$ and at $0$ equals $\mathbf{s}$ (Theorem 10, Section 7.1), so the coefficient at every error is at most the star number, and the minimax label complexity of the realizable case is logarithmic in the inverse error exactly when the star number is finite ([[hanneke2015minimax]], Theorem 3 and the discussion after it).
- Any set shatterable by the class is a star set for it, so the star number is at least the VC dimension and can exceed it without bound ([[hanneke2015minimax]], the remark after Definition 2).