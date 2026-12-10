---
type: result
kind: proposition
summary: A group convolution of a signal with a filter, which matches the signal against a transformed filter at every group element, commutes with the action of the group.
rigor: proved
provenance: published
source: "[[bronstein2021geometric]]"
locator: "Section 4.3, Eq. (14)"
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Equivariant networks]]"]
about: ["[[Geometric deep learning]]"]
review: draft
---

Let $G$ be a locally compact group acting transitively on a domain (a homogeneous space), with a left-invariant measure, and let $\Pi$ be the representation of $G$ on signals, $(\Pi(g)x)(z) = x(g^{-1}z)$ at a point $z$ of the domain. For a signal $x$ and a filter $\omega$ on the domain, the group convolution is the function on $G$
$$(x \star \omega)(g) = \langle x, \Pi(g)\omega \rangle = \int x(z)\,\omega(g^{-1}z)\,\mathrm{d}z .$$
Then for every $a \in G$,
$$(\Pi(a)x) \star \omega = \Pi(a)(x \star \omega),$$
so the group convolution is $G$-equivariant: transforming the signal transforms its convolution with the filter by the same group element.

```quote
Just like how the traditional Euclidean convolution is shift-equivariant,
the more general group convolution is ${\mathfrak{G}}$-equivariant.
The key observation is that matching the signal $x$ with a ${\mathfrak{g}}$-transformed filter $\rho({\mathfrak{g}})\theta$ is the same as matching the inverse transformed signal $\rho({\mathfrak{g}}^{-1})x$ with the untransformed filter $\theta$.
Mathematically, this can be expressed as $\langle x,\rho({\mathfrak{g}})\theta\rangle=\langle\rho({\mathfrak{g}}^{-1})x,\theta\rangle$.
With this insight, ${\mathfrak{G}}$-equivariance of the group convolution (14) follows immediately from its definition and the defining property $\rho({\mathfrak{h}}^{-1})\rho({\mathfrak{g}})=\rho({\mathfrak{h}}^{-1}{\mathfrak{g}})$ of group representations,
$$(\rho({\mathfrak{h}})x\star\theta)({\mathfrak{g}})=\langle\rho({\mathfrak{h}})x,\rho({\mathfrak{g}})\theta\rangle=\langle x,\rho({\mathfrak{h}}^{-1}{\mathfrak{g}})\theta\rangle=\rho({\mathfrak{h}})(x\star\theta)({\mathfrak{g}}).$$
```

> [!notation]
> - $G$ — the group whose action is respected.
> - $g$ — an element of the group $G$.
> - $a$ — an element of the group $G$.
> - $\Pi$ — the representation of $G$ on signals: $(\Pi(g)x)(z) = x(g^{-1}z)$.
> - $\omega$ — a filter: a function on the domain with as many channels as the signal.
> - $z$ — a point of the index set of a layer, at which a feature map is evaluated.

## Proof

The identity is the computation after Eq. (14) of [[bronstein2021geometric]]. By the definition of the group convolution and the fact that the representation preserves the inner product,
$$(\Pi(a)x \star \omega)(g) = \langle \Pi(a)x, \Pi(g)\omega \rangle = \langle x, \Pi(a^{-1})\Pi(g)\omega \rangle = \langle x, \Pi(a^{-1}g)\omega \rangle = (x \star \omega)(a^{-1}g) = \bigl(\Pi(a)(x \star \omega)\bigr)(g),$$
where the second equality uses that $\Pi(a)$ preserves the inner product and the last is the definition of the action on functions on $G$.

## Remarks

- The source writes the group as `\mathfrak{G}`, its group elements as `\mathfrak{g}` and `\mathfrak{h}`, its signal as `x`, its filter as `\theta`, its representation as `\rho` and a point of the domain as `u`; the representation is written $\Pi$ here, the filter $\omega$ and the point $z$, to keep `\rho` for a representation on a finite-dimensional space, `\psi` for a filter on the plane and `u` for a group element.
- The source calls the operation a convolution, and says in a footnote that it is what deep learning calls a convolution, namely a cross-correlation: the difference is whether the filter is reflected, and the filter is learnable (Section 4.3).
- The result is about one layer. It does not say that a network of such layers is equivariant at every layer unless each layer's index set carries the corresponding action, which is what [[A network is equivariant if and only if its linear layers are group convolutions]] states for a compact group.
- Local compactness is needed for the invariant measure that the integral uses; for a finite group the integral is a finite sum.
