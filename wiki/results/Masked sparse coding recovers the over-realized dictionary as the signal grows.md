---
type: result
kind: theorem
summary: "With a dictionary whose masked restriction is incoherent and Gaussian sparse codes on a random support, as the code variance grows the masked sparse coding loss is minimized by dictionaries whose recovery error tends to zero."
rigor: proved
provenance: published
source: "[[chidambaram2023hiding]]"
locator: "Theorem 3.6"
assumes: ["[[Masked sparse coding loss]]", "[[Incoherent masked restriction of the dictionary]]", "[[Gaussian sparse codes on a random support]]"]
independent-of: [target, architecture, initialization, algorithm]
about: ["[[Masked prediction theory]]"]
review: draft
---

Assume the data follow [[Gaussian sparse codes on a random support]] and the ground-truth dictionary admits a mask satisfying [[Incoherent masked restriction of the dictionary]]. Let $L_{\mathrm{mask}}$ be the [[Masked sparse coding loss]]. For any non-empty mask $M \subset [d]$ such that the restriction of $A$ to the coordinates in $M$ satisfies the incoherence condition of [[Incoherent masked restriction of the dictionary]], in the limit where the variance of the nonzero code entries tends to infinity,

$$L_{\mathrm{mask}}(A,k,M) - \min_{\mathbf{B}} L_{\mathrm{mask}}(\mathbf{B},k,M) \to 0 .$$

Equivalently, there exist minimizers $\mathbf{B}$ of $L_{\mathrm{mask}}$ whose recovery error tends to zero. The source writes the learned dictionary as $B$.

```quote
#### Theorem 3.6 .

[Benefits of Masking]
Consider the data-generating model in Assumption 3.5.
For any non-empty mask $M\subset[d]$ such that $P_{M}A$ satisfies the $\mu$-incoherence condition in the assumption, we have

$\displaystyle\lim_{\sigma_{z}\to\infty}\left(L_{mask}(A,k,M)-\min_{B}L_{mask}(B,k,M)\right)=0$

(3.5)

That is, as the expected norm of the signal $Az$ increases, there exist minimizers $B$ of $L_{mask}$ such that $d_{R}(A,B)\to 0$.
```

> [!notation]
> - $L_{\mathrm{mask}}$ — the masked sparse coding loss.
> - $M$ — a non-empty subset of coordinates used as the unmasked (visible) part for decoding; its complement $[d]\setminus M$ is the masked part.
> - $\mathbf{B}$ — a learned dictionary; the source writes `B`.
> - $A$ — the ground-truth dictionary.

## Proof

The source proves the theorem in Appendix A.2 of [[chidambaram2023hiding]]. Expanding the masked loss, the reconstruction on the masked coordinates is independent of the noise on those coordinates; the risk reduces to a prediction risk for which the Bayes-optimal regularized least-squares estimator with a support oracle gives a lower bound. As the code variance grows, orthogonal matching pursuit recovers the support of the code with probability tending to one, so the masked loss converges to that Bayes risk and minimizers approach the ground-truth dictionary.

## Remarks

- Masking separates the coordinates used for decoding from the coordinates used to evaluate reconstruction error: a dictionary that fits noise on the visible coordinates gains nothing on the independent noise of the masked coordinates (Section 3 of [[chidambaram2023hiding]]).
- The result is stated for the population loss and approximate minimizers in the high-signal limit; it does not give a finite-sample convergence rate.
- Together with [[Over-realized sparse coding with reconstruction loss can fail to recover the ground-truth dictionary]] it exhibits a pair of objectives on the same over-realized sparse coding problem where masking changes whether the ground-truth dictionary is optimal.
