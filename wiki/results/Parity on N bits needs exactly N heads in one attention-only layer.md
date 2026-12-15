---
type: result
summary: "In the one-layer attention-only model of [[viswanathan2026formally]] with additive positional embeddings, the parity of N bits has head complexity exactly N: N heads compute it and no fewer do."
rigor: proved
kind: theorem
provenance: published
source: "[[viswanathan2026formally]]"
locator: "Theorem 5"
assumes: ["[[One-layer attention-only model with additive positional embeddings]]"]
independent-of: [data, initialization, objective, algorithm]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Expressivity of transformers]]"]
review: draft
---

Under [[One-layer attention-only model with additive positional embeddings|the one-layer attention-only model with additive positional embeddings]] — the model of [[viswanathan2026formally]], whose head count $J$ this wiki writes for the source's `H` — the parity of $N$ bits has head complexity exactly $N$:

$$J^{\star}(\mathrm{PARITY}_{N})=N.$$

The proof combines the source's exact symmetric characterization — for every symmetric Boolean function with Hamming-weight profile $P$, $J^{\star}=\deg_{\pm}=C(P)$, the number of changes of $P$ across consecutive Hamming-weight levels — with the classical lemma of Aspnes, Beigel, Furst and Rudich (1994) that the threshold degree of a symmetric function equals $C(P)$ (the source's reference: "J. Aspnes, R. Beigel, M. Furst, and S. Rudich ... The expressive power of voting polynomials"). Parity has $N$ sign changes across the $N+1$ Hamming-weight levels, so $J^{\star}=N$. The source states that this agrees with the concurrent characterization of [[hsuxu2026attention]] for symmetric functions, in a model without positional embeddings. This page also notes that the count agrees with the exact parity hierarchy of [[Fewer heads than parity bits cannot compute parity in one attention-only layer]] and [[As many heads as parity bits compute parity in one attention-only layer]], which the source does not compare with.

```quote
For every symmetric Boolean function [...] with Hamming-weight profile [...] This follows from Theorem 5, since parity has [...] sign changes across Hamming-weight levels.
```

> [!notation]
> - $J$ — the number of heads of the layer; the source writes it `H`, which this wiki gives to the Hessian.
> - $J^{\star}$ — the head complexity of a Boolean function: the least $J$ for which a $J$-head model of [[viswanathan2026formally]] computes it exactly; the source writes it `H^{\ast}(f)`.
> - $\mathrm{deg}_{\pm}$ — the threshold degree of a Boolean function: the least degree of a real polynomial that has its sign on the Boolean cube; the source writes it `\deg_{\pm}`.
> - $P$ — the Hamming-weight profile of a symmetric Boolean function: its value on each Hamming-weight level; the source writes it `F`, which this wiki gives to a function class.
> - $\mathrm{PARITY}_{N}$ — the $N$-bit parity function, 1 on inputs with an odd number of ones; the source writes it `\mathrm{PARITY}_{n}`.

## Proof

The source's proof (Appendix E.6) has two directions. Lower bound: Lemma 2.6 of Aspnes et al. (1994) gives $\deg_{\pm}(f)=C(P)$ for a symmetric $f$, and [[The threshold degree of a Boolean function is at most its head complexity]] (its Theorem 2) gives $J^{\star}(f)\geq\deg_{\pm}(f)$, so $J^{\star}\geq C(P)$. Upper bound: a degree-$C(P)$ polynomial with the sign pattern of $f$ is built by placing one root between each pair of consecutive Hamming-weight levels where $P$ changes; dividing by a positive polynomial of the same degree and taking a partial-fraction decomposition gives $C(P)$ linear-fractional atoms, and the source's Theorem 1 realizes each atom by one head, so $J^{\star}\leq C(P)$.

## Remarks

- The characterization holds with positional embeddings allowed; the concurrent work of [[hsuxu2026attention]] uses a model without them, and the source's Appendix C shows positional information does not lower the required head count for symmetric functions.
- The threshold-degree bound of [[The threshold degree of a Boolean function is at most its head complexity]] is strict in general — the source's Theorem 3 gives a ten-bit function with $\deg_{\pm}=2<3\leq J^{\star}$ — so the exactness here is a property of symmetric functions, not of head complexity in general.
- The source's theorems were discovered and formalized by a frontier model through conjecture generation, theorem proving and machine verification, with a Lean 4 formalization released.