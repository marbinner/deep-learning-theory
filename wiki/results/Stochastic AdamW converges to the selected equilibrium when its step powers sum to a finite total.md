---
type: result
summary: When the step powers of stochastic AdamW sum to a finite total that vanishes with the step size, the full state converges to the selected equilibrium except with probability at most a constant times that total.
rigor: proved
kind: theorem
provenance: published
source: "[[wang2026residence]]"
locator: "Section 3.1, Theorem 1(b); Section 3.2, Theorem 2(c)–(d)"
assumes: ["[[AdamW]]", "[[The AdamW state field]]", "[[The sampled gradient of AdamW has a bounded moment of order between one and two]]", "[[AdamW is run with a fixed small step size and an independent draw at every step]]", "[[The equilibrium of the AdamW state field is locally asymptotically stable]]", "[[The objective is smooth near its critical points and its critical values are isolated]]", "[[The objective is coercive]]", "[[Stochastic AdamW starts from a fixed position with zero moment estimates]]"]
independent-of: [data, target, architecture, regime]
about: "[[Convergence of Adam]]"
review: draft
---

For [[AdamW]] whose step sizes $h_n$ have summable $q$-th powers — the total $s_\eta := \sum_{n \ge 1} h_n^q$ finite and tending to zero as $\eta \downarrow 0$ — and whose memory rates converge, the full state of a run that has entered the neighborhood of the equilibrium $e$ selected by the deterministic dynamics converges to it except with probability at most $C \sum_{k>N} h_k^q$ conditional on entry at the step $N$; unconditionally, under the source's global conditions, the failure probability is at most $C s_\eta$, uniformly over all sufficiently small weight decays when the critical points are nondegenerate, in which case the limiting equilibrium may depend on the samples.

```quote
- (b)

Convergence.
If Assumption 3 also holds, then

$$\mathbb{P}(z_{n}\not\to e\mid\mathcal{F}_{N})\leq C\sum_{k>N}h_{k}^{p},\qquad\text{a.s. on }E_{N}.$$

(10)

[...]

- (c)

Convergence to an equilibrium.
If, in addition, Assumption 3 and
Assumption 4(v) hold, then

$$\sup_{0<\lambda\leq\Lambda}\mathbb{P}\,\Bigl(\nexists e_{\infty}\in\mathcal{E}_{\lambda}:z_{n}^{\eta,\lambda}\longrightarrow e_{\infty}\Bigr)\leq Cs_{\eta}.$$

(15)

Here $s_{\eta}=\sum_{n\geq 1}h_{n}^{p}$ as in Assumption 3.
The constant $C$ and the smallness thresholds are uniform in $\lambda$;
the limiting equilibrium may depend on the samples.
```

> [!notation]
> - $s_\eta$ — the total step power: the sum over the run of the $q$-th powers of the step sizes, with $q$ the moment exponent of [[The sampled gradient of AdamW has a bounded moment of order between one and two]]; the source writes the exponent `p`.
> - $z_n$ — the full state at step $n$: position and both moment estimates of [[The AdamW state field]].
> - $e$ — the selected equilibrium: the equilibrium of the state field that the continuous dynamics converges to for small fixed decay.
> - $N$ — the entry index: the step at which the run is known to have entered the neighborhood of the equilibrium.
> - $\mathcal{E}_\lambda$ — the equilibrium set at decay $\lambda$: the states at which the state field vanishes.
> - $\Lambda$ — the small-decay threshold: the bound on the weight decay below which the source's global conditions hold.
> - $C$ — a constant that may change from line to line in the source; here one that depends on the problem data and, in part (d), on the decay, but not on the run.

## Remarks

- The condition that the total step power tends to zero rules out constant steps for the convergence side: with constant steps the sum diverges, and the source's summable schedule with an exponent between $1/q$ and one gives a total of order $\eta^{q-1}$, so the failure probability vanishes at the same polynomial rate as the residence bound.
- The unconditional part (c) needs the nondegeneracy condition (v) of the source's Assumption 4 — a Hessian with nonzero determinant at every critical point — and gives convergence to some equilibrium of the selected decay; the part (d) needs no nondegeneracy but gives convergence to the selected equilibrium $e$ when it is locally asymptotically stable.
- The bound says the run converges to an equilibrium of the state field, not to a critical point of the loss: with positive weight decay the equilibrium sits away from the critical points, shifted by an amount that depends on the sampling law through the second-moment map (the source's Corollary 27).
- The result complements, in the wiki's reading rather than in the source's claim, the gradient-norm guarantees of [[defossez2020simple]], [[li2023convergence]] and [[zhang2022adamconverge]] for Adam: it says where the iterates settle — at the equilibrium selected by the deterministic dynamics — rather than bounding an average gradient norm, and it covers the decoupled weight decay that those update rules leave out. The source cites two of these analyses in its related work — Défossez et al. (2022) and Zhang et al. (2022), Section 1.2 — but not Li, Rakhlin & Jadbabaie (2023), and it makes no comparison between its own result and any of them.
- Since the total step power tends to zero, the convergence probabilities tend to one as the step size falls; failure-probability bounds greater than one are read trivially.