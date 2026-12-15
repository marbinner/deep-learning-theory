---
type: result
summary: The gradient attribution gives zero to the only input feature of a one-variable rectified linear network whose value changes the prediction, so gradients do not satisfy sensitivity.
rigor: proved
kind: proposition
provenance: published
source: "[[sundararajan2017axiomatic]]"
locator: "Section 2.1"
independent-of: [data, target, initialization, objective, algorithm, regime]
excludes: ["[[Sensitivity of an attribution method]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let $f(x)=1-\max(1-x,0)$ be a one-variable network with a rectified linear unit, $x=2$ the input and $x'=0$ the baseline. Then $f(x)-f(x')=1$, but $\mathrm{d}f/\mathrm{d}x=0$ at $x=2$, so the gradient [[Attribution of a prediction|attribution]] $a_1=\mathrm{d}f/\mathrm{d}x$ gives the only input feature a zero contribution. Gradient attribution does not satisfy [[Sensitivity of an attribution method|sensitivity]].

```quote
Gradients violate Sensitivity(a): For a concrete example, consider a one variable, one ReLU network, $f(x)=1-\mathsf{ReLU}(1-x)$. Suppose the baseline is $x=0$ and the input is $x=2$. The function changes from $0$ to $1$, but because $f$ becomes flat at $x=1$, the gradient method gives attribution of $0$ to $x$. Intuitively, gradients break Sensitivity because the prediction function may flatten at the input and thus have zero gradient despite the function value at the input being different from that at the baseline. This phenomenon has been reported in previous work (Shrikumar et al., 2016).
```

```figure
id: gradients-violate-sensitivity
title: The one-ReLU network *f*(*x*) = 1 − max(1 − *x*, 0) and its gradient attribution *a*₁ against the input *x*
about: The one-variable, one-ReLU example of Section 2.1 of Sundararajan, Taly and Yan, Axiomatic Attribution for Deep Networks (2017): the function f(x) = 1 − max(1 − x, 0) rises linearly from 0 to 1 and is flat above x = 1, and its gradient attribution a_1 = df/dx equals 1 below x = 1 and 0 above it. Both are drawn for x from 0 to 4; the baseline is x' = 0 and the input is x = 2, where the function equals 1 and the gradient attribution equals 0.
x: input *x* | 0 .. 4
y: function *f*(*x*) and gradient attribution *a*₁ | 0 .. 1.1
series: network *f*(*x*) | 1 - max(1 - x, 0)
series: gradient attribution *a*₁ | if(x < 1, 1, if(x > 1, 0, nan))
rule: x = 1 | flat begins
```

## Proof

The source states it with the example: the function is flat above $x=1$, so its derivative at the input is zero although the value at the input differs from the value at the baseline.

## Remarks

- The counterexample needs one input dimension and one rectified linear unit. It shows that gradients can fail sensitivity, not that they do at every input.
- The same failure appears in the source's two-variable example for deconvolution and guided backpropagation, which zero the attribution of a feature whose back-propagated signal is negative.
