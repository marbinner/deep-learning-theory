---
type: result
summary: "When the environment is not a parent of the response, the union of minimally invariant predictor sets is invariant and contains the invariant causal prediction output, with equality exactly when that output is invariant."
rigor: proved
kind: proposition
provenance: published
source: "[[mogensen2022ancestry]]"
locator: "Proposition 3.4"
assumes: ["[[Exogenous environments in a faithful acyclic causal model]]"]
uses: ["[[Invariant predictor set under environments]]", "[[Minimally invariant set of predictors]]"]
about: ["[[Environments needed to identify an invariant rule]]", "[[Out-of-distribution generalization]]"]
models: []
independent-of: [target, architecture, initialization, objective, algorithm, regime]
review: draft
---

Under [[Exogenous environments in a faithful acyclic causal model]], if the environment $E$ is not a parent of the response $y$, then the invariant ancestry search output $S_{\mathrm{AS}}$ is an invariant set, and $S_{\mathrm{ICP}} \subseteq S_{\mathrm{AS}}$, with equality if and only if $S_{\mathrm{ICP}}$ is itself invariant.

```quote
Assume that $E\not\in\PA_{Y}$. It holds that

(i)

$S_{\AS}\in\mathcal{I}$ and

(ii)

$S_{\ICP}\subseteq S_{\AS}$, with equality if and only if $S_{\ICP}\in\mathcal{I}$.
```

## Proof

The source proves the statement in Appendix A.3. Since $S_{\mathrm{AS}}$ is the union of all minimally invariant sets and $S_{\mathrm{ICP}}$ is the intersection of all invariant sets, $S_{\mathrm{ICP}}$ is contained in every minimally invariant set; if $S_{\mathrm{ICP}}$ is not invariant, this containment is strict.

## Remarks

- The source also proves that $S_{\mathrm{AS}}$ is contained in the causal ancestors of the response (Proposition 3.3), so the union of minimally invariant sets is both an invariant predictor set and a subset of the ancestors.
- Unlike $S_{\mathrm{ICP}}$, the set $S_{\mathrm{AS}}$ is always invariant under the condition of the statement; it can therefore be larger when the environments act on few mechanisms and $S_{\mathrm{ICP}}$ is small or empty.
- The result is about the oracle output given a known causal graph or invariance oracle; the source's data guarantees are asymptotic and require an invariance test with level and power (Theorem 5.2).
