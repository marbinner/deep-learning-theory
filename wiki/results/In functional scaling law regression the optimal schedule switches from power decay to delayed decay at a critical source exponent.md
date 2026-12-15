---
type: result
summary: In functional scaling law kernel regression, the schedule that minimises the final-step loss switches from power decay to delayed decay at the critical source exponent, with decay exponent 2q - 1 in both regimes.
rigor: proved
kind: theorem
provenance: published
source: "[[li2026optimal]]"
locator: "Theorem 4.1, Section 8.1, Theorem A.4, Theorem A.5"
about: ["[[Choosing when to anneal]]"]
assumes: []
independent-of: [data, initialization]
models: []
architectures: []
review: draft
---

In power-law kernel regression with a fixed training horizon $N$ — a linear feature model trained by one-pass [[Stochastic gradient descent (definition)|SGD]] on the squared loss, under the source's Assumption 3.2, which makes the covariance eigenvalues `lambda_j` and the target's weighted coefficients `lambda_j |theta_j^*|^2` two-sided power laws, the first of order $j^{-q}$ with $q > 1$ and the second of order $j^{-(1+sq)}$ with $s > 0$, smaller $s$ a harder task — the learning-rate schedule that minimises the final-step excess risk subject to the stability constraint that the rate never exceeds $\eta_{\mathrm{stability}}$ has a sharp phase transition at the critical source exponent, which the source writes `s_c = 1 - 1/q`:

- In the easy-task regime $s > 1 - 1/q$, the optimal schedule follows power decay from the beginning of training.
- In the hard-task regime $s < 1 - 1/q$, the optimal peak rate saturates at the stability threshold and the schedule is stable-then-decay: it holds the rate at $\eta_{\mathrm{stability}}$ up to a point $N_1$, then decays with exponent $2q - 1$ in training steps; the optimal decay ratio is $r^\star \eqsim N^{-\kappa}$ with $\kappa = (1 - 1/q - s)/(2 - 1/q)$.

In both regimes the decay exponent is $2q - 1$, set by the capacity: task difficulty determines when to decay, capacity how to decay.

```quote
Theorem 4.1 reveals a sharp phase transition at $s_{c}=1-1/q$. [...] In the easy-task regime $s>1-1/q$, the optimal schedule follows power decay from the beginning of training; in the hard-task regime $s<1-1/q$, it becomes warmup–stable–decay (WSD)-like (Hu et al., 2024), staying at the largest admissible LR for most of training before a final decay. [...] Model capacity determines how to decay. The capacity exponent $q$ governs the forgetting kernel $K$, and hence how quickly previously injected noise is forgotten. This determines the preferred decay profile. In particular, the resulting training-step decay has exponent $2q-1$, independent of the target function. [...] Task difficulty determines when to decay. The source exponent $s$ governs how much intrinsic time is needed for signal learning. Smaller $s$ corresponds to slower signal learning and therefore favors maintaining a large LR for longer. Once the stability constraint becomes active, this produces the extended stable phase in the hard-task regime.
```

> [!notation]
> - $s$ — the source exponent: how hard the target is to learn, smaller $s$ harder. Its critical value, written `s_c` by the source, is $1 - 1/q$: the value at which the stability constraint turns on. The source's Assumption 3.2 is two-sided, bounding the covariance eigenvalues and the target's weighted coefficients from both sides; the wiki's [[Source condition on the target]] states a different condition, with an exponent $r$, so this note keeps the source's own exponent.
> - $q$ — the capacity exponent: the power of the decay of the feature covariance eigenvalues.
> - $N$ — the training horizon, the number of steps of one-pass [[Stochastic gradient descent (definition)|SGD]].
> - $\eta_{\mathrm{stability}}$ — the stability threshold: the largest rate at which training stays stable, of constant order after rescaling.
> - $r$ — the decay ratio: the fraction of the horizon over which the decay runs; $r^\star$ its optimal value.
> - $\kappa$ — the exponent of the optimal decay ratio in the hard-task regime.

## Proof

The source proves it in Appendix A, with the sketch in Section 8.1: any minimiser is non-increasing, so it has a stable-then-decay structure; in the decay phase the Euler–Lagrange equation gives the power profile with exponent $2q - 1$ in training steps. Balancing signal learning against noise forgetting gives the optimal total intrinsic time, and the unconstrained peak rate decides the regime: in the easy regime it tends to zero, so the stability constraint is asymptotically inactive and the power-decay profile is feasible from the start of training; in the hard regime it diverges with the horizon, the constraint becomes active, and the optimum holds the stability threshold and then decays (Section 8.1, Step 3). Theorems A.4 and A.5 state the hard-regime case: A.4 the stable-decay structure of any minimiser, A.5 its optimal parameters.

## Remarks

- The optimality is over schedules of the functional scaling law objective for kernel regression under the stated power-law structure; it is not a claim about neural-network training, though the source's experiments (Sections 7.1 and 7.2) find the predicted direction: on nonlinear regression with two-layer [[Multilayer perceptron|MLP]]s the harder target prefers a decay ratio of $0.5$ and the easier one decay from the start, and on CIFAR-100 the harder 100-class task prefers $r = 0.4$ while the easier binary task prefers $r = 1$.
- At the boundary $s = 1 - 1/q$ the scaling analysis does not distinguish the two regimes, because whether the stability constraint is active depends on problem-dependent constants.
- The result answers "when to decay" for its model: a delayed decay is optimal exactly when the task is hard relative to the capacity, $s < 1 - 1/q$, and the delay shrinks as a power of the horizon as the task approaches the boundary.