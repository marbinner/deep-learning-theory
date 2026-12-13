---
type: result
summary: On a quadratic finite sum with components between zero and the identity, one epoch of random reshuffling has an expected update operator of norm at most that of n steps of SGD with replacement, up to a step size of order root n over n.
rigor: proved
kind: theorem
provenance: published
source: "[[liu2026why]]"
locator: "Theorem 3.4"
assumes: ["[[A quadratic finite sum with components between zero and the identity]]", "[[One epoch of random reshuffling]]", "[[Stochastic gradient descent (definition)]]"]
independent-of: ["data", "target", "architecture", "initialization", "regime"]
uses: ["[[Induced operator norm]]"]
models: ["[[Quadratic models of training]]"]
review: draft
---

Let the objective be the quadratic finite sum of [[A quadratic finite sum with components between zero and the identity]], with $n \ge 2$ components whose update matrices are $A_i = I - \alpha M_i$ with $0 \preceq M_i \preceq I$, and let the step size satisfy

$$0 \le \alpha \le \frac{1}{16\sqrt{n} + 1}.$$

Let $F$ be the expected update operator of one [[One epoch of random reshuffling|epoch of reshuffling]], averaged over the order of the samples, and $G$ the expected update operator of one step of [[Stochastic gradient descent (definition)|SGD]] with replacement, so that $G^n$ is that of $n$ such steps, the same number of component-gradient evaluations as one epoch. Then the [[Induced operator norm|operator norm]] of the reshuffling epoch is at most that of SGD with replacement,

$$\lVert F \rVert \le \lVert G^n \rVert.$$

Both operators are symmetric, so the same holds after any number $K \ge 1$ of epochs, $\lVert F^K \rVert \le \lVert G^{nK} \rVert$, and the sufficient step size does not shrink with the number of epochs.

```quote
Combining the two lemmas, we have the following main result. Theorem 3.4. Let $n\geq 2$ . For $i\in[n]$ , if $(1-\alpha)I\preceq A_{i}\preceq I$ and $0\leq\alpha\leq\frac{1}{16\sqrt{n}+1}$ , then $\|F\|\leq\|G^{n}\|$ .
```

> [!notation]
> - $F$ — the expected update operator of one epoch of reshuffling, averaged over the order of the samples.
> - $G$ — the expected update operator of one step of SGD with replacement; $G^n$ is that of $n$ such steps.
> - $M_i$ — the symmetric curvature matrix of the $i$-th component of the quadratic finite sum, between zero and the identity.
> - $A_i$ — the update matrix of one step on the $i$-th component, $A_i = I - \alpha M_i$.
> - $\alpha$ — the constant step size that multiplies each component's curvature matrix.
> - $\widetilde F$ — the normalized reshuffling operator of the proof, $\widetilde F = \lVert G \rVert^{-n} F$; the source writes `F` for it after normalization.
> - $V$ — the sum of the small parts of the normalized update matrices in the proof; the source writes `S`.
> - $Q$ — the sum of the squares of the small parts of the normalized update matrices in the proof; the source writes `Q`.
> - $r$ — the quadratic form $v^\top(I - \mathrm{e}^{V})v$ of the proof; the source writes `p`.
> - $q$ — the quadratic form $v^\top Q v$ of the proof.
> - $v$ — the vector along which the quadratic forms of the proof are read off.

## Proof

The proof is in the source, Appendix A.4. It normalizes the update matrices by the norm of $G$, so that the norm of the expected SGD update over one epoch becomes one, and writes each normalized matrix as $I$ plus a small part. Applying Lemma 3.2 and Lemma 3.3 to the normalized matrices gives a lower bound on $v^\top(I-\widetilde F)v$ as a sum of two terms in $r = v^\top(I - \mathrm{e}^{V})v$ and $q = v^\top Q v$; the step-size bound makes both coefficients nonnegative, which gives $\widetilde F \preceq I$, and the second bound of Lemma 3.3 together with $\mathrm{e}^{V} \succeq 0$ gives $\widetilde F \succeq -I/255$, so $\lVert \widetilde F \rVert \le 1$ and, by the normalization, $\lVert F \rVert \le \lVert G^n \rVert$; since the reshuffling operator is symmetric this is the claim.

## Remarks

- The comparison is between the operator norms of the expected update operators after the same number of component-gradient evaluations, not between the losses of the two runs: a smaller norm means the expected error contracts faster, which the source reads as faster convergence.
- The scale $n^{-1/2}$ is optimal: the counterexample of Theorem 3.5 shows that the order cannot be improved, and together the two theorems establish the optimal order of the step-size threshold for the RS–GD inequality in the COLT 2021 open problem of Yun, Sra and Jadbabaie, improving on the $n^{-2}$ scale of Peng (2026) and sharpening the resolution of the original conjecture.
- The constants $1/16$ and $1/255$ are those of the proof; the theorem is worst-case over every collection $0 \preceq M_i \preceq I$.
- The source writes the expected operators `F` and `G`, the step size `α` and the component matrices `M_{i}`; this wiki writes $F$, $G$, $\alpha$ and $M_i$, and declares $F$ and $G$ here since the wiki's registry reserves $G$ for the true gradient on the [[Stochastic gradient descent]] page.