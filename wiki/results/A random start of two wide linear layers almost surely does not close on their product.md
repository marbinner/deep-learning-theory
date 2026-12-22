---
type: result
summary: "If the initial weights of a two-layer linear network wider than its input and output have a joint density, then almost surely no single equation in the end-to-end matrix holds for every loss, unless that matrix is one number."
rigor: proved
kind: corollary
provenance: published
source: "[[tao2026when]]"
locator: "Corollary 3.11; proof in Appendix B.11"
assumes: ["[[Deep linear network (definition)]]", "[[Two-layer linear network wider than its input and its output]]", "[[Jointly absolutely continuous law of the two initial factors]]", "[[Loss of a linear network that is a differentiable function of its end-to-end matrix]]", "[[Gradient flow (definition)]]"]
uses: ["[[Intrinsic dynamic property]]", "[[Which starts of two wide linear layers close on their product]]"]
excludes: ["[[Intrinsic dynamic property]]"]
models: ["[[Deep linear network]]"]
independent-of: [data, target]
about: ["[[Closure of training on a small state]]"]
review: draft
---

Take a [[deep linear network (definition)|linear network]] with $L = 2$ and width [[Two-layer linear network wider than its input and its output|$m > \max(c,d)$]], trained by [[gradient flow (definition)|gradient flow]] on a loss of its [[Loss of a linear network that is a differentiable function of its end-to-end matrix|end-to-end matrix]] $Z$, from weights whose [[Jointly absolutely continuous law of the two initial factors|law has a joint density]]. If $(c,d) \ne (1,1)$, the start has the [[intrinsic dynamic property]] with respect to $Z$ with probability zero. If $c = d = 1$, it has the property with probability one.

```quote
Let $r>\max(n,m)$. For any jointly absolutely continuous initialization law on the full factor space, properties (O) and (I) have probability zero if $(n,m)\neq(1,1)$. For the scalar pair they have probability one. No independence of the factor entries is required.
```

## Proof

Appendix B.11 of the source. With probability one $\Gamma_0$ has the rank $\min(m, c+d)$. This is above $\max(c,d)$, which rules out the first family of [[Which starts of two wide linear layers close on their product]], and below $c+d$ no other start closes. At rank $c+d$, the second family forces $J\Gamma_0$ to have a repeated eigenvalue as soon as $c$ or $d$ is above one. A repeated eigenvalue makes the discriminant of the characteristic polynomial zero. The discriminant is a polynomial in the weights that is not zero everywhere, so its zeros have volume zero.

## Remarks

- The probability is zero at every finite width. The corollary does not measure how large the error of the best equation in $Z$ is. For independent entries and a width that grows with $c$ and $d$ fixed, the neuron covariance divided by its scale tends to the identity, which is in the second family; the corollary gives no rate for this and the author makes no claim of it.
- It is a statement about all twice continuously differentiable losses at once. It does not show that $Z$ fails to close for a single given loss.
- The source is a preprint by one author, who states that the arguments were developed with AI assistance and that no human expert has checked them.
