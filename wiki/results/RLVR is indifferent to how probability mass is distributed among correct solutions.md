---
type: result
summary: "With a binary verifier and no KL penalty, every RLVR policy supported on correct outputs is a global maximizer, so the objective does not distinguish collapsed from uniform-correct policies."
rigor: proved
kind: theorem
provenance: published
source: "[[lochab2026uniform]]"
locator: "Section 4.1, Theorem 4.1 and Remark 4.1"
assumes: ["[[Reinforcement learning with verifiable rewards]]", "[[Unregularized RLVR objective with KL coefficient zero]]", "[[Pass-fail problems]]"]
independent-of: [data, architecture, initialization, regime]
about: ["[[Diversity under reward optimization]]"]
review: draft
---

For a prompt with [[Reinforcement learning with verifiable rewards|RLVR]] binary verifier and KL coefficient zero, the objective maximizes the total probability mass placed on verifier-accepted correct outputs. Any policy whose support lies entirely in the correct outputs attains the maximum objective value 1 and is a global maximizer and stationary point of the objective, so the objective itself gives no gradient signal distinguishing a collapsed policy, a uniform distribution over correct outputs, or any mixture supported on correct outputs; the choice among them is determined by optimization dynamics rather than by the objective.

```quote
The RLVR objective (Eq. (1)) specifies what the policy should produce (correct outputs) but not how probability mass should be distributed among multiple correct solutions. The following theorem formalizes this observation.
[...]
Theorem 4.1 (Stationary Points of RLVR) .
Let $\pi$ be any policy such that $\operatorname{supp}(\pi(\cdot\mid x))\subseteq\mathcal{Y}^{+}(x)$, i.e., $\pi$ places all probability mass on correct outputs. Then $\pi$ is a stationary point of the RLVR objective (Eq. (1)).
[...]
Thus, the RLVR objective (and by extension GRPO and other variants) provides no gradient signal to distinguish among these policies once all mass is on correct outputs. The choice among stationary points is determined entirely by optimization dynamics, not by the objective itself.
```

## Proof

The source proves Theorem 4.1 in Section 4.1: a policy supported on correct outputs gives objective value 1, the maximum over the probability simplex; since the objective is linear in the policy, any such policy is a global maximizer and stationary point. Remark 4.1 lists the collapsed, uniform-correct and mixture policies as instances with the same objective value (Section 4.1).

## Remarks

- The result is stated for the unregularized objective with KL coefficient zero; the source notes that its analysis isolates the advantage-maximization term rather than reference regularization (Section 2.1 footnote).
- The theorem concerns the objective, not the training algorithm: the same objective has many maximizers, and the source's Section 4.2 separately analyzes how on-policy GRPO sampling can select among them.
- The source builds on this observation to define the Uniform-Correct Policy and proposes Uniform-Correct Policy Optimization, a GRPO variant with a uniformity penalty over correct outputs (Abstract and Sections 5–6).
