---
type: result
summary: "If the environment is not a parent or descendant of the target and the invariance test controls its type I error rate, nonlinear invariant causal prediction contains only causal parents with probability at least one minus alpha."
rigor: proved
kind: theorem
provenance: published
source: "[[heinzedeml2018invariant]]"
locator: "Section 2.1, Equations (4)-(5)"
assumes: ["[[Acyclic structural causal model with independent noise and no hidden variables]]", "[[Environmental variables are neither parents nor descendants of the target]]", "[[The invariance test controls the type I error rate on the true parent set]]"]
uses: ["[[Invariant predictor set under environments]]"]
about: ["[[Environments needed to identify an invariant rule]]", "[[Out-of-distribution generalization]]"]
models: []
independent-of: [architecture, initialization, objective, regime]
review: draft
---

Under [[Acyclic structural causal model with independent noise and no hidden variables]] and [[Environmental variables are neither parents nor descendants of the target]], let $A^\star$ be the true causal parent set of the target. Let $\hat A$ be the intersection of all predictor subsets $A$ for which the test of $y \perp E \mid z_A$ is not rejected at level $\alpha$, with $\hat A = \emptyset$ if no subset is accepted. If the test satisfies [[The invariance test controls the type I error rate on the true parent set]], then

$$\mathbb{P}\bigl(\hat A \subseteq A^\star\bigr) \ge \mathbb{P}\bigl(H_{0,A^\star} \text{ accepted}\bigr) \ge 1 - \alpha.$$

```quote
It was then proposed in Peters et al. (2016) to define an estimate $\hat{S}$ for the parental set $S^{*}$ by setting

$$\hat{S}:=\bigcap_{S:H_{0,S}\text{ not rejected}}S.$$ (4)

Here, the intersection runs over all sets $S$, s.t. $E\cap S=\emptyset$. If the index set is empty, i.e. $H_{0,S}$ is rejected for all sets $S$, we define $\hat{S}$ to be the empty set. If we can test (3) with the correct type I error rate in the sense that

$$P\big(H_{0,S^{*}}\mbox{ is rejected at level }\alpha\big)\leq\alpha,$$ (5)

then we have as immediate consequence the desired statement

$$P\big(\hat{S}\subseteq S^{*}\big)\;\geq\;P\big(H_{0,S^{*}}\mbox{ accepted}\big)\;\geq\;1-\alpha.$$
```

> [!notation]
> - $\hat A$ — the nonlinear invariant causal prediction estimate, the intersection of all accepted predictor subsets.

## Proof

The source derives the inequality in Section 2.1 directly from Equation (5): the true parent set is accepted with probability at least $1-\alpha$, and when it is accepted the intersection of all accepted sets is contained in it.

## Remarks

- The source states the result for any test of the conditional independence $y \perp E \mid z_A$ that controls the type I error rate on the true parent set; it notes that in the general nonparametric case no nontrivial conditional independence test is known to have asymptotic level below the nominal significance level, so the paper evaluates several tests empirically.
- The guarantee is a coverage statement about causal parents, not an identification of the whole parent set: the output may be a strict subset of $A^\star$ or empty.
- The result holds for any number of environments satisfying the environmental-variable condition; it does not give a count of environments needed to identify a nonlinear predictor.
