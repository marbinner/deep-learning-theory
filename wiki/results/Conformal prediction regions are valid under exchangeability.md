---
type: result
summary: "Over a sequence of exchangeable examples, the conformal algorithm's prediction regions are correct for approximately at least a one minus epsilon fraction of them, with very high probability, for any nonconformity measure."
rigor: proved
kind: theorem
provenance: published
source: "[[shafer2008tutorial]]"
locator: "Sections 4.2 and 4.3"
assumes: ["[[Exchangeable examples]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Nonconformity score]]", "[[Conformal p-value]]"]
review: draft
---

Let $z_1, \dots, z_N$ be [[Exchangeable examples|exchangeable]] examples and let $A$ be any [[Nonconformity score|nonconformity measure]]. The conformal algorithm predicts the label $y_n$ of a new example $(x_n, y_n)$ by including in its prediction region every label $y$ whose [[Conformal p-value|conformal p-value]] $\mathrm{p}_y$ exceeds the error level $\varepsilon$:

$$\Gamma^{\varepsilon}(z_1, \dots, z_{n-1}, x_n) = \{ y : \mathrm{p}_y > \varepsilon \}.$$

Then over the sequence the algorithm is correct for approximately at least a $1-\varepsilon$ fraction of the examples, with very high probability, whatever the nonconformity measure and whatever the common distribution of the exchangeable examples: this is Informal Proposition 1 of Section 3.4, which the source proves in Appendix A and whose own argument it calls less than rigorous on two counts, deferring a fully rigorous proof to [28] of its bibliography. The same holds for the prediction region of an example from old examples alone.

```quote
Input: Nonconformity measure $A$, significance level $\epsilon$, examples $z_{1},\dots,z_{n-1}$, object $x_{n}$, label $y$ [...] Task: Decide whether to include $y$ in $\Gamma^{\epsilon}(z_{1},\dots,z_{n-1},x_{n})$. [...] Provisionally set $z_{n}:=(x_{n},y)$. For $i=1,\dots,n$, set $\alpha_{i}:=A(\lbag z_{1},\dots,z_{n}\rbag\setminus\lbag z_{i}\rbag,z_{i})$. [...] Include $y$ in $\Gamma^{\epsilon}(z_{1},\dots,z_{n-1},x_{n})$ if and only if $p_{y}>\epsilon$. [...] To see that this algorithm produces valid prediction regions, it suffices to see that it consists of the algorithm for old examples alone together with a further step that does not change the frequency of hits. [...] Having $(x_{n},y_{n})$ in (21) $1-\epsilon$ of the time is equivalent to having $y_{n}$ in (22) $1-\epsilon$ of the time.
```

> [!notation]
> - $\Gamma^{\varepsilon}(z_1, \dots, z_{n-1}, x_n)$ — the prediction region of the conformal algorithm: the set of labels included for the new example with input $x_n$ at error level $\varepsilon$.

## Proof

In the source, Sections 4.2 and 4.3. Under exchangeability, the rank of the true example among the $n$ examples of the bag is uniform, so the event that its p-value is at most $\varepsilon$ has probability at most $\varepsilon$; the law of large numbers for exchangeable sequences (Informal Proposition 1 of Section 3.4, proved in Appendix A) then gives approximately at least a $1-\varepsilon$ fraction of correct predictions over the sequence, with very high probability.

## Remarks

- The source states the algorithm for a sequence of examples predicted one after another, with each label revealed before the next is predicted; the prediction region of example $n$ is built from the examples $1, \dots, n-1$ and the input $x_n$.
- The validity holds for any nonconformity measure: the measure decides the size of the region, not its validity. A measure that ranks examples well gives small regions; a bad one gives regions that are valid but useless.
- The guarantee needs [[Exchangeable examples|exchangeability]] of the examples. Section 4.5 of [[shafer2008tutorial]] shows on the USPS dataset that when the examples are not exchangeable, the error rate can exceed the advertised level: $8\%$ instead of $5\%$ in the test set of the original order, against $5\%$ in a random order.
- Section 4.4 of the source states the per-example bound — that the true example falls in the region with probability at least $1-\varepsilon$, for every exchangeable distribution — as one of the three conditions a valid region predictor must satisfy, rather than as a conclusion of Sections 4.2 and 4.3.