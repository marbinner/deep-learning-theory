---
type: result
summary: An LSTM cell state with k cells has state complexity that grows no faster than a polynomial of degree k in the input length, so it can hold a count that grows with the input length.
rigor: proved
kind: theorem
provenance: published
source: "[[merrill2019sequential]]"
locator: "Theorem 3.3"
assumes: ["[[Real-time recurrent computation]]", "[[Bounded-precision state]]", "[[Asymptotic acceptance]]"]
independent-of: ["data", "target", "initialization", "objective"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

Under [[real-time recurrent computation]], [[bounded-precision state]] and [[asymptotic acceptance]], an LSTM whose cell state has $k$ cells has state complexity $O(n^{k})$ in the input length, not a constant: the cell state can hold a count that grows with the input length. The source's construction that achieves the bound produces an automaton closely resembling a classical counter machine, and the paper attributes the phrase "counter memory" for the LSTM cell state to Weiss et al. (2018).

```quote
The LSTM cell state $\mathbf{c}_{n}\in\mathbb{R}^{k}$ has state complexity

$$\textarc{m}(\mathbf{c}_{n})=O(n^{k}).$$

**Proof.** At each time step $t$, we know that the configuration sets of $\mathbf{f}_{t}$, $\mathbf{i}_{t}$, and $\mathbf{o}_{t}$ are each subsets of $\{0,1\}^{k}$.
```

## Proof

In the source, Theorem 3.3. The proof observes that each gate takes values in a set of size at most $2^{k}$ and that each step can add at most two new values to the configuration set of a cell, one above the maximum and one below the minimum, so the set grows linearly in the number of steps and the whole cell state grows as its $k$-th power.

## Remarks

The theorem is an upper bound on the number of configurations, not a lower bound on the languages recognized, and it does not state that the memory is unbounded in any stronger sense. The source combines it with the construction of [[weiss2018practical]] to place the asymptotic expressiveness of the LSTM between the simplified and the general counter languages (Section 3.2), and its footnote to Theorem 3.4 warns that with the definition of counter languages the placement claim "may or may not hold".