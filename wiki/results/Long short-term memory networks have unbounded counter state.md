---
type: result
summary: An LSTM cell state with k cells has state complexity that grows no faster than a polynomial of degree k in the input length, so it can hold a count that grows with the input length.
rigor: proved
kind: theorem
provenance: published
source: "[[merrill2019sequential]]"
locator: "Theorem 3.3"
assumes: ["[[Real-time recurrent computation]]", "[[Bounded-precision state]]"]
independent-of: ["data", "target", "initialization", "objective"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

Under [[real-time recurrent computation]] and [[bounded-precision state]], the two constraints the source puts on neural network computation, an LSTM whose cell state has $k$ cells has state complexity $O(n^{k})$ in the input length, not a constant: the cell state can hold a count that grows with the input length. The source says that the construction of the proof produces an automaton closely resembling a classical counter machine, and that Weiss et al. (2018) suggest that the LSTM can use its cell state as counter memory.

```quote
The LSTM cell state $\mathbf{c}_{n}\in\mathbb{R}^{k}$ has state complexity

$$\textarc{m}(\mathbf{c}_{n})=O(n^{k}).$$

**Proof.** At each time step $t$, we know that the configuration sets of $\mathbf{f}_{t}$, $\mathbf{i}_{t}$, and $\mathbf{o}_{t}$ are each subsets of $\{0,1\}^{k}$.
```

```figure
id: lstm-state-complexity
title: The upper bound $O(n^{k})$ on the LSTM cell state's state complexity against the input length *n*, for *k* cells
about: The bound of Theorem 3.3 of Merrill 2019 ([[merrill2019sequential]], "Sequential Neural Networks as Automata"): the LSTM cell state has state complexity $O(n^{k})$ in the input length *n*, because each step adds at most two new values to the configuration set of one cell, so the set grows by two per step (eq. 15) and the whole state as its $k$-th power (eq. 17). The paper writes the bound only as $O(n^{k})$, with no constant: the drawn curve is the writer's reading of eq. 15 with the constant 1, $2n+1$ per cell raised to the $k$-th power, drawn for *n* from 1 to 300, so it is not a bound the paper states at any particular *n*; the SRN bound $2^{k}$ of Theorem 3.1 is a horizontal comparison.
control: k | number of cells *k* | 1, 2, 3, 4 | 2
x: input length *n* | 1 .. 300
y: state complexity | 0.5 .. 1.4e12 | log
rule: y = 2^k | the SRN bound $2^{k}$ (Theorem 3.1)
series: LSTM, $O(n^{k})$, constant 1 | (2 * x + 1)^k
series: SRN, $2^{k}$ | 2^k | grey
```

## Proof

In the source, Theorem 3.3. The proof observes that each gate takes values in a set of size at most $2^{k}$ and that each step can add at most two new values to the configuration set of a cell, one above the maximum and one below the minimum, so the set grows linearly in the number of steps and the whole cell state grows as its $k$-th power.

## Remarks

The theorem is an upper bound on the number of configurations, not a lower bound on the languages recognized, and it does not state that the memory is unbounded in any stronger sense. The source combines it with the construction of [[weiss2018practical]] to place the asymptotic expressiveness of the LSTM between the simplified and the general counter languages (Section 3.2); that placement sentence carries no caution. Its footnote to Theorem 3.4 revises the class of that theorem to the real-time log-space languages, and says that under some other definition of counter languages the claim "may or may not hold".