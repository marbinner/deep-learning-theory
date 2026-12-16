---
type: definition
kind: object
summary: "The computational structure of optimal prediction of a process: the belief states, the update rule that carries one to the next, and the metadynamics they form."
source: "[[shai2024belief]]"
locator: "Section 2.2"
uses: ["[[Belief state]]"]
review: draft
---

The **mixed-state presentation** (MSP) of a data-generating process is the computational structure of predicting it: the process of belief updating that an optimal observer performs over the hidden states of the process as tokens arrive. Where the hidden Markov model of the process describes generation, the MSP describes prediction. Its states are the [[Belief state|belief states]], its dynamics the Bayes update

$$q' = \frac{q\, T^{(u)}}{q\, T^{(u)} \mathbf{1}}$$

after each observed token $u$, and the belief-update process is itself a hidden Markov model: its hidden states are belief states, and the probability of moving from $q$ to $q\, T^{(u)}/(q\, T^{(u)} \mathbf{1})$ is the probability $q\, T^{(u)} \mathbf{1}$ of observing $u$ from $q$. The recurrent belief states of the MSP are the causal states of the process's $\varepsilon$-machine, where $\varepsilon$ is the letter that names that machine and no quantity of this wiki, and the geometric arrangement of the belief states in the probability simplex is the belief state geometry that the article [[Belief-state geometry]] is about.

```quote
Computational mechanics formally captures the computational structure of the latter inference process with the mixed-state presentation (MSP). Whereas the HMM of a data generating process describes a generative structure (Figure 3A), the MSP is the structure of prediction (Figure 3B). The MSP answers the question of how an optimal observer updates their beliefs over the states of the data-generating process given finite observations of tokens [...].
```

## Remarks

- The MSP of a process is canonical even though infinitely many hidden Markov models generate the same process: any stochastic process has a canonical vector-space representation in the space of probability densities over all possible future token sequences, and the source expects transformers to learn the belief geometry in the simplex over these minimal generator states ([[shai2024belief]], Section 4.1).
- Prediction is more complicated than generation: the recurrent states that prediction must distinguish can be more numerous than the states of the smallest generating model ([[shai2024belief]], Section 4.1).
- The MSP of the [[Mess3 process]] has a fractal structure; that of the [[RRXOR process]] has $36$ distinct belief states and lies in a $4$-simplex ([[shai2024belief]], Sections 3.1 and 3.2).