---
type: assumption
summary: "The observation is one draw of a planted distribution, resampled coordinate by coordinate at a fixed constant rate: each coordinate is kept with probability one minus the rate and redrawn from the null independently."
axis: data
source: "[[mao2026polynomial]]"
locator: "Conjecture 1.1"
review: draft
---

The distinguisher does not see a draw $\mu$ of the planted distribution but a resampled one: each coordinate of a draw from $\mu$ is kept with probability $1-\varepsilon$ and independently redrawn from the null distribution $\nu$ with probability $\varepsilon$, for a fixed constant rate $\varepsilon\in(0,1)$; the resampled distribution is $T_\varepsilon\mu$, as in [[Resampling noise operator]].

```quote
Then, for every fixed resampling rate $\varepsilon\in(0,1)$, no polynomial-time test strongly distinguishes $\mathsf{T}_{\varepsilon}\mathbb{P}_{n}$ from $\mathbb{Q}_{n}$.
```

> [!notation]
> - $\varepsilon$ — the resampling rate: the probability that a coordinate is redrawn from the null.
> - $\mu$ — a probability distribution on the observation: the planted distribution.
> - $\nu$ — a probability distribution on the observation: the null distribution.

## Remarks

- The condition is on the data: it says which distribution the test sees. The source explains that the noise rules out tests that rely on fragile exact algebraic relations, such as Gaussian elimination and lattice-based algorithms, which can surpass low-degree predictions in noiseless settings (Section 1.1 of [[mao2026polynomial]]).
- The conjectures of [[mao2026polynomial]] and [[buhai2025quasipolynomial]] ask for the statement at every fixed rate $\varepsilon\in(0,1)$; the counterexamples of both papers hold only for rates below a constant that depends on the construction (Lemma 3.5 of [[mao2026polynomial]], the small $\varepsilon$ of Theorem 2.1 of [[buhai2025quasipolynomial]]), so this condition names the noise of the conjectures, not the noise the counterexamples achieve. The source of [[hsieh2026rigorous]] fixes one constant rate $\varepsilon$ in its theorems.