---
type: definition
kind: object
summary: A vector in the parameter space of a trained network, trained to be faithful, minimal and simple, that the methods of parameter decomposition identify as one mechanism.
source: "[[braun2025apd]]"
locator: "Section 1"
review: draft
---

Let a trained network's weights be flattened into one vector $\theta$ in **parameter space**, the vector space in which all of the network's parameters live. A **parameter component** is a vector in that space, trained to have three properties: **faithfulness**, that the sum of the components equals the parameters of the original network; **minimality**, that as few components as possible are needed to replicate the network's behaviour on its training distribution; and **simplicity**, that each component involves as little computational machinery as possible. [[braun2025apd]] say a decomposition with these properties would justify saying the network's underlying mechanisms have been identified, and [[bushnaq2025spd]] say that a set of components with these properties comprises the network's **mechanisms**.

```quote
We therefore ask what properties an ideal mechanistic decomposition of a neural network’s parameters should have. Motivated by the minimum description length principle, which states that the shortest description of the data is the best one, we identify three desirable properties: [...] Faithfulness: The decomposition should identify a set of components that sum to the parameters of the original network. [...] Minimality: The decomposition should use as few components as possible to replicate the network’s behavior on its training distribution. [...] Simplicity: Components should each involve as little computational machinery as possible.
```

## Remarks

- The definition is shared by both methods in this wiki: [[braun2025apd]] define it for full-rank components that span every layer, and [[bushnaq2025spd]] optimize rank-one subcomponents that are localized in a single layer and cluster them into components.
- In [[bushnaq2025spd]] the properties trade off against each other and the loss is a weighted sum with hyperparameter weights; [[braun2025apd]] uses three losses — `faithfulness`, `minimality`, `simplicity` — with coefficients set per experiment ($1$, $1$, $0.7$ for $\text{TMS}_{5-2}$; $1$, $10$, $20$ for $\text{TMS}_{40-10}$; $0.1$, $5$, $5$ for the hand-coded model).
- The sources do not decompose the biases: they treat each bias as its own component that is active for every input.
- In the wiki's notation the components are written as indexed symbols whose letters are `P` for the full-rank components of [[braun2025apd]] and `U`, `V` for the rank-one subcomponents of [[bushnaq2025spd]]; the sources write `P_{c,l,i,j}` and `U^{l}_{c} V_{c}^{l\top}`.