---
type: assumption
summary: The activation of the network is bounded, so that the variance recursion of the signal has a fixed point at every weight and bias variance.
axis: architecture
source: "[[schoenholz2017deep]]"
locator: "Section 2, after Eq. (3); Section 6"
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

The activation $\varphi$ of the network is a bounded function of one real variable.

```quote
For any choice of $\sigma_{w}^{2}$ and $\sigma_{b}^{2}$ with bounded $\phi$, eq. 3 has a fixed point at $q^{*}=\lim_{l\to\infty}q_{aa}^{l}$. [...] the framework developed here does not apply to unbounded activations, such as rectified linear units, where it can be shown that there are phases in which eq. 3 does not have a fixed point.
```

## Remarks

- The condition is what makes the mean-field recursions have a fixed point; it is not a statement about smoothness or monotonicity. The hyperbolic tangent satisfies it, and the rectifier does not.
- [[Bounded measurable sigmoidal activation]] is a stronger condition: it also fixes the two limits and requires measurability.
- The source's symbol for the activation is `\phi`; this note writes $\varphi$, the wiki's symbol.
