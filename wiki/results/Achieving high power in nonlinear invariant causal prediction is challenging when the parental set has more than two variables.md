---
type: result
summary: "Across simulation settings, the performance of nonlinear invariant causal prediction depends critically on the true causal structure, and achieving high power becomes challenging when the parental set includes more than two variables."
rigor: empirical
provenance: published
source: "[[heinzedeml2018invariant]]"
locator: "Abstract and Section 4"
assumes: []
uses: ["[[Invariant predictor set under environments]]"]
about: ["[[Environments needed to identify an invariant rule]]", "[[Out-of-distribution generalization]]"]
models: []
unreported: [architecture, initialization, objective]
review: draft
---

In the simulation settings of [[heinzedeml2018invariant]], the performance of the nonlinear invariant causal prediction methods depends critically on the true causal structure, and achieving high power becomes challenging when the parental set includes more than two variables.

```quote
In general, we observe that the performance of all approaches is critically dependent on the true (unknown) causal structure and it becomes challenging to achieve high power if the parental set includes more than two variables.
```

## Method

The source compares several nonlinear and nonparametric conditional independence tests within nonlinear invariant causal prediction on simulated structural causal models with different targets, sample sizes, nonlinearities and intervention types, and on a fertility-rate dataset (Sections 3 and 4 and Appendices B and C). It measures type I error and power through the family-wise error rate and the Jaccard similarity between the estimated set and the true parental set.

## Remarks

- The source reports that the size of the parental set, non-faithful cancellation of effects and the choice of nonlinearity affect power; the statement above is the source's summary across its simulation settings.
- The finding is empirical over the chosen simulation settings and the fertility-rate data, not a theorem about all nonlinear structural causal models.
- The source does not give a count of environments sufficient to identify the parents; its experimental environments are fixed by the simulation design.
