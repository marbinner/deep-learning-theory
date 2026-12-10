---
type: result
summary: In the Bernoulli model with class bias at least of order the inverse fourth root of the dimension, thresholding each coordinate first makes a classifier learned from one sample robust for every radius below one.
rigor: proved
kind: theorem
provenance: published
source: "[[schmidt2018adversarially]]"
locator: "2.2"
assumes: ["[[Bernoulli model of robust classification]]", "[[Thresholded class-weighted mean classifier]]", "[[Linear predictor]]"]
uses: ["[[Robust classification error]]"]
independent-of: [initialization, objective, regime]
excludes: ["[[Sample complexity gap of robust classification]]"]
quantity: ["[[Robust classification error]]"]
review: draft
---

Let $(x, y)$ be drawn from the [[Bernoulli model of robust classification]] with class bias $\tau$ at least of order $d^{-1/4}$, and let $f$ be the [[Thresholded class-weighted mean classifier|thresholded class-weighted mean classifier]] fitted to that single sample. Then with high probability $f$ has [[Robust classification error|robust classification error]] at most 1% against $\ell_\infty$ perturbations of every radius below one.

```quote
Let $(x,y)$ be drawn from a $(\theta^{\star},\tau)$-Bernoulli model with $\tau\,\geq\,c\cdot d^{-\nicefrac{{1}}{{4}}}$ where $c$ is a universal constant.
Let $\widehat{w}\in\mathbb{R}^{d}$ be the vector $\widehat{w}=yx$.
Then with high probability, the classifier $f_{\widehat{w}}\circ T$ has $\ell_{\infty}^{\varepsilon}$-robust classification error at most 1% for any $\varepsilon<1$.
```

## Proof

In the source, Section 2.2. For a radius below one the thresholding map sends every point of the perturbation ball around an input in $\{\pm 1\}^d$ back to the input itself, so the robust error of the thresholded classifier equals the standard error of the classifier it applies. That classifier is the class-weighted mean read off from one sample, and its standard error is at most 1% with high probability when the class bias is at least of order $d^{-1/4}$, by the concentration of bounded random variables.

## Remarks

- The same model with a linear classifier and no thresholding needs a number of samples of order $\varepsilon^2 d/\log d$ for robustness (Theorem 9 of the source), and the source notes that the two models have comparable sample complexity for standard classification. The thresholding therefore removes the cost in samples that the model would otherwise have, and the difference between the two is a property of the data distribution, not of the learning algorithm.
- The result excludes the [[Sample complexity gap of robust classification]] in this model, in the sense that one sample suffices for both accuracies: the source's point is that two distributions with the same standard sample complexity can differ in their robust one.
- The source numbers this statement Theorem 10.
- The thresholding is not learned: it is a fixed map, and the source reports that the same kind of layer also helps on MNIST, whose images lie near vertices of a hypercube, and not on CIFAR-10.
