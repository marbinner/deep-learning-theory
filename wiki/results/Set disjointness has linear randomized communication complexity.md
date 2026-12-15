---
type: result
summary: Set disjointness on two N-bit strings has randomized communication complexity Omega(N) bits for every constant error probability in (0,1/2).
rigor: proved
kind: theorem
provenance: published
source: "[[roughgarden2015communication]]"
locator: "Theorem 4.11"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
quantity: ["[[Randomized communication complexity]]"]
uses: ["[[Set disjointness]]", "[[Randomized communication complexity]]"]
about: ["[[Communication complexity]]"]
review: draft
---

For [[Set disjointness]] on two $N$-bit strings and every constant $\varepsilon \in (0, \tfrac{1}{2})$, the [[Randomized communication complexity|randomized communication complexity]] satisfies

$$\mathrm{R}_\varepsilon(\mathrm{Disj}) = \Omega(N) .$$

That is, every public-coin randomized two-party protocol that computes $\mathrm{Disj}$ with two-sided error at most $\varepsilon$ on every input sends $\Omega(N)$ bits in the worst case over inputs and coin flips.

```quote
Recall that all constant error probabilities in $(0,\tfrac{1}{2})$ are the same — changing the error changes the randomized communication complexity by only a constant factor (by the usual “independent trials” argument, detailed in the exercises). [...] Theorem 4.11 ( Kalyanasundaram and Schnitger 1992 ; Razborov 1992 ) The randomized communication complexity of Disjointness is $\Omega(n)$.
```

## Proof

The source states the theorem and attributes it to Kalyanasundaram and Schnitger (1992), with a simplified proof by Razborov (1992) ([[roughgarden2015communication]], Section 4.3.4). The theorem is for public-coin protocols with two-sided error at most a constant; the source notes that all constant error probabilities in $(0,\tfrac{1}{2})$ differ by only a constant factor in communication ([[roughgarden2015communication]], Section 4.3.1). It proves a one-way randomized lower bound of $\Omega(N)$ separately by reducing Index to Disjointness ([[roughgarden2015communication]], Theorem 2.2 and Section 2.4).

## Remarks

- The lower bound holds for general interactive protocols, not only one-way ones; the source calls it the result to remember from the field because it is used as a black box for further lower bounds ([[roughgarden2015communication]], Section 4.3.4).
- It is the bandwidth bottleneck in [[Set disjointness needs linearly many loops when the key-value cache is frozen]]: a frozen-KV looped transformer is simulated by a protocol of bounded total communication, and this theorem forces its loop count to grow linearly with the input length.
- It is an asymptotic statement in $N$, and lists all seven parts of the setup as independent of the result because it is a fact about two-party protocols, not a learning setup.
