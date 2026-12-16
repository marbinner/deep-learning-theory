---
type: result
kind: lemma
summary: A linear map between two irreducible representations that commutes with the group action is either zero or an isomorphism, and over the complex numbers a map from a representation to itself is a multiple of the identity.
rigor: proved
provenance: published
source: "[[esteves2020theoretical]]"
locator: "Theorem 1"
about: ["[[Group representation theory]]"]
uses: ["[[Group representation]]", "[[Irreducible representation]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
models: []
architectures: []
review: draft
---

Let $\rho_1: G \to \mathbf{GL}(V_1)$ and $\rho_2: G \to \mathbf{GL}(V_2)$ be [[Irreducible representation|irreducible]] [[Group representation|representations]] of the group $G$ over the field the source works over (complex from Theorem 1 on, [[esteves2020theoretical]], lines 354–355). A linear map between the two representations is a **$G$-map**, or an equivariant map, when applying it after the action of a group element is the same as applying the action of that element after the map. Then every $G$-map between the two representations is either the zero map or an isomorphism. In particular, when $V_1 = V_2$ and $\rho_1 = \rho_2$ are complex representations, every $G$-map from the representation to itself is a multiple of the identity map.

```quote
Let $\rho_{1}\colon G\to\mathbf{GL}(V_{1})$ and $\rho_{2}\colon G\to\mathbf{GL}(V_{2})$ be irreducible representations of $G$,
and $f\colon V_{1}\to V_{2}$ a G-map between them.
Then $f$ is either zero or an isomorphism.
If $V_{1}=V_{2}$ and $\rho_{1}=\rho_{2}$ are complex representations, then $f$ is a multiple of the identity map, $f=\lambda\text{id}$.
```

> [!notation]
> - $G$ — the group whose action on the vector space the representation describes.
> - $g$ — an element of the group $G$.
> - $V_1$ — the vector space of the first representation: a space over the field the source works over (complex from Theorem 1 on).
> - $V_2$ — the vector space of the second representation, on the same footing.
> - $\rho_1$ — the first representation: it sends each group element to an invertible linear map of $V_1$.
> - $\rho_2$ — the second representation, on the same footing.
> - $\mathbf{GL}(V)$ — the group of invertible linear maps of the vector space $V$, as in [[Group representation]]: $\mathbf{GL}(V_1)$ and $\mathbf{GL}(V_2)$ are these groups for the two spaces.
> - $\mathbb{C}$ — the complex numbers.
> - $\mathbb{H}$ — the quaternions: the endomorphism algebra of a simple real representation, one of these three, by [[gibson2025equivariant]].

## Proof

The source states the lemma without a proof (Theorem 1). The argument is the standard one: the kernel of a $G$-map is a subrepresentation of $V_1$, because the action commutes with the map and so carries vectors the map kills to vectors it kills, and by irreducibility it is $0$ or all of $V_1$; the image is a subrepresentation of $V_2$, so it is $0$ or all of $V_2$, and a nonzero $G$-map is therefore an isomorphism. For the last part, an eigenvalue of the map over the complex numbers gives its eigenspace, a subrepresentation of $V_1$, which is therefore all of $V_1$: the map is the eigenvalue times the identity map.

## Remarks

- The source writes the representations as `\rho_{1}` and `\rho_{2}`, their spaces as `V_{1}` and `V_{2}`, the map as `f` and the scalar as `\lambda`; it calls the commuting map a G-map, and says that a G-map is sometimes called a G-linear, G-equivariant, or intertwining map (Definition 6). It assumes complex representations from Theorem 1 on, and states the first part for any field. This note leaves the map unnamed, because the wiki's notation reserves the symbol `f` for the output of the model.
- [[gibson2025equivariant]] states the same lemma over the reals, in the form that all equivariant linear maps between two simple real representations are either invertible or zero (Section 2A); the same paper recalls that over the reals the endomorphism algebra of a simple real representation is either $\mathbb{R}$, $\mathbb{C}$ or $\mathbb{H}$, so a real map from a representation to itself need not be a multiple of the identity. The recall sits in the proof of Lemma 2J.1 in Section 2J (lines 2910–2912), the lemma used in the proof of Theorem 2H.3; Section 2A states the linear form of the lemma only.
- The lemma is what restricts an equivariant linear layer block by block: the proof of the converse in [[A network is equivariant if and only if its linear layers are group convolutions]] works with isotypic decompositions, Schur's Lemma I carries each isotypic component to the corresponding one (Lemma 6), and each Fourier component is then fixed to right multiplication by a fixed matrix (Lemma 10, whose proof applies Schur's Lemma II through Lemma 9), in the two forms of its Appendix E (the lemma that an equivariant map between irreducibles makes them equivalent unless it is zero, and the lemma that a map commuting with an irreducible is a multiple of the identity), which is why an equivariant layer is a group convolution with one filter.
- The statement is a theorem about representations and holds whatever the rest of a setup is: it names no model system and no architecture.