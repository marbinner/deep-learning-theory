---
type: result
summary: For a function differentiable almost everywhere with integrable partial derivatives, the integrated gradients along the straight line from a baseline add up to the difference between the prediction at the input and at the baseline.
rigor: proved
kind: proposition
provenance: published
source: "[[sundararajan2017axiomatic]]"
locator: "Proposition 1"
independent-of: [data, target, initialization, objective, algorithm, regime]
shows: ["[[Completeness of an attribution method]]"]
uses: ["[[Integrated gradients (definition)]]", "[[Attribution of a prediction]]"]
architectures: ["[[Multilayer perceptron]]", "[[Convolutional networks]]"]
review: draft
---

Let $f:\mathbb{R}^d\to\mathbb{R}$ be differentiable almost everywhere, with the partial derivative along each input dimension integrable in Lebesgue's sense. Then the [[Integrated gradients (definition)|integrated gradients]] $a_i$ of $f$ at $x$ relative to $x'$ satisfy

$$\sum_{i=1}^{d} a_i = f(x)-f(x'),$$

so the method is [[Completeness of an attribution method|complete]].

```quote
If $F:\mathsf{R}^{n}\rightarrow\mathsf{R}$ is differentiable almost everywhere [...] Deep networks built out of Sigmoids, ReLUs, and pooling operators satisfy this condition. then

$$\Sigma_{i=1}^{n}\mathsf{IntegratedGrads}_{i}(x)=F(x)-F(x^{\prime})$$
```

## Proof

The source proves it by instantiating the fundamental theorem of calculus for path integrals: the sum of the entries of the integrated gradient is the integral of the derivative of $f$ along the line, which is the difference of $f$ at its two ends.

## Remarks

- The result is about one input and one baseline. It says that the attribution accounts for the whole change from the baseline to the input, and not that the split between the features is the one a reader would choose.
- The source notes that completeness implies [[Sensitivity of an attribution method|sensitivity]], because when the input and the baseline differ in one feature the sum has that feature's attribution as its only term.
- The source's definition of an attribution is for a function into $[0,1]$; Proposition 1 is stated for a real-valued function, and this note follows the proposition.
