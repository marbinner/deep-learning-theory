---
type: result
summary: "Among region predictors that are invariant to the order of the old examples, valid and nested, the conformal algorithm gives regions that are never larger, and may be tighter where the predictor asserts too conservative confidence levels."
rigor: proved
kind: lemma
provenance: published
source: "[[shafer2008tutorial]]"
locator: "Section 4.4, Lemma 1 and the argument that follows"
assumes: ["[[Exchangeable examples]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
uses: ["[[Nonconformity score]]", "[[Conformal p-value]]"]
review: draft
---

Let $\gamma$ be a region predictor that is invariant to the order of the old examples, valid under [[Exchangeable examples|exchangeability]] (the true example falls in $\gamma^{\varepsilon}(\mathcal{A})$ with probability at least $1-\varepsilon$ for every exchangeable distribution), and nested (the region for a larger error level is contained in the region for a smaller one: $\varepsilon_1 \ge \varepsilon_2$ implies $\gamma^{\varepsilon_1}(\mathcal{A}) \subseteq \gamma^{\varepsilon_2}(\mathcal{A})$). Then there is a [[Nonconformity score|nonconformity measure]] $A$ such that the conformal predictor $\gamma_A$ built from $A$ satisfies

$$\gamma_A^{\varepsilon}(\mathcal{A}) \subseteq \gamma^{\varepsilon}(\mathcal{A})$$

for every bag $\mathcal{A}$ and every error level $\varepsilon$: the conformal predictor's regions are never larger, and the source notes they may be tighter where $\gamma$ asserts confidence levels that are too conservative.

```quote
Conformal predictors satisfy these three conditions. Other region predictors can also satisfy them. But as we now demonstrate, any $\gamma$ satisfying them can be improved on by a conformal predictor: there always exists a nonconformity measure $A$ such that the predictor $\gamma_{A}$ constructed from $A$ by the conformal algorithm satisfies $\gamma_{A}^{\epsilon}(B)\subseteq\gamma^{\epsilon}(B)$ for all $B$ and $\epsilon$. The key to the demonstration is the following lemma: [...] Suppose $\gamma$ is a region predictor satisfying the three conditions, $\lbag a_{1},\dots,a_{n}\rbag$ is a bag of examples, and $0<\epsilon\leq 1$. Then $n\epsilon$ or fewer of the $n$ elements of the bag satisfy $a_{i}\notin\gamma^{\epsilon}(\lbag a_{1},\dots,a_{n}\rbag\setminus\lbag a_{i}\rbag).$
```

> [!notation]
> - $\gamma$ — a region predictor: a rule that, from a bag of old examples and an error level, returns a prediction region. The source writes it `\gamma`. The conformal predictor built from the nonconformity measure $A$ is written $\gamma_A$.
> - $\mathcal{A}$ — a bag of old examples, as in [[Nonconformity score]].
> - $\delta$ — a confidence level: the error level at which the region predictor $\gamma$ asserts a region.

## Proof

In the source, Section 4.4. The nonconformity measure is $A(\mathcal{A}, z) = \sup\{ 1-\delta \mid z \notin \gamma^{\delta}(\mathcal{A}) \}$, the largest confidence level at which $\gamma$ excludes $z$ from its region. Lemma 1 says that for a valid invariant nested predictor, at most a fraction $\varepsilon$ of the elements of any bag are excluded from the region built without them; if the conformal predictor of $A$ included a label that $\gamma$ excluded, strictly more than $n\varepsilon$ of the scores would exceed the candidate's, contradicting Lemma 1.

## Remarks

- The three properties the optimality is stated among are the source's: invariance to the order of the old examples, validity under exchangeability, and nesting of the regions in the error level. The source notes that there are reasons to use a predictor that is not invariant — to exploit possible departures from exchangeability, or for practical reasons — but that invariance is the natural condition when one relies only on exchangeability.
- The optimality is distribution-free: it holds for the common distribution of the exchangeable examples, whatever it is.
- The conformal predictor agrees with $\gamma$ on how to rank candidate labels by their nonconformity with the bag, and improves on it only where $\gamma$ asserts confidence levels that are too conservative.