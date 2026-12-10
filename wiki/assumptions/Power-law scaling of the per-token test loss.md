---
type: assumption
summary: The per-token test loss of a model family falls as a power law in the number of parameters.
axis: regime
source: "[[schaeffer2023emergent]]"
locator: "Section 2"
review: draft
---

Let a model family with $p$ parameters have a per-token test loss $R$ that falls as a [[Power-law scaling of the test loss|power law]] in $p$,

$$R(p) = c\,p^{-\alpha},$$

for constants $c > 0$ and $\alpha > 0$, over the range of model sizes considered.

```quote
To expound, suppose that within a model family, the test loss falls smoothly, continuously and predictably with the number of model parameters. [...] For concreteness, suppose we have a model family of different numbers of parameters $N>0$ and assume that each model’s per-token cross entropy falls as a power law with the number of parameters $N$ for constants $c>0,\alpha<0$ (Fig. 2A): $$\mathcal{L}_{CE}(N)=\Big(\frac{N}{c}\Big)^{\alpha}$$
```

## Remarks

- The source writes the exponent as negative, and the number of parameters as `N`; the note writes the same fall with a positive exponent, as [[Power-law scaling of the test loss]] does.
- The source says that it does not require this particular functional form and uses it for illustration (Section 2); the assumption is the case that the source writes down, and the result under it is correspondingly conditional.
- The assumption is about the shape of the per-token loss across model sizes, not about which size is large. It is placed on the regime because it constrains the scaling behaviour that the regime describes.
