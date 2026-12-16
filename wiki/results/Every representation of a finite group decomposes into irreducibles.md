---
type: result
kind: theorem
summary: Every representation of a finite group is a direct sum of irreducible representations, and for a finite group the summands are unique up to permutation and isomorphism.
rigor: proved
provenance: published
source: "[[gibson2025equivariant]]"
locator: "Section 2A"
about: ["[[Group representation theory]]"]
uses: ["[[Group representation]]", "[[Irreducible representation]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
models: []
architectures: []
review: draft
---

Let $G$ be a finite group and let $\rho: G \to \mathbf{GL}(V)$ be a [[Group representation|representation]] of $G$ on a finite-dimensional real vector space $V$. Then $V$ is a direct sum of [[Irreducible representation|irreducible]] subrepresentations,
$$V = V_1 \oplus V_2 \oplus \cdots \oplus V_k,$$
with each $V_i$ carrying an irreducible subrepresentation of $\rho$, and the summands that appear are unique up to permutation and isomorphism: any two decompositions of $V$ into irreducibles have the same summands, up to reordering and up to equivalence of the representations.

```quote
A $G$-representation $V$ is simple if the only $G$-subrepresentations
of $V$ are $0$ and $V$ itself. These are the elements or
primes of the theory. Indeed, by the Jordan–Hölder theorem and Maschke’s theorem:
every $G$-representation is
isomorphic to a direct sum of simple
$G$-representations, and the summands that appear are unique up to permutation and isomorphism.
```

## Proof

The source states the result as a consequence of the Jordan–Hölder theorem and Maschke's theorem, and gives no proof of either (Section 2A). Maschke's theorem is the statement that every invariant subspace of a representation of a finite group has an invariant complement; the averaging argument below is the writer's own proof of it, not one the source gives. Given an invariant subspace of $V$, the average of any inner product over the finite group is an inner product for which the subspace and its orthogonal complement are both invariant, so the space splits as their direct sum as a direct sum of representations. Iterating splits $V$ into irreducibles; Jordan–Hölder gives the uniqueness of the summands.

> [!notation]
> - $G$ — the group whose action on the vector space the representation describes.
> - $\rho$ — the representation: it sends each group element to an invertible linear map of $V$.
> - $V$ — the vector space the group acts on: a space over a field, real or complex; finite-dimensional in the case the source's footnote names.
> - $\mathbf{GL}(V)$ — the group of invertible linear maps of $V$, as in [[Group representation]].

## Remarks

- The source writes the group as `G`, its representation as `\phi`, its vector space as `V` and its invariant subspace as `W`, and calls an irreducible representation a simple representation; it states the setting as finite groups on finite-dimensional real vector spaces (Notation 2A.1). This note writes the representation $\rho$, as [[Group representation]] does, and no symbol for the invariant subspace, because the wiki reserves $W$ for the weight matrix.
- [[esteves2020theoretical]] states the finite-group decomposition in one sentence, without the uniqueness clause and without a finite-dimensional restriction, as a remark after its Definition 5, and states the compact counterpart: every finite-dimensional unitary representation of a compact group is a direct sum of unitary irreducible representations.
- For a compact group every finite-dimensional unitary representation is a direct sum of unitary irreducibles ([[esteves2020theoretical]], its remark after Definition 5); the proof of the converse of [[A network is equivariant if and only if its linear layers are group convolutions]] works with isotypic decompositions: Schur's Lemma I carries each isotypic component to the corresponding one (Lemma 6), and each Fourier component is then fixed to right multiplication by a fixed matrix (Lemma 10, whose proof applies Schur's Lemma II through Lemma 9), in Appendix E of [[kondor2018generalization]].
- The statement is a theorem about representations and holds whatever the rest of a setup is: it names no model system and no architecture, and it is the fact that the decomposition of an equivariant layer into irreducibles rests on.
- The summands are unique up to isomorphism, not equal: the same representation can decompose in different bases into different copies of the same irreducibles, and the multiplicities are what the decomposition fixes.