---
type: definition
kind: procedure
summary: Replacing the activation of a component with its activation on a randomly sampled different input from the dataset, the ablation that causal scrubbing performs at every connection.
source: "[[Chan et al. 2022]]"
locator: "Section 4.1, What does it mean to say 'this thing doesn't matter'?; Section 3.1"
review: draft
---

A **resampling ablation** replaces the activation of a module of the model with the activation of that module on a randomly sampled different input of the dataset $D$. It is one of three ablations the post contrasts with each other: zero ablation sets the activation to $0$, mean ablation replaces it with its empirical mean on $D$, and resampling ablation patches in the activation on a random different input. The post argues that resampling ablation is the most direct way to translate the claim it is meant to test: the claim is not that the module's activations are unused but that they "aren't encoding any information that's relevant to this subtask", and a randomly sampled input's activation "will have all the properties that the module's activations usually have, but any connection between those properties and the correct prediction will have been scrubbed away". In [[Causal scrubbing]] the resampling is constrained by the hypothesis: the input sampled for an important parent must agree with the reference input on the corresponding node of the interpretation.

```quote
*   Zero ablation: setting the activations of that module to 0
*   Mean ablation: replacing the activations of that module with their empirical mean on D
*   Resampling ablation: patching in the activation of that module on a random different input
```

> [!notation]
> - $D$ — the dataset: the inputs whose behaviour $f$ is measured on, with their labels; the dataset the resampling ablation's replacement is sampled from.

## Remarks

- [[geiger2025causal]] uses the term for the interchange interventions of causal scrubbing, "where the base and source input agree on a high-level variable" (Section 3.5.3), and its Algorithm 1 performs a resampling ablation at every connection of the network: connections outside the circuit from random source inputs, connections inside from source inputs that agree on the high-level variable.
- The three problems the post raises against zero and mean ablation (Section 4.2 and the appendix post, Section 3) are that they take the model off distribution in an unprincipled manner, can have unpredictable effects on measured performance, and remove variation the model might depend on for performance.