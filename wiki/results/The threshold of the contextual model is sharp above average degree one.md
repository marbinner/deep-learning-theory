---
type: result
summary: "For every average degree above one, the contextual stochastic block model is contiguous to the null model below the threshold and mutually asymptotically singular above it, and weak recovery is possible exactly above the threshold."
rigor: proved
kind: theorem
provenance: published
source: "[[lu2020contextual]]"
locator: "Theorems 1 and 2"
models: ["[[Contextual stochastic block model]]"]
assumes: ["[[A two-cluster contextual block model with known strengths]]", "[[An average degree above one]]"]
independent-of: [target, architecture, initialization, objective, algorithm]
shows: ["[[Weak recovery of a signal]]"]
review: draft
---

In the [[Contextual stochastic block model (definition)|contextual stochastic block model]] with the [[A two-cluster contextual block model with known strengths|two-cluster model]] and the [[An average degree above one|average degree above one]], $n, p \to \infty$ with $p/n \to 1/\gamma \in (0, \infty)$, and the planted partition drawn uniformly:

- **Detection (Theorem 1).** If $\psi^2 + \zeta^2/\gamma < 1$, the planted model and the null model with no signal are mutually contiguous: no test distinguishes them with error tending to zero. If $\psi^2 + \zeta^2/\gamma > 1$, the two sequences of measures are mutually asymptotically singular: detection is possible.
- **Weak recovery (Theorem 2).** Weak recovery of the planted partition is possible if and only if $\psi^2 + \zeta^2/\gamma > 1$. Below the threshold no estimator's correlation with the partition stays bounded away from zero; above it an estimator does, and the threshold for weak recovery coincides with the threshold for detection.

The source writes the degree separation as `$\lambda$`, the covariate strength as `$\mu$`, the average degree as `d`, the planted partition as `\sigma` and the covariate matrix as `B`; this wiki writes them $\psi$, $\zeta$, $\nu$, $v$, $C$ ([[Contextual stochastic block model (definition)]]).

```quote
We will denote the joint distributions of the data $(\mathbf{A},\mathbf{B})$ by $\mathbb{P}_{\lambda,\mu}$, and keep the dependence on $n,p$ implicit throughout. Further, we will assume that we are above the threshold for emergence of the giant component, i.e. $d>1$ [10, 25].

###### Theorem 1 (Detection).

If $\lambda^{2}+\frac{\mu^{2}}{\gamma}<1$, $\mathbb{P}_{\lambda,\mu}$ is contiguous to $\mathbb{P}_{0,0}$. On the other hand, if $\lambda^{2}+\frac{\mu^{2}}{\gamma}>1$, the sequences $\mathbb{P}_{0,0}$ and $\mathbb{P}_{\lambda,\mu}$ are mutually asymptotically singular.
```

> [!notation]
> - $A$ — the adjacency matrix of the graph, as the source writes it; the source's `\mathbf{A}`.
> - $C$ — the $p \times n$ matrix of the covariates, one column per node; the source writes it `B`, which this wiki uses for the batch size.
> - $v$ — the planted two-cluster assignment; the source writes it `\sigma`.

## Proof

In the source, Sections 2, 4 and 5. The contiguity below the threshold follows from a second-moment argument on the likelihood ratio. Above it, the detection test counts self-avoiding walks with covariate corrections in the graph, and the weak-recovery estimator estimates the pairwise correlations of the memberships by the same walk statistics and then projects and rounds; the walk-based method is the one of the sparse stochastic block model, adapted to the two sources of data.

## Remarks

- The theorem settles, for every fixed $\nu > 1$, the cavity prediction of [[deshpande2018contextual]] ([[The partition is weakly recovered if and only if the two signals add above one]]): the source states that it establishes the conjecture, and that the high-degree asymptotic of the earlier proof is unnecessary.
- Contiguity is the statement that no event has probability tending to zero under the null and probability bounded away from zero under the planted model; it rules out a test whose two errors both vanish, and with it weak recovery, which is a stronger requirement.
- The threshold is sharp at every fixed $\nu > 1$, not only in the limit of large degree; the large-degree statement of [[The partition is weakly recovered above the threshold up to a vanishing term at large degree]] is contained in it, and this note's condition [[An average degree above one]] is the weaker one of the two.
- The estimator of the positive half is proved to achieve weak recovery; the source gives its running time, `n^{O(log n)/poly(delta)}`, improvable to `n^{poly(1/delta)}` by color coding (Remark 1), and makes no numerical comparison with belief propagation.
