---
type: definition
kind: object
aliases: [Adversarial example, Adversarial input]
summary: An input with a small perturbation added, chosen to make the classifier misclassify it, within a norm ball around the original input.
axis: data
source: "[[szegedy2014intriguing]]"
locator: "Section 4.1"
review: draft
---

Let $f$ be a classifier on inputs $x \in \mathbb{R}^d$ with labels in a finite set, and let $\mathcal{S}$ be a set of allowed perturbations around $x$. An **adversarial perturbation** of $x$ is a perturbation $\delta \in \mathcal{S}$ chosen so that $f$ misclassifies $x + \delta$ with high confidence while $x + \delta$ stays close to $x$ in the norm that measures $\mathcal{S}$: the $\ell_\infty$ ball $\{\delta : \lVert \delta \rVert_\infty \le \varepsilon\}$ and the Euclidean ball $\{\delta : \lVert \delta \rVert \le \varepsilon\}$ are the two the sources use. The perturbed input $x + \delta$ is the **adversarial example**. Szegedy et al. fix the closest one by asking, for a target label $l$, for the minimizer of $\lVert r \rVert$ subject to $f(x + r) = l$ and $x + r$ in the range of the pixel values, and denote one such minimizer $D(x, l)$; the exact problem is hard, so they approximate it with box-constrained L-BFGS on the penalty objective $c \lVert r \rVert + \mathrm{loss}_f(x + r, l)$ with a line search on $c > 0$.

> [!notation]
> - $\delta$ — the perturbation added to the input $x$ to make the adversarial example.
> - $\varepsilon$ — the radius of the perturbation set $\mathcal{S}$: the maximum change allowed to the input.
> - $\mathcal{S}$ — the set of allowed perturbations around an input: the norm ball of radius $\varepsilon$ around $x$ that the adversary may move the input in, written $x + \mathcal{S}$ for the ball itself.
> - $D$ — the minimum-distortion function of Szegedy et al.: the image closest to $x$ that the classifier labels the target, one arbitrarily chosen minimizer of it.
> - $r$ — the displacement from the input $x$ to the target image $x + r$ that the minimum-distortion problem searches over.
> - $c$ — the weight the penalty objective puts on the size of the displacement, found by a line search.
> - $\mathrm{loss}_f$ — the loss of the classifier $f$ at an input and a label, the cost the adversarial example is built to raise.

```quote
We denote by $f:\mathbb{R}^{m}\longrightarrow\{1\dots k\}$ a classifier mapping image pixel value vectors to a discrete label set. [...] For a given $x\in\mathbb{R}^{m}$ image and target label $l\in\{1\dots k\}$, we aim to solve the following box-constrained optimization problem: [...] $f(x+r)=l$ [...] $x+r\in[0,1]^{m}$ [...] Informally, $x+r$ is the closest image to $x$ classified as $l$ by $f$. [...] In general, the exact computation of $D(x,l)$ is a hard problem, so we approximate it by using a box-constrained L-BFGS.
```

## Remarks

- The source writes the input dimension as `m` and the labels as `l`; this page writes $d$ for the dimension, and the target label $l$ appears only where the definition asks for the closest image of another class. The source's pixel range is $[0, 1]^m$; the perturbation set here is the norm ball, which is what [[madry2019towards]] makes precise.
- The adversarial example is defined against one classifier. Whether the perturbation $\delta$ fools other classifiers is a separate question, which [[Adversarial examples transfer across models and training sets|transfer]] answers by experiment.
- [[Fast gradient sign method]] and [[Adversarial training]] are the two procedures the later sources build on this definition.
