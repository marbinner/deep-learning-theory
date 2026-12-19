---
type: definition
kind: quantity
summary: "The fraction of the examples in a bag that are at least as different from the others as a candidate example is; the conformal algorithm includes the candidate when it exceeds the error level."
source: "[[shafer2008tutorial]]"
locator: "Section 4.2, steps 3 and 4"
uses: ["[[Nonconformity score]]"]
review: draft
---

The **conformal p-value** of a candidate example $z$, added provisionally to a bag $\mathcal{A}$ of $n-1$ old examples, is the fraction of the $n$ examples in the bag that are at least as nonconforming as $z$ is, by the [[Nonconformity score|nonconformity measure]] $A$:

$$\mathrm{p}_z := \frac{\#\{ i : 1 \leq i \leq n,\ \alpha_i \geq \alpha_n \}}{n},$$

where $\alpha_i := A(\mathcal{A} \cup \{z\} \setminus \{z_i\}, z_i)$ is the nonconformity of the $i$-th example computed without it, and $\alpha_n$ is the nonconformity of $z$ itself. The conformal algorithm includes $z$ in its prediction region if and only if $\mathrm{p}_z > \varepsilon$, the error level.

```quote
Include $z$ in $\gamma^{\epsilon}(z_{1},\dots,z_{n-1})$ if and only if $p_{z}>\epsilon$. [...] The number $p_{z}$ is the fraction of the examples in $\lbag z_{1},\dots,z_{n-1},z\rbag$ that are at least as different from the others as $z$ is, in the sense measured by $A$. So the algorithm tells us to form a prediction region consisting of the $z$ that are not among the fraction $\epsilon$ most out of place when they are added to the bag of old examples.
```

> [!notation]
> - $z$ — an example: an input together with its label, $(x, y)$, or a value to predict on its own.
> - $\mathrm{p}_z$ — the conformal p-value of the candidate example $z$. The source writes it `p_{z}`; this wiki writes it upright $\mathrm{p}_z$ because the letter $p$ is the number of trainable parameters ([[Notation for data and models]]).
> - $\mathcal{A}$ — a bag of old examples, as in [[Nonconformity score]].
> - $\alpha_i$ — the nonconformity of the $i$-th example in the bag, computed from the bag without that example.
> - $\varepsilon$ — the error level: the probability the true label falls outside the prediction region.

## Remarks

- The source writes the bag with angle brackets and the count as `\#\{i=1,\dots,n\mathop{|}\alpha_{i}\geq\alpha_{n}\}`; this wiki writes the count with `\#` over a set-builder, and the bag as $\mathcal{A} \cup \{z\} \setminus \{z_i\}$.
- Under [[Exchangeable examples|exchangeability]] the candidate's score is equally likely to be any of the $n$ scores in the bag, so the event $\mathrm{p}_z \leq \varepsilon$ has probability at most $\varepsilon$; the source draws from this the conclusion that approximately at least a $1-\varepsilon$ fraction of the algorithm's predictions over the sequence are correct ([[Conformal prediction regions are valid under exchangeability]]).
- Section 6 of [[angelopoulos2023gentle]] gives the same reading of the split prediction set as a hypothesis test, for full conformal prediction: the condition that a candidate's score does not exceed its threshold "is equivalent to the acceptance condition of a certain permutation test", and the confidence set is the values of $y$ that the test does not reject.