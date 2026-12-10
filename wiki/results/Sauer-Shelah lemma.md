---
type: result
summary: The shattering coefficient of a class of finite VC dimension v is at most the sum of the binomial coefficients up to v, so it grows polynomially.
rigor: proved
kind: lemma
provenance: published
source: "[[vonluxburg2008statistical]]"
locator: "Lemma 5"
assumes: ["[[Hypothesis class of VC dimension v]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
quantity: ["[[Shattering coefficient of a function class]]"]
review: draft
---

Let $\mathcal{F}$ be a [[Hypothesis class of VC dimension v|hypothesis class of VC dimension]] $v$. Then for every $n$,

$$\Pi_{\mathcal{F}}(n) \le \sum_{i=0}^{v} \binom{n}{i} ,$$

where $\Pi_{\mathcal{F}}$ is the [[Shattering coefficient of a function class|shattering coefficient]] of $\mathcal{F}$. In particular, for $n \ge v$,

$$\Pi_{\mathcal{F}}(n) \le \Bigl( \frac{\mathrm{e} n}{v} \Bigr)^{v} .$$

```quote
Let $\mathcal{F}$ be a function class with finite VC dimension $d$. Then [...] for all $n\in\mathbb{N}$. In particular, for all $n\geq d$ we have [...]
```

## Proof

The source states the lemma in Section 5.6 and attributes it to Sauer (1972), Shelah (1972) and Vapnik and Chervonenkis (1971); it does not reproduce the proof.

## Remarks

- The source writes the VC dimension as `d` and the shattering coefficient as `\mathcal{N}(\mathcal{F},n)`; here they are $v$ and $\Pi_{\mathcal{F}}(n)$.
- The lemma is the step that turns a finite VC dimension into a bound that grows only polynomially in the sample size, and through it into the consistency of [[Empirical risk minimization]].
- The second bound uses $\mathrm{e} = 2.718\ldots$, the base of the natural logarithm; it is the form in which the polynomial growth is usually quoted.
- The lemma is distribution-free: it counts labelings of inputs, and no distribution over inputs or labels enters.
