---
type: definition
kind: object
summary: The circuit that takes the conjunction of every pair of its Boolean inputs.
axis: target
source: "[[hanni2024mathematical]]"
locator: "Definition 4"
review: draft
---

Let the input be a vector of $N$ Boolean features, with the value of feature $k$ written $u_k$. The **universal AND circuit** has $N$ inputs and one output for each unordered pair of distinct inputs, so $\binom{N}{2}$ outputs, and the output at the pair $\{k, \ell\}$ is the conjunction

$$u_k \land u_\ell .$$

The paper calls it one of the simplest non-trivial Boolean circuits. Its outputs are the pairwise conjunctions of all the features rather than the features themselves.

> [!notation]
> - $N$ — the number of features.
> - $u_k$ — the $k$-th feature: a function from the inputs to $\{0,1\}$.

```quote
Let $\boldsymbol{b}\in\{0,1\}^{m}$ be a boolean vector. The universal AND (or U-AND) circuit has $m$ inputs and $\binom{m}{2}$ outputs indexed by unordered pairs $k,\ell$ of locations and is defined by

$$\mathcal{C}_{\mathrm{UAND}}(\boldsymbol{b})_{k,\ell}:=\boldsymbol{b}_{k}\land\boldsymbol{b}_{\ell}.$$

In other words, we apply the AND gate to all possible pairs of distinct inputs to produce $\binom{m}{2}$ outputs.
```

## Remarks

The paper writes `m` for the number of inputs and `b` for the Boolean vector; this page writes $N$ for the number of features and $u_k$ for the $k$-th feature. The paper's task computes every pair, and the lower bound of [[adler2024complexity]] on the parameters needed to compute features in superposition is about any number of the pairs.
