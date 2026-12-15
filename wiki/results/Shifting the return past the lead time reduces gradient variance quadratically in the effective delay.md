---
type: result
summary: Shifting the start of the policy-gradient return past a known lead time lowers the term-wise variance of the score-times-return gradient by an amount that grows quadratically in the effective delay length.
kind: theorem
rigor: proved
provenance: published
source: "[[amiri2026delay]]"
locator: "Theorem 4.7"
assumes: ["[[Inventory demand is non-negative and identically distributed]]", "[[The policy is admissible and differentiable with zero-mean score]]", "[[Inventory rewards are non-negative and bounded by one]]"]
independent-of: [architecture, initialization]
uses: ["[[Lead time makes intervening rewards conditionally independent of the order]]"]
shows: []
quantity: []
models: []
architectures: []
review: draft
---

For a decision at period $u$ with $u\le T_{\mathrm{roll}}-L_{\mathrm{lead}}$, at least $L_{\mathrm{lead}}$ periods before the end of a $T_{\mathrm{roll}}$-period rollout, in a lost-sales inventory system with deterministic lead time $L_{\mathrm{lead}}$, let $G_u$ be the discounted return from period $u$, $\psi_u$ the score function of the policy, and $G_u^{\mathrm{shift}}$ the shifted return that starts at the arrival period $u+L_{\mathrm{lead}}$ and discards the pre-arrival rewards. With non-negative rewards, the difference between the variance of $\psi_u G_u$ and that of $\psi_u G_u^{\mathrm{shift}}$ is

$$\mathbb{E}\bigl[\lVert\psi_u\rVert^2 G_u^{\mathrm{pre}}\bigl(G_u^{\mathrm{pre}}+2G_u^{\mathrm{shift}}\bigr)\bigr]\ge0,$$

where $G_u^{\mathrm{pre}}$ is the pre-arrival part of the return; it is strictly positive whenever the score and pre-arrival return are non-zero with positive probability. If moreover there is $r>0$ such that $\mathbb{E}[C_{u+k}\mid\Xi_u,A_u]\ge r$ almost surely for $k=0,\dots,L_{\mathrm{lead}}-1$, then the reduction is at least

$$r^2\left(\frac{1-\gamma^{L_{\mathrm{lead}}}}{1-\gamma}\right)^2\mathbb{E}\bigl[\lVert\psi_u\rVert^2\bigr],$$

which is quadratic in the effective length $(1-\gamma^{L_{\mathrm{lead}}})/(1-\gamma)$ of the discarded block and grows with the lead time.

```quote
#### Theorem 4.7 (Variance)

Fix $t\leq T-L$. Then the following hold.

- (i)

(Shift.) We have that

$$\mathrm{Var}\mathopen{}\mathclose{{\left[\psi_{t}G_{t}}}\right]-\mathrm{Var}\mathopen{}\mathclose{{\left[\psi_{t}G^{\mathrm{shift}}_{t}}}\right]=\mathbb{E}\bigl[\lVert\psi_{t}\rVert^{2}G^{\mathrm{pre}}_{t}\bigl(G^{\mathrm{pre}}_{t}+2G^{\mathrm{shift}}_{t}\bigr)\bigr].$$

(19)

Since $R_{u}\geq 0$ for all $u$, the right-hand side is non-negative, and strictly positive whenever $\mathbb{P}[\lVert\psi_{t}\rVert G^{\mathrm{pre}}_{t}\neq 0]>0$. If moreover there is an $r>0$ with

$$\mathbb{E}\mathopen{}\mathclose{{\left[R_{t+k}\mid S_{t},A_{t}}}\right]\geq r\quad\text{almost surely for }k=0,\dots,L-1,$$

then

$$\mathrm{Var}\mathopen{}\mathclose{{\left[\psi_{t}G_{t}}}\right]-\mathrm{Var}\mathopen{}\mathclose{{\left[\psi_{t}G^{\mathrm{shift}}_{t}}}\right]\;\geq\;r^{2}\Bigl(\frac{1-\gamma^{L}}{1-\gamma}\Bigr)^{2}\mathbb{E}\bigl[\lVert\psi_{t}\rVert^{2}\bigr].$$

(20)
```

> [!notation]
> - $u$ — the decision period; the source writes `t`.
> - $L_{\mathrm{lead}}$ — the deterministic lead time; the source writes `L`.
> - $T_{\mathrm{roll}}$ — the rollout length; the source writes `T`.
> - $G_u$ — the full return from period $u$, written with the superscript `shift` for the shifted return and `pre` for its pre-arrival part.
> - $\psi_u$ — the score function of the policy at period $u$.
> - $\gamma$ — the discount factor.
> - $r$ — the lower bound on the expected cost of the intervening periods.
> - $\Xi_u$, $A_u$, $C_{u+k}$ — the inventory state, order and cost, as in [[Lead time makes intervening rewards conditionally independent of the order]].

## Proof

The source proves the identity by splitting the return into its pre-arrival and post-arrival parts and expanding the difference of the two variance terms; under the non-negativity of rewards the resulting expectation is non-negative, and the lower bound follows by bounding the pre-arrival block by $r(1-\gamma^{L_{\mathrm{lead}}})/(1-\gamma)$ ([[amiri2026delay]], Theorem 4.7 and Section 4.2).

## Remarks

- The theorem compares the shift estimator term by term, not the full estimator variance, which also contains cross-covariances whose sign the paper says is not determined by this identity ([[amiri2026delay]], Remark 4.9).
- The variance reduction grows with $L_{\mathrm{lead}}$, but the result is about the variance of a policy-gradient estimator under a known lead time, not about the number of samples needed to learn which action mattered in an arbitrary MDP or a sample-complexity lower bound.
- The paper also proves that bootstrapping at a stopping time after the arrival period is a Rao-Blackwellization of the shifted return under an exact critic ([[amiri2026delay]], Theorem 4.7(ii) and (iii)).
