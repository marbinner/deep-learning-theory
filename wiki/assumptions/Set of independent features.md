---
type: assumption
summary: "A set of features each zero on initial transitions and reachable along a trajectory that collects only that feature and no other feature."
axis: target
source: "[[alver2022constructing]]"
uses: ["[[Discounted Markov decision process]]"]
locator: "Section 3, Definition 1"
review: draft
---

A **set of independent features** is a collection of features $\{\chi_i\}_{i=1}^m$, each taking values in $\{0,C\}$ for a positive constant $C$, such that for every initial state $\mu_0(s_0)>0$ and every feature $\chi_i$: (i) $\chi_i(s_0,a_0,s_1)=0$ for all actions $a_0$ and all next states $s_1$ with positive probability; and (ii) there is at least one trajectory from $s_0$ that visits states where $\chi_i=C$ while never visiting states where $\chi_j=C$ for any $j\neq i$.

```quote
#### Definition 1 (SIF) .

A set of features $\Phi=\{\phi_{i}|\phi_{i}:\mathcal{S}\times\mathcal{A}\times\mathcal{S}\to\{0,C\},C\in\mathbb{R}_{+}\}_{i=1}^{n}$ is called independent if, for any feature $\phi_{i}\in\Phi$ and any initial state $s_{0}\sim d_{0}$, we have: (i) $\phi_{i}(s_{0},a_{0},s_{1})=0\textnormal{ }$ $\forall a_{0}\in\mathcal{A}\textnormal{ and }\forall s_{1}\sim P(s_{0},a_{0},\cdot)$,
and (ii) there exists at least one trajectory, starting from $s_{0}$, in which all the states associated with $\phi_{i}(s_{t},a_{t},s_{t+1})=C$ are visited, while the states associated with $\phi_{j}(s_{t},a_{t},s_{t+1})=C$, $\forall j\neq i$, are not visited.
```

> [!notation]
> - $\chi_i$ — the $i$-th independent feature on transitions.
> - $C$ — the positive value an independent feature takes when it is collected.

## Remarks

- The source writes the feature set as `Phi`, its elements as `\phi_i`, the initial distribution as `d_0`, the policy as `\pi` and the feature count as `n`; this note writes $\{\chi_i\}_{i=1}^m$ and $\mu_0$, because $\varphi$ is the wiki's activation function, $\pi$ is the circle constant and $d$ is the input dimension.
- The source gives the common instantiation where each feature equals a positive constant at independently reachable states and zero elsewhere.
