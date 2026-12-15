---
type: result
summary: "In the one-layer attention-only model of [[viswanathan2026formally]] with a linear readout, the threshold degree of a Boolean function is at most its head complexity."
rigor: proved
kind: theorem
provenance: published
source: "[[viswanathan2026formally]]"
locator: "Theorem 2"
assumes: ["[[One-layer attention-only model with additive positional embeddings]]"]
independent-of: [data, initialization, objective, algorithm]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Expressivity of transformers]]"]
review: draft
---

Under [[One-layer attention-only model with additive positional embeddings|the one-layer attention-only model with additive positional embeddings]] — the model of [[viswanathan2026formally]], whose head count $J$ this wiki writes for the source's `H` — the head complexity $H^{\star}$ of the source, the least number of heads that computes a Boolean function $f$ exactly, is at least the threshold degree of $f$: every Boolean function satisfies

$$\mathrm{deg}_{\pm}(f)\leq J^{\star}(f),$$

where $\mathrm{deg}_{\pm}$ is the threshold degree, the least degree of a real polynomial that has the sign of $f$ on the Boolean cube, and $J^{\star}$ the head complexity. The proof multiplies the $J$-head score — a constant plus a sum of $J$ linear-fractional atoms, by the source's Theorem 1 — by the product of the positive affine denominators, which preserves the sign pattern on the cube and yields a sign-representing polynomial of degree at most $J^{\star}$.

```quote
Every Boolean function satisfies [...] Appendix E.3 gives the full argument. [...] The following result sharpens this bound to the number of changes in [...]
```

> [!notation]
> - $J$ — the number of heads of the layer; the source writes it `H`, which this wiki gives to the Hessian.
> - $J^{\star}$ — the head complexity of a Boolean function: the least $J$ for which a $J$-head model of [[viswanathan2026formally]] computes it exactly; the source writes it `H^{\ast}(f)`.
> - $\mathrm{deg}_{\pm}$ — the threshold degree of a Boolean function: the least degree of a real polynomial that has its sign on the Boolean cube; the source writes it `\deg_{\pm}`.

## Proof

The source's proof (Appendix E.3) has two steps. Step 1, its Theorem 1: an $H$-head score of the model is, with unrestricted model and head dimensions, exactly a constant plus a sum of $H$ linear-fractional atoms — each head contributes one atom, and any collection of $H$ atoms is realizable jointly by $H$ heads with shared token and positional embeddings. Step 2: multiplying the score by the product of the $H$ positive affine denominators gives a polynomial of degree at most $H$ with the sign pattern of $f$, so $\mathrm{deg}_{\pm}(f)\leq H$ for the least realizable $H$.

## Remarks

- The bound is not always tight: the source's Theorem 3 gives an explicit ten-bit function with $\deg_{\pm}=2<3\leq J^{\star}$, so threshold degree does not characterize head complexity.
- The source's Theorem 4 bounds $J^{\star}$ from above by the number of distinct values of a scalar statistic that $f$ depends on, giving $J^{\star}\leq 2^{N}-1$ for every Boolean function of $N$ bits.
- For symmetric functions the bound is exact: the source's Theorem 5, $J^{\star}=\deg_{\pm}$ for every symmetric function, combines the threshold-degree bound above with the classical lemma of Aspnes, Beigel, Furst and Rudich (1994) that the threshold degree of a symmetric function equals its number of changes — as [[Parity on N bits needs exactly N heads in one attention-only layer]] records for parity.
- The source's theorems were discovered and formalized by a frontier model through conjecture generation, theorem proving and machine verification, with a Lean 4 formalization released; human researchers asked the high-level questions and reviewed the generated theorems.