---
type: assumption
summary: The number of training examples is large, so that averages of the kernel's bilinear form over directions are approximated by its trace divided by the number of examples.
axis: regime
source: "[[shan2021theory]]"
locator: "Section 6 and Appendix D.2"
review: draft
---

The number $n$ of training examples is large. The source uses the large-$n$ approximation twice: the average of a bilinear form of the kernel over unit directions is approximately its trace divided by $n$ (Section 6), and the growth of the readout block in the label direction exceeds that average for large $n$ (Appendix D.2, Eq. (82)).

```quote
Kernel alignment would manifest as $B(\bm{y}/|\bm{y}|)$ growing faster than $\left<B({\bm{z}})\right>_{\bm{z}\sim\text{Unif}(S^{P-1})}\sim\frac{1}{P}\text{Tr}(\bm{K})$, where the average is over all unit vectors with a uniform measure for large $P$.

[...]

Hence, for $\bm{y}^{T}\bm{f}>0$ and large $P$, we have

$$\frac{d\alpha}{dt}\left(\bm{y}/\sqrt{P}\right)\gg\left\langle\frac{d\alpha}{dt}\left(\bm{z}\right)\right\rangle_{\bm{z}}.$$
```

## Remarks

- The source writes `P` for the number of training examples; this note writes $n$.
- The condition is an asymptotic approximation, not a bound: the source does not say how large $n$ has to be. The same approximation appears at the start of Section 6, where the average over unit directions is written as `Tr(K)/P` for large `P`.
- This is not [[Sufficiently many training examples]], which is a finite bound that another result states; here the source only takes $n$ to be large.
