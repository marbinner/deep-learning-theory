---
type: definition
kind: object
family: activation
aliases: [LReLU, Leaky rectified linear unit, LeakyReLU]
summary: "The leaky rectified linear unit, introduced by Maas, Hannun and Ng, a rectifier with a small slope of 0.01 below zero — the default value of the source — so that the gradient does not vanish there."
axis: architecture
source: "[[mastromichalakis2020alrelu]]"
locator: "Section 1; Section 2.2, equation 3"
formula: "\\max(x, 0.01\\,x)"
smooth: no
monotone: yes
bounded: no
positively-homogeneous: yes
polynomial: no
gated: no
variant-of: "[[ReLU]]"
review: draft
---

**The leaky rectified linear unit** (leaky ReLU) is the activation

$$\varphi(x) = \max\{x, 0.01\,x\},$$

the rectifier $\max\{x, 0\}$ with the slope below zero changed from $0$ to the constant $0.01$, which the source gives as its default value. Above zero it is the identity; below zero it is a straight line of slope $0.01$, so the unit has a small non-zero gradient when it is not active.

```quote
Furthermore, Leaky ReLU (LReLU) introduced (Maas et al. 2013) by providing a small negative gradient for negative inputs into a ReLU function, instead of being 0. A constant variable 𝛼 , with a default value of 0.01, was used to compute the output for negative inputs.
```

## Remarks

- The source attributes the unit to Maas, Hannun and Ng (2013) and gives $0.01$ as the default value of the slope below zero.
- The unit is one of the variations of the rectifier that the source lists as the alternatives to ReLU, and the source reports that in several studies the leaky ReLU performs the same as or worse than ReLU.
- The function is not differentiable at zero, since its slope there is $0.01$ from below and $1$ from above; unlike the rectifier it is unbounded below as well as above, and it is positively homogeneous of degree one.