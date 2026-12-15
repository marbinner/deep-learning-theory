---
type: definition
kind: quantity
summary: The minimum, over public-coin randomized two-party protocols with two-sided error at most epsilon, of the worst-case number of bits sent over inputs and coin flips.
source: "[[roughgarden2015communication]]"
locator: "Section 4.3.1"
uses: ["[[Two-party communication protocol]]"]
review: draft
---

For $\varepsilon \in (0, \tfrac{1}{2})$, the **randomized communication complexity** $\mathrm{R}_\varepsilon(g)$ of $g : \mathcal{U} \times \mathcal{Z} \to \{0,1\}$ is the minimum, over the public-coin randomized [[Two-party communication protocol|protocols]] that compute $g$ with two-sided error at most $\varepsilon$ on every input, of the largest number of bits the protocol sends over all inputs and all coin flips. In a public-coin protocol, Alice and Bob share a random string that is visible to both and is not counted as communication, and the protocol may be wrong with probability at most $\varepsilon$ on each input.

```quote
Public coins. By default, we work with public-coin protocols, where Alice and Bob have shared randomness in the form of an infinite sequence of perfectly random bits written on a blackboard in public view. [...] Two-sided error. We allow a protocol to error with constant probability ($\tfrac{1}{3}$ by default), whether or not the correct answer is “1” or “0.” This is the most permissive error model. [...] We define the communication cost of a randomized protocol as the maximum number of bits ever communicated, over all choices of inputs and coin flips.
```

> [!notation]
> - $\varepsilon$ — the allowed error probability on each input, in $(0, \tfrac{1}{2})$.
> - $\mathrm{R}_\varepsilon$ — the randomized communication complexity of $g$ at error $\varepsilon$.

## Remarks

- The source's default error is $\tfrac{1}{3}$, and it records that all constant error probabilities in $(0,\tfrac{1}{2})$ give the same complexity up to a constant factor, by repeating a protocol and taking the majority ([[roughgarden2015communication]], Section 4.3.1).
- A public-coin randomized protocol is a distribution over deterministic protocols, once the public random string is fixed ([[roughgarden2015communication]], Section 4.3.1).
