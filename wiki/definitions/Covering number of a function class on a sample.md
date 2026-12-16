---
type: definition
kind: quantity
summary: The smallest number of functions in a class that approximate every function of the class within a given error on every point of a finite sample.
source: "[[edelman2022inductive]]"
locator: "Definition 2.1"
review: draft
---

Let $\mathcal{F}$ be a class of functions from a set $\mathcal{Z}$ to a normed space, let $z_1,\dots,z_n$ be $n$ points of $\mathcal{Z}$, and let $\varepsilon>0$. A finite set $\mathcal{C}\subset\mathcal{F}$ is an **$\varepsilon$-cover** of $\mathcal{F}$ on the sample $z_1,\dots,z_n$ if for every $f\in\mathcal{F}$ there is $\hat f\in\mathcal{C}$ with

$$\max_{i\in[n]}\lVert f(z_i)-\hat f(z_i)\rVert\le\varepsilon.$$

The **covering number** $\mathcal{N}_\infty(\mathcal{F};\varepsilon;z_1,\dots,z_n;\lVert\cdot\rVert)$ is the smallest cardinality of such a cover. Its **log covering number** is the natural logarithm $\log\mathcal{N}_\infty$ of it.

```quote
For a given class of vector-valued functions $\mathcal{F}$, the covering number
$\mathcal{N}_{\infty}(\mathcal{F};\varepsilon;\{z^{(i)}\}_{i=1}^{m};\|\cdot\|)$
is the smallest size of a collection (a cover) $\mathcal{C}\subset\mathcal{F}$ such that $\forall f\in\mathcal{F},\exists\widehat{f}\in\mathcal{C}$ satisfying
$$\max_{i}\|f(z^{(i)})-\widehat{f}(z^{(i)})\|\leq\varepsilon.$$
```

> [!notation]
> - $\mathcal{Z}$ — the set of points on which the functions of the class are evaluated.
> - $z_i$ — the $i$-th point of a sample on which the class is covered.
> - $\varepsilon$ — the radius of the cover: the largest error allowed on the sample.
> - $\mathcal{C}$ — a cover: a finite set of functions of the class.
> - $\mathcal{N}_\infty(\mathcal{F};\varepsilon;z_1,\dots,z_n;\lVert\cdot\rVert)$ — the covering number of the class $\mathcal{F}$ on the sample $z_1,\dots,z_n$ at radius $\varepsilon$, in the norm $\lVert\cdot\rVert$.
> - $\hat f$ — a function of the cover approximating $f$.

## Remarks

- The source writes the sample as $\{z^{(i)}\}_{i=1}^{m}$ and the cardinality of the cover as a set of functions $\mathcal{C}\subset\mathcal{F}$; this note writes $n$ sample points $z_1,\dots,z_n$ and counts the functions of the cover. The source also defines the supremum of the covering number over all $m$-tuples of inputs; the results on this page use the covering number on a fixed sample.
- At $\varepsilon$ larger than the diameter of the image of the sample the covering number is $1$. The norm is the one written after the last semicolon; for vector-valued functions it is the norm of the output, and for scalar-valued functions it is omitted.
- The covering number is the metric-entropy quantity of [[Covering numbers and metric entropy]]; its logarithm is the log covering number that the capacity bounds control.
