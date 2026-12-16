---
type: result
summary: "For the two-bit environments with a fixed label-flip probability, any two distinct environments identify the same invariant predictors and the same scalar stationary predictors as the whole family."
rigor: proved
kind: proposition
provenance: published
source: "[[kamath2021invariant]]"
locator: "Proposition 5"
assumes: ["[[Two-bit environments with a spurious input]]", "[[The label space is a subset of the real numbers]]", "[[The loss is squared or logistic]]"]
uses: ["[[Invariant predictor]]"]
about: ["[[Environments needed to identify an invariant rule]]", "[[Out-of-distribution generalization]]"]
models: []
independent-of: [architecture, initialization, algorithm, regime]
review: draft
---

Consider the two-bit environments of [[Two-bit environments with a spurious input]], with either the squared loss or the logistic loss on the labels $\pm 1$. Let $\mathcal{I}(\mathcal{E})$ be the set of [[Invariant predictor|invariant predictors]] over an environment set $\mathcal{E}$, and let $\mathcal{I}_{\mathcal{S}}(\mathcal{E})$ be the set of predictors at which the scalar variant of invariant risk minimization has a stationary point over $\mathcal{E}$. Then for every $\alpha \in (0, 1)$ and any two distinct environments of the family $\mathcal{E}_\alpha$, the two training environments satisfy

$$\mathcal{I}_{\mathcal{S}}(\mathcal{E}_{\mathrm{tr}}) = \mathcal{I}_{\mathcal{S}}(\mathcal{E}_\alpha) \quad \text{and} \quad \mathcal{I}(\mathcal{E}_{\mathrm{tr}}) = \mathcal{I}(\mathcal{E}_\alpha).$$

```quote
Under Setting A, for all $\alpha\in(0,1)$ and $\mathcal{E}_{\mathrm{tr}}=\left\{e_{1},e_{2}\right\}$ for any two distinct $e_{1},e_{2}\in\mathcal{E}_{\alpha}$,

$$\text{(i) }\mathcal{I}_{\mathcal{S}}(\mathcal{E}_{\mathrm{tr}})=\mathcal{I}_{\mathcal{S}}(\mathcal{E}_{\alpha})\quad\text{ and }\quad\text{(ii) }\mathcal{I}(\mathcal{E}_{\mathrm{tr}})=\mathcal{I}(\mathcal{E}_{\alpha}).$$
```

> [!notation]
> - $\mathcal{I}$ — the set of invariant predictors over a set of environments; $\mathcal{I}_{\mathcal{S}}$ is the stationary-predictor set of the scalar variant of invariant risk minimization.
> - $\mathcal{S}$ — the class of scalar classifiers.
> - $\mathcal{E}$ — a set of environments; $\mathcal{E}_\alpha$ is the two-bit family with first parameter fixed at $\alpha$, and $\mathcal{E}_{\mathrm{tr}}$ is the set of training environments.

## Proof

The source proves the statement in Appendix B by direct computation of the two-bit risks: any two distinct environments determine the same linear constraints on the predictors as the whole family.

## Remarks

- The source states this under Setting A, where the loss is either the squared loss or the logistic loss on real-valued labels; for binary labels in $\{-1,1\}$ the logistic loss is allowed.
- The equality of the scalar stationary-predictor sets does not imply that the scalar variant selects an invariant predictor: the source shows in the same section that it can select a non-invariant predictor even when two environments identify all invariant predictors (see [[Invariant risk minimization can fail to capture invariance on two-bit environments]]).
- The result is about population risks; the source notes in Section 6 that on finite samples the set of exactly invariant predictors can be empty.
