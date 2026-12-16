---
type: result
summary: "If a pair of a predictor coordinate and a predictor subset satisfies the binary invariant matching property, the representation formed from the subset and the coordinate's conditional expectation is invariant across observed environments."
rigor: proved
kind: theorem
provenance: published
source: "[[goddard2024mining]]"
locator: "Theorem 1"
assumes: ["[[Binary invariant matching property]]", "[[Binary classification task]]"]
about: ["[[Environments needed to identify an invariant rule]]", "[[Out-of-distribution generalization]]"]
models: []
independent-of: [architecture, initialization, objective, algorithm, regime]
review: draft
---

Let $k$ be a coordinate of the predictors and $A$ a subset of predictor indices not containing $k$. If the pair $(k,A)$ satisfies the [[Binary invariant matching property]] over the observed environments, then the representation $\psi_e$ of environment $e$ given by

$$\psi_e(z) = \bigl(z_A, \mathbb{E}_{\mathcal{P}_e}[z_k \mid z_A]\bigr)$$

yields the same conditional distribution of the binary label given the representation in every observed environment.

```quote
Let $k\in\{1,\ldots,m\}$ and $S=R\cup Q$ where $R,Q\subseteq\{1,\ldots,m\}\setminus k$ and $R\cap Q=\varnothing$. When $\phi_{e}(X)=(X_{R},X_{Q},\E_{\mathcal{P}_{e}}[X_{k}|X_{R},X_{Q}])$, (2) holds if the pair $(k,S)$ satisfies the bIMP.
[...]
We now leverage insights gained from Theorem 1 and the bIMP to develop a practical method for estimation in unknown environments. At test time, we do not have access to $Y^{\text{test}}$. As such, one cannot say with definitive assurance that (2) holds for all $e\in\mathcal{E}_{\text{obs}}$. Thus, the best that can be done in such settings is to identify a $\phi_{e}$ such that (2) holds for all $e\in\mathcal{E}_{\text{train}}$, implying that $\mathcal{E}_{\text{train}}$ must have at least two environments.
```

> [!notation]
> - $\psi_e$ — the representation map of environment $e$, formed from the predictor subset $A$ and the conditional expectation of the coordinate $k$ given that subset.

## Proof

The source proves the theorem in Section IV: conditioning on the representation reduces the conditional probability of the label to the ratio of the coordinate's conditional expectations in the definition of the property, which does not vary across environments by the binary invariant matching property.

## Remarks

- The source works with a binary label and general structural causal models whose assignments may change across environments, including interventions on the label; it gives sufficient conditions for the binary invariant matching property in Proposition 1 and a causal form in Corollary 1.
- The source notes that in practice invariance can only be tested on the training environments, so the training set must contain at least two environments; this is a condition for testing the property, not a theorem that two environments identify a unique nonlinear predictor.
- The theorem guarantees invariance over the observed environments; the source states explicitly that it does not guarantee good prediction in an unseen test environment, and the practical method adds a heuristic prediction-score filter (Section V).
